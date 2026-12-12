//! The table holds exactly the eleven files of the engine 0.6.0 trial (`docs/items/P13.5.md`), with their sizes,
//! fingerprints and memory, and the rows that left are gone, their files listed in `left` alone.

use super::*;
use kx_module_api::ports::Fingerprint;

/// The compiled-in text.
const TEXT: &str = include_str!("../../../models.toml");

/// Each row's id, file, bytes, SHA-256, `cpu_mb` and `card_mb`, from the 2026-12-10/11 trials on engine 0.6.0.
const TRIAL: [(&str, &str, u64, &str, u32, u32); 11] = [
    (
        "whisper-small-q5km",
        "whisper-small-Q5_K_M.gguf",
        193_749_056,
        "326cd00c3e7217c751667c7c1600eaf7e0de174e186ca2c16b4bf590251c3c3b",
        1216,
        448,
    ),
    (
        "whisper-turbo-q5km",
        "whisper-large-v3-turbo-Q5_K_M.gguf",
        619_628_096,
        "06fc9923c09fb3ae878ea12c34d1be3ed18fad039ab14b4b045c7b6c40af56b2",
        1600,
        896,
    ),
    (
        "whisper-large-v3-q5km",
        "whisper-large-v3-Q5_K_M.gguf",
        1_161_143_008,
        "6053d0fd69a0fd48b8fea5ea7a52b9e0cde389343566fa30e453a1b2b258dc38",
        2560,
        1920,
    ),
    (
        "parakeet-v3-q8",
        "parakeet-tdt-0.6b-v3-Q8_0.gguf",
        739_508_576,
        "5859f77944efcd8eafa23a6350731960b2b55b2203df51f319665c807d802cc7",
        1856,
        960,
    ),
    (
        "canary-v2-q8",
        "canary-1b-v2-Q8_0.gguf",
        1_144_290_016,
        "224f83d1bc487b3303b495a7d6874912fdece93de19d1a04b550829c30a5d289",
        2688,
        1600,
    ),
    (
        "nemotron-unified-0.6b-q8",
        "nemotron-labs-unified-asr-0.6b-Q8_0.gguf",
        740_361_088,
        "53af479a0b724cf53a4c60931bac1808f5cee6d3c0fe52bbd29a310ad8fd662c",
        1600,
        960,
    ),
    (
        "qwen3-0.6b-q8",
        "Qwen3-ASR-0.6B-Q8_0.gguf",
        850_423_456,
        "f081b2d5e23bd669d92cc331d722a8a0681943b8e6f34b48996fd5c319b5acd8",
        2368,
        1344,
    ),
    (
        "qwen3-1.7b-q8",
        "Qwen3-ASR-1.7B-Q8_0.gguf",
        2_185_030_624,
        "9a0d81792dfea2d5f278b8a63deb3ea6e02139ce42c2301f32ea19c4f77526b7",
        3968,
        2944,
    ),
    (
        "cohere-2-q8",
        "cohere-transcribe-2.0-Q8_0.gguf",
        2_352_361_856,
        "5541edf296d1c2eac72aa299d653ad750dc1161c8986e1a3df560c3f1507d9ca",
        4160,
        2944,
    ),
    (
        "cohere-2-nano-q8",
        "cohere-transcribe-2.0-nano-Q8_0.gguf",
        527_797_280,
        "2afb16bce03e75f2c25aefc3dbc0eaba8734a98a6ddb3bba50147d6b6fcbcd89",
        1984,
        704,
    ),
    (
        "rumble-2-flash-q8",
        "Rumble-2-Flash-Q8_0.gguf",
        557_329_984,
        "bef26807d155ddb50a92aac5c985d51e7cd9206e311b51d640482d1d3e5431af",
        1856,
        896,
    ),
];

/// The rows that left in P13.5, with their files.
const LEFT: [(&str, &str); 3] = [
    ("cohere-q8", "cohere-transcribe-03-2026-Q8_0.gguf"),
    (
        "cohere-arabic-q8",
        "cohere-transcribe-arabic-07-2026-Q8_0.gguf",
    ),
    (
        "nemotron-0.6b-q8",
        "nemotron-3.5-asr-streaming-0.6b-Q8_0.gguf",
    ),
];

