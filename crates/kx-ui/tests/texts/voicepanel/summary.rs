//! Compare's Summary views: a first page of five models with the table's longest names and the widest numbers, a last
//! page of one, and none read yet.

use kx_module_api::Redacted;
use kx_module_api::ports::{CompareSheet, SummaryRow, VoiceSheet};

/// The language's set texts.
const OF: u8 = 5;

/// Model `name`: `wrong` of `words` over `read` texts, its mean wait and largest memory.
fn row(name: &str, (wrong, words): (u32, u32), wait_ms: u32, mb: u32, read: u8) -> SummaryRow {
    SummaryRow {
        name: Redacted::new(name.to_owned()),
        wrong,
        words,
        wait_ms,
        mb,
        read,
        of: OF,
    }
}

/// The Summary of `rows`.
fn summary(rows: Vec<SummaryRow>) -> VoiceSheet {
    VoiceSheet::Compare(CompareSheet::Summary { rows })
}

/// The first of two pages, best first: the table's two longest names, and the widest count, wait and memory.
pub fn first() -> VoiceSheet {
    summary(vec![
        row("Parakeet TDT 0.6b v3", (3, 128), 900, 1_856, 5),
        row("Cohere Transcribe 2.0 Nano", (5, 128), 1_400, 1_100, 5),
        row("Nemotron Labs Unified ASR 0.6B", (9, 101), 1_100, 1_600, 4),
        row("Whisper Large v3 Turbo", (14, 128), 4_200, 2_300, 5),
        row("Qwen3-ASR 1.7B", (148, 150), 12_500, 4_000, 3),
    ])
}

/// The last page, of one model.
pub fn more() -> VoiceSheet {
    summary(vec![row("Whisper Small", (40, 128), 2_100, 800, 5)])
}

/// No text read in the language yet.
pub fn none() -> VoiceSheet {
    summary(Vec::new())
}
