//! The kernel's Settings desk: a clerk module holding `EditSettings` gets it and reads every section; any other caller
//! gets the capability refusal. `features` reads the features' states through the same clerk.

#![allow(
    clippy::unwrap_used,
    reason = "these fixture helpers run only in tests, where a failed setup should fail the test"
)]

use crate::rig::Rig;
use crate::samples::{BROKEN_SPEC, LEVEL_KEY, LEVEL_SPEC, NEW_LEVEL, sample};
use kx_kernel::{KERNEL, KernelError, Policy};
use kx_module_api::Capability::EditSettings;
use kx_module_api::ModuleState::{Active, Failed};
use kx_module_api::page::{ChoiceSource, Page};
use kx_module_api::ports::{Feature, OwnerSection, SectionState, SettingsDesk, SettingsDeskKey};
use kx_module_api::{
    Capability, Manifest, Module, ModuleCx, ModuleError, ModuleId, Offer, Offered, ServiceError,
    ServiceId, ServiceKey, SettingsError, SettingsSpec,
};
use std::fs;
use std::sync::{Arc, Mutex};
use toml::{Table, Value};

/// The module that asks for the desk, as the ui will.
pub const CLERK: ModuleId = ModuleId::new("clerk");
const A: ModuleId = ModuleId::new("a");
const B: ModuleId = ModuleId::new("b");
const C: ModuleId = ModuleId::new("c");
const EDIT: &[Capability] = &[EditSettings];
const NEEDS: &[ServiceId] = &[SettingsDeskKey::ID];
/// A one-row page for the level.
const PAGE: &str = concat!(
    "[[rows]]\nkey = \"level\"\nkind = \"number\"\nsection = \"keyboard\"\n",
    "order = 1\nstep = 1\nunit = \"count\"\n",
);

/// The level spec with a page.
pub static PAGED_SPEC: SettingsSpec = SettingsSpec {
    page: PAGE,
    ..LEVEL_SPEC
};
/// The level spec with a page whose row key is no text, so it does not parse.
static BAD_PAGE_SPEC: SettingsSpec = SettingsSpec {
    page: "[[rows]]\nkey = 1\n",
    ..LEVEL_SPEC
};
/// The level spec offering one site.
static OFFERING_SPEC: SettingsSpec = SettingsSpec {
    offers: Some(site),
    ..LEVEL_SPEC
};

/// The level spec whose lists panic.
static PANICKING_SPEC: SettingsSpec = SettingsSpec {
    offers: Some(panics),
    ..LEVEL_SPEC
};

/// Lists that panic, as a broken owner's might.
fn panics(_: ChoiceSource) -> Vec<Offer> {
    panic!("the owner's lists panicked");
}

/// One translate site, and nothing for any other source.
fn site(source: ChoiceSource) -> Vec<Offer> {
    let one = Offer {
        value: "google".into(),
        name: "Google Translate".into(),
    };
    (source == ChoiceSource::Sites)
        .then_some(one)
        .into_iter()
        .collect()
}

/// What the clerk got at its last start.
pub type Got = Arc<Mutex<Option<Result<Arc<dyn SettingsDesk>, ServiceError>>>>;

/// A module that asks for the desk at start and keeps what it got; it fails without it.
struct Clerk {
    manifest: &'static Manifest,
    got: Got,
}

impl Module for Clerk {
    fn manifest(&self) -> &'static Manifest {
        self.manifest
    }

    fn start(&mut self, cx: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        let desk = cx.service::<SettingsDeskKey>();
        *self.got.lock().unwrap() = Some(desk.clone());
        desk.map(drop).map_err(ModuleError::from)
    }
}

/// Adds the clerk, declaring `caps`, to `rig`.
pub fn clerk(rig: &mut Rig, caps: &'static [Capability]) -> Got {
    let manifest = Box::leak(Box::new(Manifest {
        id: CLERK,
        version: env!("CARGO_PKG_VERSION"),
        requires: NEEDS,
        provides: &[],
        capabilities: caps,
        settings: None,
        essential: false,
    }));
    let got = Got::default();
    let module = Clerk {
        manifest,
        got: Arc::clone(&got),
    };
    rig.kernel.add(Box::new(module)).unwrap();
    got
}

/// A rig that allows the clerk `EditSettings`, with the clerk added; the caller adds the rest and boots.
pub fn clerked() -> (Rig, Got) {
    let mut rig = Rig::with(Policy::new().allow(CLERK, EDIT));
    let got = clerk(&mut rig, EDIT);
    (rig, got)
}

/// The desk the clerk got.
pub fn desk(got: &Got) -> Arc<dyn SettingsDesk> {
    got.lock().unwrap().clone().unwrap().unwrap()
}

#[test]
fn the_clerk_gets_the_desk_and_sees_the_kernel_and_every_module_with_settings() {
    let (mut rig, got) = clerked();
    rig.add(sample(A).settings(&LEVEL_SPEC));
    rig.add(sample(B));
    rig.add(sample(C).settings(&PAGED_SPEC));
    rig.kernel.boot().unwrap();
    assert_eq!(rig.state(CLERK), Some(Active));
    let sections = desk(&got).sections();
    let owners: Vec<ModuleId> = sections.iter().map(|s| s.owner).collect();
    assert_eq!(
        owners,
        [KERNEL, A, C],
        "the kernel first, then in added order"
    );
    let level: Table = LEVEL_SPEC.defaults.parse().unwrap();
    assert_eq!(
        (&sections[1].values, &sections[1].defaults),
        (&level, &level)
    );
    assert_eq!(
        sections[1].page, None,
        "a section with no page is still listed"
    );
    assert_eq!(
        sections[2].page.as_deref(),
        Some(&Page::parse(PAGE).unwrap())
    );
    assert!(sections.iter().all(|s| s.state == SectionState::Editable));
}

