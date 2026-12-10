//! The Features page through the kernel's thread: Try again on a feature waiting for a failed provider
//! starts the provider, one waiting for a provider the user switched off says to switch it on, a kept-off refusal is
//! named, and a notice's refused Try again leaves a running feature's row bare.

use super::clerk::{CLERK, drained, with_clerk};
use super::*;
use crate::hidden::fixture::{self, Bed};
use kx_kernel::{KERNEL, SPEC};
use kx_module_api::page::{Control, Page, SubPage};
use kx_module_api::{Capability, Manifest, Module, ModuleCx, ModuleError, ServiceId, ServiceKey};
use kx_ui::i18n::keys::{MODULE, SET_KEPT_OFF};
use kx_ui::i18n::spelled;
use kx_ui::settings_acts::{FEATURE, OPEN, RETRY, SECTION};
use serde_json::Value as Json;
use std::sync::atomic::{AtomicBool, Ordering};

/// The service the provider registers and the waiter needs.
struct Beacon;

impl ServiceKey for Beacon {
    type Api = ();
    const ID: ServiceId = ServiceId::new("beacon");
    const CAPABILITY: Option<Capability> = None;
}

const PROVIDER: ModuleId = ModuleId::new("provider");
const WAITER: ModuleId = ModuleId::new("waiter");
/// Why the provider's start fails while told to.
const TOLD: &str = "the test told it to fail";

static PROVIDER_MANIFEST: Manifest = Manifest {
    id: PROVIDER,
    version: env!("CARGO_PKG_VERSION"),
    requires: &[],
    provides: &[Beacon::ID],
    capabilities: &[],
    settings: None,
    essential: false,
};

static WAITER_MANIFEST: Manifest = Manifest {
    id: WAITER,
    requires: &[Beacon::ID],
    provides: &[],
    ..PROVIDER_MANIFEST
};

/// Registers the beacon, or fails its start while `fail` holds.
struct Provider(Arc<AtomicBool>);

impl Module for Provider {
    fn manifest(&self) -> &'static Manifest {
        &PROVIDER_MANIFEST
    }

    fn start(&mut self, cx: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        if self.0.load(Ordering::SeqCst) {
            return Err(ModuleError::Start(TOLD));
        }
        cx.provide::<Beacon>(Arc::new(()))?;
        Ok(())
    }
}

/// Starts only with the beacon.
struct Waiter;

impl Module for Waiter {
    fn manifest(&self) -> &'static Manifest {
        &WAITER_MANIFEST
    }

    fn start(&mut self, cx: &mut ModuleCx<'_>) -> Result<(), ModuleError> {
        cx.service::<Beacon>()?;
        Ok(())
    }
}

/// A kernel with the clerk, the provider (failing while `fail` holds) and the waiter, booted after `ready`, and its
/// hub, open on the Features page, with the hub's queue.
fn rigged(bed: &Bed, fail: &Arc<AtomicBool>, ready: impl FnOnce(&mut Kernel)) -> Rigged {
    let (hub, queue) = fixture::hub();
    let mut kernel = with_clerk(bed, &hub);
    kernel.add(Box::new(Provider(Arc::clone(fail)))).unwrap();
    kernel.add(Box::new(Waiter)).unwrap();
    ready(&mut kernel);
    kernel.boot().unwrap();
    open_features(&hub);
    (kernel, hub, queue)
}

/// A booted kernel, its hub and the hub's queue.
type Rigged = (Kernel, Arc<Hub>, Receiver<Request>);

/// Opens Settings on the Features page, through the kernel's row that opens it.
fn open_features(hub: &Arc<Hub>) {
    hub.settings_open();
    let page = Page::parse(SPEC.page).unwrap();
    let opens = |r: &&kx_module_api::page::Row| r.control == Control::Opens(SubPage::Features);
    let row = page.rows.iter().find(opens).unwrap();
    assert!(hub.settings_act(SECTION, "", &spelled(row.section), 0));
    assert!(hub.settings_act(OPEN, KERNEL.as_str(), &row.key, 0));
}

/// The row of feature `module` on the page shown, read without opening again.
fn feature(hub: &Hub, module: ModuleId) -> Json {
    let view: Json = serde_json::from_str(&hub.settings_view()).unwrap();
    let rows = view["features"].as_array().unwrap();
    let found = rows.iter().find(|r| r["id"] == module.as_str());
    found
        .unwrap_or_else(|| panic!("no feature {module}: {view}"))
        .clone()
}

#[test]
fn try_again_on_a_feature_waiting_for_a_failed_provider_starts_the_provider() {
    let (bed, fail) = (Bed::new(), Arc::new(AtomicBool::new(true)));
    let (kernel, hub, queue) = rigged(&bed, &fail, |_| {});
    fail.store(false, Ordering::SeqCst);
    assert!(hub.settings_act(RETRY, WAITER.as_str(), "", 0));
    drained(kernel, &hub, &queue, Vec::new());
    let notes = [PROVIDER, WAITER].map(|m| feature(&hub, m)["note"].clone());
    assert_eq!(notes, [Json::Null, Json::Null], "both run now");
}

#[test]
fn a_feature_waiting_for_a_provider_switched_off_says_to_switch_it_on() {
    let (bed, fail) = (Bed::new(), Arc::new(AtomicBool::new(false)));
    let (kernel, hub, queue) = rigged(&bed, &fail, |_| {});
    assert!(hub.settings_act(FEATURE, PROVIDER.as_str(), "", 0));
    drained(kernel, &hub, &queue, Vec::new());
    let waiter = feature(&hub, WAITER);
    let t = hub.i18n();
    let off = t.set_waits_off(&t.name_of(MODULE, PROVIDER.as_str()));
    assert_eq!(waiter["note"], off, "it names the provider");
    assert_eq!(waiter["retry"], false, "no Try again on its row");
    assert!(!hub.settings_act(RETRY, WAITER.as_str(), "", 0));
}

#[test]
fn a_kept_off_refusal_is_named_end_to_end() {
    let (bed, fail) = (Bed::new(), Arc::new(AtomicBool::new(false)));
    let keep = |k: &mut Kernel| k.fresh(&[PROVIDER]).unwrap();
    let (kernel, hub, queue) = rigged(&bed, &fail, keep);
    assert!(hub.settings_act(RETRY, PROVIDER.as_str(), "", 0));
    drained(kernel, &hub, &queue, Vec::new());
    let kept = hub.i18n().text(SET_KEPT_OFF);
    assert_eq!(
        feature(&hub, PROVIDER)["note"],
        kept,
        "KeptOff, not a bare refusal"
    );
}

#[test]
fn a_notices_refused_try_again_leaves_a_running_features_row_bare() {
    let (bed, fail) = (Bed::new(), Arc::new(AtomicBool::new(false)));
    let (kernel, hub, queue) = rigged(&bed, &fail, |_| {});
    drained(kernel, &hub, &queue, vec![Request::Retry(CLERK)]);
    let clerk = feature(&hub, CLERK);
    assert_eq!(clerk["on"], true);
    assert_eq!(
        clerk["note"],
        Json::Null,
        "it never failed, so nothing could not start"
    );
}
