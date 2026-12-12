//! Every row is valid: HTTPS addresses at a fixed revision on a listed host, a download ask the port takes, languages
//! with the model's own codes, a licence, and memory in range.

use super::*;
use crate::settings::VoiceSettings;
use kx_module_api::ports::{
    CardId, CardUse, Fingerprint, LINK_SCHEME, Link, PART_EXT, SpeechModel, TAG_LEN, fits_iso,
};
use std::collections::BTreeSet;

/// Hugging Face's download hosts by region, from its firewall table (huggingface.co/docs/hub/models-downloading) and
/// its Xet bridge.
const REGIONS: [&str; 6] = [
    "us.aws.cdn.hf.co",
    "us.gcp.cdn.hf.co",
    "cdn-lfs-us-1.hf.co",
    "cdn-lfs-eu-1.hf.co",
    "transfer.xethub-eu.hf.co",
    "cas-bridge.xethub.hf.co",
];

#[test]
fn every_address_is_https_at_a_fixed_revision_on_a_listed_host() {
    for row in shipped().rows() {
        assert!(!row.links.is_empty(), "{}", row.id);
        for link in &row.links {
            assert!(Link::new(link.clone()).is_ok(), "{link}");
            let rest = link.strip_prefix(LINK_SCHEME).unwrap();
            let (host, path) = rest.split_once('/').unwrap();
            assert!(row.hosts.iter().any(|h| h == host), "{link}");
            assert!(path.ends_with(&format!("/{}", row.file)), "{link}");
            let fixed = path.split('/').any(|p| {
                p.len() == 40
                    && p.bytes()
                        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            });
            assert!(fixed, "{link} names no commit");
            assert!(!path.contains("/main/"), "{link}");
        }
    }
}

#[test]
fn every_row_makes_a_download_the_port_takes() {
    let s = VoiceSettings::from_defaults().unwrap();
    for row in shipped().rows() {
        let ask = row
            .fetch(&folder(), s.job(), s.min_free_mb, s.stall_s)
            .unwrap();
        assert_eq!(ask.check(), Ok(()), "{}", row.id);
        assert_eq!(
            (ask.bytes, ask.print, ask.links.len()),
            (row.bytes, row.print, row.links.len())
        );
        assert_eq!(ask.file.expose(), &folder().join(&row.file));
        let part = ask.part().unwrap();
        assert!(part.to_string_lossy().ends_with(PART_EXT), "{}", row.id);
        assert_eq!(ask.hosts, row.hosts);
    }
}

#[test]
fn every_rows_download_may_follow_hugging_faces_redirects_in_every_region() {
    let s = VoiceSettings::from_defaults().unwrap();
    for row in shipped().rows() {
        let ask = row
            .fetch(&folder(), s.job(), s.min_free_mb, s.stall_s)
            .unwrap();
        for host in REGIONS {
            assert!(ask.reaches(host), "{} {host}", row.id);
        }
        for host in ["hf.co", "hf.co.evil.example", "cdn.huggingface.co"] {
            assert!(!ask.reaches(host), "{} {host}", row.id);
        }
    }
}

#[test]
fn the_tables_dot_entries_are_exactly_hf_co_so_a_new_one_needs_a_reviewed_test_change() {
    let rows = shipped().rows();
    let dots: BTreeSet<&str> = (rows.iter().flat_map(|r| &r.hosts))
        .map(String::as_str)
        .filter(|h| h.starts_with('.'))
        .collect();
    let why = "the host rule takes any two-name suffix, such as .co.uk or .github.io";
    assert_eq!(dots, BTreeSet::from([".hf.co"]), "{why}");
}