#[test]
fn a_page_that_does_not_parse_is_left_out_and_a_broken_spec_has_no_section() {
    let (mut rig, got) = clerked();
    rig.add(sample(A).settings(&BAD_PAGE_SPEC));
    rig.add(sample(B).settings(&BROKEN_SPEC));
    rig.add(sample(C).settings(&LEVEL_SPEC));
    rig.kernel.boot().unwrap();
    assert!(Page::parse(BAD_PAGE_SPEC.page).is_err(), "the page is bad");
    let sections = desk(&got).sections();
    let owners: Vec<ModuleId> = sections.iter().map(|s| s.owner).collect();
    assert_eq!(
        owners,
        [KERNEL, A, C],
        "the broken spec's owner has no section"
    );
    assert_eq!(sections[1].page, None, "listed, with no page");
}

#[test]
fn a_section_shows_its_effective_values_and_a_newer_one_shows_read_only() {
    let (mut rig, got) = clerked();
    fs::create_dir_all(rig.data()).unwrap();
    let file =
        format!("[a]\n{LEVEL_KEY} = {NEW_LEVEL}\n[c]\nversion = 2\n{LEVEL_KEY} = {NEW_LEVEL}\n");
    fs::write(rig.files().settings, file).unwrap();
    rig.add(sample(A).settings(&LEVEL_SPEC));
    rig.add(sample(C).settings(&LEVEL_SPEC));
    rig.kernel.boot().unwrap();
    let sections = desk(&got).sections();
    let level = Value::Integer(NEW_LEVEL);
    assert_eq!(sections[1].values.get(LEVEL_KEY), Some(&level));
    assert_eq!(sections[1].state, SectionState::Editable);
    let defaults: Table = LEVEL_SPEC.defaults.parse().unwrap();
    assert_eq!(
        sections[2].values, defaults,
        "the module reads its defaults"
    );
    assert_eq!(sections[2].state, SectionState::Newer);
}

#[test]
fn a_section_carries_the_lists_its_owner_offers_and_none_for_an_owner_offering_none() {
    let (mut rig, got) = clerked();
    rig.add(sample(A).settings(&LEVEL_SPEC));
    rig.add(sample(C).settings(&OFFERING_SPEC));
    rig.kernel.boot().unwrap();
    let sections = desk(&got).sections();
    assert!(sections[1].offers.get(ChoiceSource::Sites).is_empty());
    assert_eq!(
        sections[2].offers.get(ChoiceSource::Sites),
        site(ChoiceSource::Sites)
    );
    assert!(sections[2].offers.get(ChoiceSource::Langs).is_empty());
}

#[test]
fn an_owner_whose_lists_panic_offers_none_and_the_desk_still_opens() {
    let (mut rig, got) = clerked();
    rig.add(sample(A).settings(&PANICKING_SPEC));
    rig.add(sample(C).settings(&OFFERING_SPEC));
    rig.kernel.boot().unwrap();
    let sections = desk(&got).sections();
    assert_eq!(*sections[1].offers, Offered::default());
    assert_eq!(
        sections[2].offers.get(ChoiceSource::Sites),
        site(ChoiceSource::Sites),
        "the others still offer theirs"
    );
}

#[test]
fn a_module_that_declares_edit_settings_but_is_not_allowed_gets_no_desk() {
    let mut rig = Rig::new();
    let got = clerk(&mut rig, EDIT);
    rig.kernel.boot().unwrap();
    let refused = got.lock().unwrap().clone().unwrap().err();
    let want = ServiceError::NotGranted(SettingsDeskKey::ID, EditSettings);
    assert_eq!(refused, Some(want));
    assert_eq!(rig.state(CLERK), Some(Failed));
}

#[test]
fn a_module_allowed_edit_settings_that_does_not_declare_it_gets_no_desk() {
    let mut rig = Rig::with(Policy::new().allow(CLERK, EDIT));
    let got = clerk(&mut rig, &[]);
    rig.kernel.boot().unwrap();
    let refused = got.lock().unwrap().clone().unwrap().err();
    let want = ServiceError::NotGranted(SettingsDeskKey::ID, EditSettings);
    assert_eq!(refused, Some(want));
}

#[test]
fn the_platform_cannot_take_the_desks_place() {
    let mut rig = Rig::new();
    let taken = rig
        .kernel
        .provide_platform::<SettingsDeskKey>(Arc::new(Stand));
    let want = ServiceError::AlreadyProvided(SettingsDeskKey::ID);
    assert!(
        matches!(taken, Err(KernelError::Service(e)) if e == want),
        "{taken:?}"
    );
}

/// A stand-in desk the platform tries to provide; it is never asked anything.
struct Stand;

impl SettingsDesk for Stand {
    fn sections(&self) -> Vec<OwnerSection> {
        Vec::new()
    }

    fn try_values(&self, _: ModuleId, _: &Table) -> Result<(), SettingsError> {
        Ok(())
    }

    fn features(&self) -> Vec<Feature> {
        Vec::new()
    }
}
