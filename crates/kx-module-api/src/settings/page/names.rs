//! The closed names a page file uses: Settings sections, units, button acts, sub-pages, styles and choice sources,
//! each naming its text; and where a value stands.

use serde::{Deserialize, Serialize};

listed! {
    /// One of the Settings window's sections, in rail order; its name keys its texts (`set-<section>-...`).
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Section ("Every section, in rail order.") {
        /// The theme and light or dark.
        Look,
        /// Sounds and effects.
        Sounds,
        /// The keyboard's size, repeat and parts.
        Keyboard,
        /// The language key.
        Languages,
        /// Mouse assist.
        Mouse,
        /// The scroll pad.
        Scroll,
        /// Word prediction.
        Predict,
        /// Clipboard history.
        Clipboard,
        /// Quick-fill.
        Quickfill,
        /// The selection helper.
        Selection,
        /// Voice typing.
        Voice,
        /// Snip.
        Snip,
        /// Features and system.
        System,
    }
}

listed! {
    /// How a number reads, which names its text; a page row or the voice module's options table gives each number one.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Unit ("Every unit.") {
        /// A bare count, as `threads`.
        Count,
        /// Whole seconds.
        Seconds,
        /// Milliseconds, read as seconds.
        MsAsSeconds,
        /// Seconds, read in minutes from one whole minute.
        SecondsOrMinutes,
        /// Minutes.
        Minutes,
        /// Milliseconds.
        Ms,
        /// Binary megabytes, read in gigabytes from one.
        Mb,
        /// History's texts.
        Texts,
        /// Words.
        Words,
        /// A whole percent, as `sound_volume`.
        Percent,
        /// A factor read as a percent, as `size`'s 1.25 as 125 %.
        FactorAsPercent,
        /// Days.
        Days,
        /// Hours.
        Hours,
        /// Pixels.
        Pixels,
    }
}

listed! {
    /// What a button row does: open another panel or do one act.
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Action ("Every act.") {
        /// Sets the keyboard's size back to its default.
        ResetSize,
        /// Opens Quick-fill's Backup page.
        Backup,
        /// Opens the Voice panel.
        VoicePanel,
        /// Opens the Snip panel.
        SnipPanel,
        /// Shows the settings folder in the system's file manager.
        SettingsFolder,
        /// Quits the app, as the tray's Quit does.
        Quit,
        /// Looks for a new version now.
        LookNow,
        /// Opens the maker's page in the browser.
        MakerPage,
        /// Opens the website in the browser.
        Website,
        /// Opens the page of known problems in the browser, where a new one is reported.
        ProblemPage,
        /// Shows the folder of the licences of the parts by others in the system's file manager.
        Licences,
    }
}

listed! {
    /// A sub-page a list or page row opens.
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum SubPage ("Every sub-page.") {
        /// Arrange shortcuts.
        Arrange,
        /// Keyboard parts.
        Parts,
        /// Apps that need real key presses.
        Apps,
        /// Email endings.
        Endings,
        /// Translate into.
        Translate,
        /// Features on or off.
        Features,
        /// About the app, whose rows the owners' pages give.
        About,
    }
}

impl SubPage {
    /// True when it edits one setting of the owner, which its row's key names: Parts the owner's side block switch,
    /// beside the ui's own top-bar parts. Features edits several and About none, so their rows' keys are their own ids.
    #[must_use]
    pub const fn edits_key(self) -> bool {
        match self {
            Self::Arrange | Self::Parts | Self::Apps | Self::Endings | Self::Translate => true,
            Self::Features | Self::About => false,
        }
    }

    /// True when it shows rows of the owners' pages, as a section does; the others draw their own parts.
    #[must_use]
    pub const fn holds_rows(self) -> bool {
        matches!(self, Self::About)
    }
}

listed! {
    /// How a switch or choice row draws its value.
    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Style ("Every style.") {
        /// A choice's value between two chevrons, its default.
        Chevrons,
        /// A choice as side-by-side segments, as Light · Dark · Follow the system.
        Segments,
        /// A choice as keys, each drawn as the keyboard would show it, as the language key's designs.
        Keys,
        /// A choice as cards, as the themes.
        Cards,
        /// A switch whose row shows the system's shortcut keys from the platform's table.
        Chord,
    }
}

listed! {
    /// Where a choice row's or a sub-page's values come from when the page cannot list them.
    #[derive(Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ChoiceSource ("Every source.") {
        /// The themes `kx-theme` ships.
        Themes,
        /// The translate sites the selection helper ships, by id.
        Sites,
        /// The languages Translate offers, by code, each named in itself.
        Langs,
    }
}

/// Where a stepper's or a choice's value stands, so minus or the left chevron dims at the lowest, plus or the right
/// chevron at the highest.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Ends {
    /// It is at its lowest.
    pub low: bool,
    /// It is at its highest.
    pub high: bool,
}