#[test]
fn every_row_names_its_languages_with_the_models_own_codes() {
    let s = VoiceSettings::from_defaults().unwrap();
    for row in shipped().rows() {
        assert!(!row.langs.is_empty(), "{}", row.id);
        for (lang, code) in &row.langs {
            assert!(fits_iso(lang), "{}: {lang}", row.id);
            assert!(
                TAG_LEN.contains(&code.len()) && code.bytes().all(|b| b.is_ascii_graphic()),
                "{code}"
            );
            let model = row.model(&folder(), lang).unwrap();
            assert_eq!(
                (model.lang.as_str(), model.runner.as_str()),
                (code.as_str(), "transcribe")
            );
            assert_eq!(model.cpu_mb, row.cpu_mb);
            assert_eq!(
                s.ask(Some(model), None).check(),
                Ok(()),
                "{}: {lang}",
                row.id
            );
        }
        assert!(
            row.model(&folder(), "kl").is_none(),
            "no model knows Greenlandic"
        );
    }
}

#[test]
fn the_languages_match_what_the_engine_listed() {
    for id in ["parakeet-v3-q8", "canary-v2-q8", "nemotron-unified-0.6b-q8"] {
        assert_eq!(
            (row(id).langs.len(), row(id).code("ar")),
            (25, None),
            "{id} knows no Arabic"
        );
    }
    let same = |a: &str, b: &str| assert_eq!(row(a).langs, row(b).langs, "{a} lists {b}'s codes");
    same("nemotron-unified-0.6b-q8", "parakeet-v3-q8");
    same("rumble-2-flash-q8", "qwen3-0.6b-q8");
    same("cohere-2-nano-q8", "cohere-2-q8");
    let cohere = row("cohere-2-q8");
    assert_eq!((cohere.langs.len(), cohere.code("ar")), (14, Some("ar")));
    assert_eq!(row("rumble-2-flash-q8").code("fil"), Some("fil"));
    let small = row("whisper-small-q5km");
    for (lang, code) in [("jv", "jw"), ("nb", "no"), ("fil", "tl"), ("haw", "haw")] {
        assert_eq!(small.code(lang), Some(code), "{lang}");
    }
    assert_eq!(
        (small.code("yue"), row("whisper-turbo-q5km").code("yue")),
        (None, Some("yue"))
    );
    assert_eq!(row("qwen3-1.7b-q8").code("fil"), Some("fil"));
}

#[test]
fn every_row_has_a_licence_a_credit_and_memory_in_range() {
    let licences = ["MIT", "Apache-2.0", "CC-BY-4.0", "OpenMDW-1.1"];
    for row in shipped().rows() {
        assert!(licences.contains(&row.licence.as_str()), "{}", row.id);
        assert!(!row.credit.is_empty() && !row.name.is_empty(), "{}", row.id);
        assert!(Link::new(row.origin.clone()).is_ok(), "{}", row.id);
        assert!(SpeechModel::CPU_MB.contains(&row.cpu_mb), "{}", row.id);
        assert!(CardUse::NEED_MB.contains(&row.card_mb), "{}", row.id);
        assert!(
            row.id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-.".contains(&b))
        );
    }
    assert_eq!(row("parakeet-v3-q8").licence, "CC-BY-4.0");
    let live: Vec<&str> = (shipped().rows().iter())
        .filter(|r| r.live)
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(live, ["nemotron-unified-0.6b-q8"], "the streaming model");
}

#[test]
fn a_row_asks_its_card_with_the_margin() {
    let id = CardId::new("Vulkan1").unwrap();
    let card = row("cohere-2-q8").card(id.clone(), 512);
    assert_eq!(
        card,
        CardUse {
            id,
            need_mb: 2944,
            margin_mb: 512
        }
    );
}

#[test]
fn files_are_known_by_name_in_any_case_and_by_extension() {
    let t = shipped();
    assert_eq!(
        t.named("PARAKEET-TDT-0.6B-V3-Q8_0.GGUF")
            .map(|r| r.id.as_str()),
        Some("parakeet-v3-q8")
    );
    assert!(t.named("ggml-small-q5_1.bin").is_none());
    assert_eq!(t.exts(), ["gguf", "bin"]);
    for (name, model) in [
        ("x.gguf", true),
        ("x.GGUF", true),
        ("ggml-small.bin", true),
        ("x.exe", false),
        ("gguf", false),
    ] {
        assert_eq!(t.is_model_file(name), model, "{name}");
    }
    let unknown = Fingerprint::new([7; Fingerprint::BYTES]);
    assert!(t.printed(&unknown).is_none());
}