/// P13.5's new rows: id, name, address, licence, credit and origin, as read on 2026-12-11.
const NEW: [(&str, &str, &str, &str, &str, &str); 4] = [
    (
        "cohere-2-q8",
        "Cohere Transcribe 2.0",
        "https://huggingface.co/handy-computer/cohere-transcribe-2.0-gguf/resolve/c5ee570b152bafdede71a08da15a10526d889209/cohere-transcribe-2.0-Q8_0.gguf",
        "Apache-2.0",
        "Cohere Labs",
        "https://huggingface.co/CohereLabs/cohere-transcribe-2.0",
    ),
    (
        "cohere-2-nano-q8",
        "Cohere Transcribe 2.0 Nano",
        "https://huggingface.co/handy-computer/cohere-transcribe-2.0-nano-gguf/resolve/e964315c3683c5c767418452ccce0819f455ac11/cohere-transcribe-2.0-nano-Q8_0.gguf",
        "Apache-2.0",
        "Cohere Labs",
        "https://huggingface.co/CohereLabs/cohere-transcribe-2.0-nano",
    ),
    (
        "nemotron-unified-0.6b-q8",
        "Nemotron Labs Unified ASR 0.6B",
        "https://huggingface.co/handy-computer/nemotron-labs-unified-asr-0.6b-gguf/resolve/b4e9896606dea32ab54d35ad8751e54864fb1af2/nemotron-labs-unified-asr-0.6b-Q8_0.gguf",
        "OpenMDW-1.1",
        "NVIDIA",
        "https://huggingface.co/nvidia/nemotron-labs-unified-asr-0.6b",
    ),
    (
        "rumble-2-flash-q8",
        "Rumble 2 Flash",
        "https://huggingface.co/nicolamanzini/Rumble-2-Flash-transcribe-cpp-GGUF/resolve/16579a78af16f526b0a949f8616d6038901686b0/Rumble-2-Flash-Q8_0.gguf",
        "Apache-2.0",
        "Reson8 (built on Qwen3-ASR by Alibaba Cloud)",
        "https://huggingface.co/Reson8/Rumble-2-Flash",
    ),
];

#[test]
fn the_table_holds_exactly_the_trials_eleven_files() {
    let rows = shipped().rows();
    assert_eq!(rows.len(), TRIAL.len());
    for (id, file, bytes, sha, _, _) in TRIAL {
        let row = shipped().named(file).unwrap_or_else(|| panic!("{file}"));
        assert_eq!((row.id.as_str(), row.bytes), (id, bytes), "{file}");
        assert_eq!(row.print.hex(), sha, "{file}");
        let print = Fingerprint::from_hex(sha).unwrap();
        assert_eq!(shipped().printed(&print).map(|r| &r.id), Some(&row.id));
    }
}

#[test]
fn each_rows_memory_is_what_the_trial_measured() {
    for (id, _, _, _, cpu_mb, card_mb) in TRIAL {
        assert_eq!((row(id).cpu_mb, row(id).card_mb), (cpu_mb, card_mb), "{id}");
    }
}

#[test]
fn the_rows_that_left_are_gone_and_the_table_lists_only_their_files() {
    let files = LEFT.map(|(_, file)| file.to_owned());
    assert_eq!(shipped().left(), files);
    for (id, file) in LEFT {
        assert!(shipped().get(id).is_none(), "{id}");
        assert!(shipped().named(file).is_none(), "{file}");
        assert!(!TEXT.contains(id), "{id}");
        assert_eq!(TEXT.matches(file).count(), 1, "{file} is in `left` alone");
    }
}

#[test]
fn the_new_rows_name_their_source_licence_credit_and_origin() {
    for (id, name, link, licence, credit, origin) in NEW {
        let row = row(id);
        assert_eq!(
            (row.name.as_str(), &row.links[..]),
            (name, &[link.to_owned()][..]),
            "{id}"
        );
        let given = (
            row.licence.as_str(),
            row.credit.as_str(),
            row.origin.as_str(),
        );
        assert_eq!(given, (licence, credit, origin), "{id}");
    }
}
