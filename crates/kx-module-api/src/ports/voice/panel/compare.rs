//! Compare models: the picked set text with the models it runs and where, each model's turn while they run, the
//! results with their day and device, and the Summary over every set text read. Only numbers are kept; a text shows
//! only for a language with no set text, wiped on drop.

use super::DeviceLabel;
use super::cloud::ServiceName;
use super::models::FindRow;
use crate::ports::{CloudWhy, Date};
use crate::{Redacted, Secret};

/// A model Compare may run, on this PC or in the cloud (ADR-0047); only a ticked cloud model's service gets the
/// recording.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComparePick {
    /// The model's shown name, the user's own file name, or the id the user typed.
    pub name: Redacted<String>,
    /// Its service; `None` for a model on this PC.
    pub service: Option<ServiceName>,
    /// It is ticked.
    pub tick: bool,
}

/// Where one model stands while Compare runs.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RunStep {
    /// It wrote the recording, as in Done · 2.1 s.
    Done {
        /// How long its text took, in ms.
        wait_ms: u32,
    },
    /// It failed, or Compare skipped it after its fault, so it has no numbers.
    Failed,
    /// It writes the recording now.
    Writing,
    /// Its turn has not come.
    Waiting,
}

/// One model's row while Compare runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareRun {
    /// The model's shown name, or the user's own file name.
    pub name: Redacted<String>,
    /// Where it stands.
    pub step: RunStep,
    /// Why a cloud model failed, the reason the bar would give; `None` for a local model or one that did not fail.
    pub why: Option<CloudWhy>,
}

/// One model's numbers in Compare's table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareRow {
    /// The model's shown name, or the user's own file name.
    pub name: Redacted<String>,
    /// Words wrong, out of `words`; `None` for a language with no set text.
    pub wrong: Option<u16>,
    /// The set text's words.
    pub words: u16,
    /// How long its text took, in ms.
    pub wait_ms: u32,
    /// The most memory its job took, in MB.
    pub mb: u32,
    /// Its text, shown only for a language with no set text, never kept, and wiped when the last view holding it drops.
    pub text: Option<Secret>,
    /// It is ticked.
    pub tick: bool,
    /// The service that wrote it, for a cloud model; `None` for one on this PC.
    pub cloud: Option<ServiceName>,
}

/// One model's results over the set texts it read in a language, as Compare's Summary lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SummaryRow {
    /// The model's shown name.
    pub name: Redacted<String>,
    /// Words wrong over its texts, out of `words`.
    pub wrong: u32,
    /// The words of the texts it read.
    pub words: u32,
    /// Its mean wait over its texts, in ms.
    pub wait_ms: u32,
    /// The most memory one of its texts took, in MB.
    pub mb: u32,
    /// The set texts it read.
    pub read: u8,
    /// The set texts the language has.
    pub of: u8,
}

/// Where Compare's microphone stands before its models write.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CompareMic {
    /// Closed, so Start shows.
    Closed,
    /// It opens: Start is gone and Cancel ends it, but nothing asks to read yet, as no bar shows.
    Opening,
    /// It is open and the user reads aloud now, so Start is gone and the bar's Stop ends it.
    Reading,
}

/// Where Compare stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompareSheet {
    /// The set text, as in 2 of 6 ticked · Automatic (processor), with Start until the user reads it.
    Ready {
        /// Every pick, local and cloud, ticked or not, whatever the find row hides; while it records, the ones it runs.
        models: u16,
        /// Where they run.
        device: DeviceLabel,
        /// Where its microphone stands, which says whether Start shows.
        mic: CompareMic,
        /// The shown page of every model Compare may run, local and cloud, ticked or not; while it records, of the ones it
        /// runs.
        picks: Vec<ComparePick>,
        /// The find row that narrows `picks`; `None` while it records, as a run draws none (P13.5 design §5).
        find: Option<FindRow>,
        /// The services the recording goes to after it is read, which the send warning names before Start; empty for
        /// none, so no warning shows.
        send: Vec<ServiceName>,
        /// The picked set text's place in the list, the run's while it records; `None` for a language with none.
        text: Option<u8>,
        /// A model on this PC that knows the language is not downloaded, so a note says to download it first; false
        /// while it records.
        missing: bool,
    },
    /// Model `at` of `of` writes the recording, as in Model 3 of 6 · its name, with Cancel.
    Running {
        /// The model writing, from 1.
        at: u16,
        /// The models to run.
        of: u16,
        /// The name of the model writing.
        name: Redacted<String>,
        /// The shown page of the models' rows.
        rows: Vec<CompareRun>,
    },
    /// The shown page of the results, as in 12 Nov · Automatic (processor).
    Results {
        /// The day it ran.
        day: Date,
        /// Where the models ran.
        device: DeviceLabel,
        /// The shown page's rows.
        rows: Vec<CompareRow>,
    },
    /// The Summary: the shown page of each model's results over the language's set texts, best first; empty when it
    /// read none.
    Summary {
        /// The shown page's rows.
        rows: Vec<SummaryRow>,
    },
}
