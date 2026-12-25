//! Loads and checks `kx-gates.toml`, the files each phase adds (`kx-gates-p3.toml` to `kx-gates-p13.toml`) and the
//! table of `shots` with its scenes, which are built in; `cfgfile` finds their folder and `cfgload` reads them.
#![cfg(windows)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use kx_theme::Themes;
use serde::Deserialize;

use crate::boxed::BoxProofs;
use crate::capture::Capture;
use crate::cfgfile::{self, FILE, OWN};
use crate::cfgload;
use crate::featcfg::{self, EditKeys, G19, G20, G21, G25};
use crate::fit::{self, Fit};
use crate::g8cfg::G8;
use crate::g8lit::Osk;
use crate::g22cfg::{G22Bench, G22Cloud, G22Product, G22Staged};
use crate::gatecfg::{G1, G2, G3, G4};
use crate::mouseguard::MouseGuard;
use crate::out;
use crate::p3cfg::{self, G9, G10, G11, G13, G26};
use crate::p4cfg::{G5, G8Hook, G12, GateInput, Hand};
use crate::p5cfg::{self, G6, G8Scroll, Host, Outline, Pad};
use crate::p7cfg::{self, G8Predict, G21Product, G27, OwnerSettings};
use crate::p8cfg::{self, G8Clip, G20Product};
use crate::p9cfg::{self, G23};
use crate::p10cfg::{self, G19Product};
use crate::p12cfg::{self, G24};
use crate::p13cfg::{self, G7, G8Lang, SettingsLook};
use crate::probecfg::{Probes, Sim};
use crate::shots::table::Shots;
use crate::text::Charsets;
use crate::weakcfg::Weak;

/// All gate settings.
#[derive(Debug, Clone, Deserialize)]
pub struct GatesConfig {
    /// Where results go.
    pub paths: Paths,
    /// Shared waits and retries.
    pub timing: Timing,
    /// Shortcut key combos.
    pub keys: Keys,
    /// G1 character groups.
    pub text: Charsets,
    /// G1 settings.
    pub g1: G1,
    /// G1 apps by name.
    pub apps: BTreeMap<String, AppConfig>,
    /// G2 settings.
    pub g2: G2,
    /// G3 settings.
    pub g3: G3,
    /// G4 settings.
    pub g4: G4,
    /// The owner's hand try.
    pub hand: Hand,
    /// The simulated user's timing.
    pub sim: Sim,
    /// G5 settings.
    pub g5: G5,
    /// G17, G18 and G6 documents and moves.
    pub probes: Probes,
    /// G6 settings, on the test build.
    pub g6: G6,
    /// The scroll pad's parts, which G6, G9 and G10 tap and press.
    pub pad: Pad,
    /// G9's outline steps.
    pub outline: Outline,
    /// G8's scroll steps.
    pub g8_scroll: G8Scroll,
    /// What G8 logs of the machine beside its numbers.
    pub host: Host,
    /// G12 settings.
    pub g12: G12,
    /// Editing shortcuts of the stage-1b probes.
    pub edit_keys: EditKeys,
    /// G7 on the Settings window.
    pub g7: G7,
    /// G19 settings.
    pub g19: G19,
    /// G20 settings.
    pub g20: G20,
    /// G21 settings.
    pub g21: G21,
    /// G22's bench.
    pub g22_bench: G22Bench,
    /// G22 on the product.
    pub g22_product: G22Product,
    /// G22's cloud line on the product.
    pub g22_cloud: G22Cloud,
    /// The staged worker's edges.
    pub g22_staged: G22Staged,
    /// The box proofs from the real install.
    pub boxed: BoxProofs,
    /// G23 on the product.
    pub g23: G23,
    /// G19 on the product.
    pub g19_product: G19Product,
    /// G24 settings.
    pub g24: G24,
    /// G25 settings.
    pub g25: G25,
    /// `capture-layouts` settings.
    pub capture: Capture,
    /// G8 settings.
    pub g8: G8,
    /// The roadmap's weak PC, which G8's weak runs and G22's bench both copy.
    pub weak: Weak,
    /// G8's hook part, on the test build.
    pub g8_hook: G8Hook,
    /// G9 settings.
    pub g9: G9,
    /// G10 settings.
    pub g10: G10,
    /// G11 settings.
    pub g11: G11,
    /// G13 settings.
    pub g13: G13,
    /// G26 settings.
    pub g26: G26,
    /// The On-Screen Keyboard that `g8 osk` times.
    pub osk: Osk,
    /// The mouse guard, shared by every gate.
    pub mouse_guard: MouseGuard,
    /// What a run spends beyond its counted steps, for the run-length checks.
    pub fit: Fit,
    /// The product's test build, which P4's gates drive.
    pub gate_input: GateInput,
    /// G27 settings.
    pub g27: G27,
    /// G21's product half.
    pub g21_product: G21Product,
    /// G8's prediction part.
    pub g8_predict: G8Predict,
    /// Where the owner's settings bytes wait while a gate runs its own copies.
    pub owner_settings: OwnerSettings,
    /// G20 on the product.
    pub g20_product: G20Product,
    /// G8's clipboard part.
    pub g8_clip: G8Clip,
    /// G8's language part.
    pub g8_lang: G8Lang,
    /// The Settings window's Look section, where G8 picks themes.
    pub settings_look: SettingsLook,
    /// What `shots` takes for the book.
    pub shots: Shots,
    /// Folder the file was read from; relative paths start here.
    #[serde(skip)]
    pub dir: PathBuf,
}

/// Output folder.
#[derive(Debug, Clone, Deserialize)]
pub struct Paths {
    /// Results folder, relative to the settings folder.
    pub out: String,
}

/// Shared waits (ms) and retries.
#[derive(Debug, Clone, Deserialize)]
pub struct Timing {
    /// How often we look again for a window, file or clipboard change.
    pub poll_ms: u64,
    /// Pause after the Alt tap, before `SetForegroundWindow`.
    pub alt_settle_ms: u64,
    /// Tries to bring a window to the front.
    pub front_tries: u32,
    /// Wait after each try to bring a window to the front.
    pub front_wait_ms: u64,
    /// Pause after a shortcut such as Ctrl+A or Enter.
    pub key_settle_ms: u64,
    /// Longest wait for a clipboard change or a saved file.
    pub read_wait_ms: u64,
    /// Longest wait for a window we closed to go away.
    pub close_wait_ms: u64,
    /// Longest wait for an app's text box to take the keyboard.
    pub focus_wait_ms: u64,
    /// Longest wait for the product to end after `close` or a gate copy's end posts it Quit.
    pub quit_wait_ms: u64,
}

/// Virtual-key combos: pressed in order, released in reverse.
#[derive(Debug, Clone, Deserialize)]
pub struct Keys {
    /// Alt tap that lets us bring a window to the front.
    pub alt: Vec<u16>,
    /// Select all.
    pub select_all: Vec<u16>,
    /// Copy.
    pub copy: Vec<u16>,
    /// Save.
    pub save: Vec<u16>,
    /// Close the tab or document.
    pub close_tab: Vec<u16>,
    /// Enter.
    pub enter: Vec<u16>,
}

/// One G1 app: how to start it, spot its window, and how long to wait (ms).
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    /// Program; a relative path with a folder starts at the settings folder.
    pub exe: String,
    /// Arguments; `{input}` becomes the prepared file or URL.
    pub args: Vec<String>,
    /// Window class, if it helps to spot the window; `--attach` needs it.
    #[serde(default)]
    pub class: Option<String>,
    /// Class of the text box that must hold the keyboard before and while typing.
    #[serde(default)]
    pub focus_class: Option<String>,
    /// UI Automation id of the Don't save button in the question an edited tab asks when the gate closes it.
    #[serde(default)]
    pub dont_save_id: Option<String>,
    /// Only a window that did not exist before counts.
    pub new_window: bool,
    /// Longest wait for the window.
    pub wait_ms: u64,
    /// Pause before typing.
    pub ready_ms: u64,
    /// Pause before reading back.
    pub done_ms: u64,
}

impl GatesConfig {
    /// The results folder.
    pub fn out_dir(&self) -> PathBuf {
        self.dir.join(&self.paths.out)
    }

    /// The settings of `app`.
    pub fn app(&self, app: &str) -> Result<&AppConfig, String> {
        self.apps
            .get(app)
            .ok_or_else(|| format!("no [apps.{app}] in {FILE}"))
    }

    /// `exe` as a program to run: relative paths with a folder start at the settings folder, and any path with a
    /// folder is in full form (`out::full`), as Windows names the program once it runs.
    pub fn program(&self, exe: &str) -> PathBuf {
        let path = Path::new(exe);
        if path.components().count() > 1 {
            out::full(&self.dir.join(path))
        } else {
            path.to_path_buf()
        }
    }
}

/// Loads and parses the settings: `kx-gates.toml`, then each phase's file from its folder.
pub fn load() -> Result<GatesConfig, String> {
    let file = cfgfile::path()?;
    let dir = file.parent().map_or_default(Path::to_path_buf);
    let mut config: GatesConfig = cfgload::read(&dir)?
        .try_into()
        .map_err(|e| format!("{} ({}): {e}", dir.display(), OWN.join(", ")))?;
    config.dir = dir;
    config.text.validate()?;
    featcfg::check(&config)?;
    config.g2.check()?;
    config.g3.check()?;
    config.g12.check()?;
    config.g8.check()?;
    config.weak.check()?;
    config.mouse_guard.check()?;
    config.gate_input.check()?;
    config.g5.check()?;
    config.g8_hook.check()?;
    fit::check(&config)?;
    p3cfg::check(&config)?;
    p5cfg::check(&config)?;
    p7cfg::check(&config)?;
    p8cfg::check(&config)?;
    p9cfg::check(&config)?;
    p10cfg::check(&config)?;
    p12cfg::check(&config)?;
    p13cfg::check(&config)?;
    config.g22_bench.check()?;
    config.g22_product.check(&config.g22_bench)?;
    config.g22_cloud.check()?;
    config.g22_staged.check(&config.g22_bench)?;
    config.boxed.check()?;
    let themes = Themes::shipped().map_err(|e| format!("the shipped themes: {e}"))?;
    config.shots.check(&themes)?;
    Ok(config)
}

#[cfg(test)]
mod tests;
