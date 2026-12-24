//! Tests of `usage`.

use super::*;

#[test]
fn usage_lists_every_g1_app() {
    let names: Vec<&str> = AppKind::ALL.iter().map(|a| a.name()).collect();
    assert!(usage().contains(&format!("g1 <{}>", names.join("|"))));
}

#[test]
fn g6_lists_its_apps_and_its_records_but_never_word() {
    let text = usage();
    let line = text
        .lines()
        .find(|l| l.contains("g6 <"))
        .unwrap_or_default();
    let apps = g6::APPS.iter().map(|a| a.name());
    for name in apps.chain(g6rec::NAMES) {
        assert!(line.contains(name), "{text}");
    }
    assert!(!line.contains(AppKind::Word.name()), "{line}");
}

#[test]
fn g5_runs_plain_and_names_admin_as_the_owners_manual_check() {
    let text = usage();
    assert!(text.contains(&format!("g5 <{}>", g5::PLAIN)), "{text}");
    let admin = text
        .lines()
        .find(|l| l.contains(&format!("g5 {}", g5::ADMIN)));
    assert!(admin.is_some_and(|l| l.contains("manual")), "{text}");
}

#[test]
fn g12_runs_on_the_product_and_g8_lists_its_hook_names() {
    let text = usage();
    assert!(text.contains(&format!("g12 <{NAME}>")), "{text}");
    let (hook, weak) = (g8hook::HOOK, g8hook::HOOK_WEAK);
    let g8 = format!("|{hook}|{weak}|");
    assert!(
        text.lines().any(|l| l.contains("g8 <") && l.contains(&g8)),
        "{text}"
    );
    let told = text.lines().find(|l| l.contains(&format!("g8 {hook}")));
    assert!(
        told.is_some_and(|l| l.contains(weak) && l.contains("test build")),
        "{text}"
    );
    let arabic = text
        .lines()
        .find(|l| l.contains(&format!("g8 {}", g8lang::ARABIC)));
    assert!(arabic.is_some_and(|l| l.contains("back")), "{text}");
    let lang = g8lang::LANG;
    assert!(
        text.lines()
            .any(|l| l.contains("g8 <") && l.contains(&format!("|{lang}|"))),
        "{text}"
    );
    let told = text.lines().find(|l| l.contains(&format!("g8 {lang} ")));
    assert!(
        told.is_some_and(|l| l.contains("switch") && l.contains("back")),
        "{text}"
    );
}

#[test]
fn p7_lists_g27_g21s_product_half_and_g8_predict() {
    let text = usage();
    assert!(text.contains(&format!("g27 <{NAME}>")), "{text}");
    assert!(
        text.contains(&format!("g21 <{}>", g21::NAMES.join("|"))),
        "{text}"
    );
    assert!(g21::NAMES.contains(&NAME), "G21's product half");
    let predict = format!("|{}>", g8predict::PREDICT);
    assert!(
        text.lines()
            .any(|l| l.contains("g8 <") && l.contains(&predict)),
        "{text}"
    );
    let told = text
        .lines()
        .find(|l| l.contains(&format!("g8 {}", g8predict::PREDICT)));
    assert!(
        told.is_some_and(|l| l.contains("settings come back")),
        "{text}"
    );
    let own = text.lines().find(|l| l.starts_with(&format!("g21 {NAME}")));
    assert!(
        own.is_some_and(|l| l.contains("close the product first")),
        "{text}"
    );
}

#[test]
fn every_command_line_names_kx_gates() {
    let text = usage();
    assert!(!text.contains("harness"), "{text}");
    assert!(text.starts_with("usage: kx-gates g1 "), "{text}");
    let lines = text.lines().filter(|l| l.contains('<'));
    assert!(lines.clone().count() > 1);
    for line in lines {
        assert!(line.contains("kx-gates "), "{line}");
    }
}

#[test]
fn g19_lists_its_seven_runs_and_asks_to_close_the_product_first() {
    let text = usage();
    let (read, beside, terms) = (g19chips::READ, g19chips::BESIDE, g19chips::TERMINALS);
    let (look, hung, core) = (g19chips::LOOK, g19chips::HUNG, g19::CORE);
    let runs = format!("g19 <{core}|{NAME}|{read}|{beside}|{terms}|{hung}|{look}>");
    assert!(text.contains(&runs), "{text}");
    let told = |run: &str| text.lines().find(|l| l.starts_with(&format!("g19 {run} ")));
    for run in [beside, look] {
        let free = told(run).is_some_and(|l| l.contains("starts nothing"));
        assert!(free, "{run}: {text}");
    }
    for run in [NAME, terms, hung] {
        let asks = told(run).is_some_and(|l| l.contains("close the product first"));
        assert!(asks, "{run}: {text}");
    }
}

#[test]
fn p9_lists_g23_on_the_product_only_and_asks_to_close_it_first() {
    let text = usage();
    assert!(text.contains(&format!("g23 <{NAME}>")), "{text}");
    assert!(!text.contains(&format!("g23 <{FACE}>")), "{text}");
    let told = text.lines().find(|l| l.starts_with(&format!("g23 {NAME}")));
    assert!(
        told.is_some_and(|l| l.contains("close the product first")),
        "{text}"
    );
}

#[test]
fn p12_lists_g24_on_the_product_only_and_asks_to_close_it_first() {
    let (text, trap) = (usage(), crate::g24::TRAP);
    assert!(text.contains(&format!("g24 <{NAME}|{trap}>")), "{text}");
    assert!(!text.contains(&format!("{FACE}|{trap}")), "{text}");
    for name in [NAME, trap] {
        let told = text
            .lines()
            .find(|l| l.starts_with(&format!("g24 {name} ")));
        assert!(
            told.is_some_and(|l| l.contains("close the product first")),
            "{name}: {text}"
        );
    }
}

#[test]
fn p8_lists_g20_on_the_product_and_g8_clip_and_warns_of_the_clipboard() {
    let text = usage();
    let g20 = format!("g20 <{}|{NAME}|{}>", names(&g20::APPS), workertok::WORKER);
    assert!(text.contains(&g20), "{text}");
    let clip = format!("|{}|", g8clip::CLIP);
    assert!(
        text.lines()
            .any(|l| l.contains("g8 <") && l.contains(&clip)),
        "{text}"
    );
    let starts = format!("g20 {NAME}, g8 {} and g25 start", g8clip::CLIP);
    let told = text.lines().find(|l| l.starts_with(&starts));
    let warns =
        |l: &str| l.contains("overwrite the clipboard") && l.contains("close the product first");
    assert!(told.is_some_and(warns), "{text}");
    let worker = text
        .lines()
        .find(|l| l.starts_with(&format!("g20 {}", workertok::WORKER)));
    assert!(worker.is_some_and(|l| l.contains("only reads")), "{text}");
}

#[test]
fn p11_lists_g22s_runs_and_says_which_move_nothing() {
    let text = usage();
    let runs = format!("g22 <{NAME}|{}|{}>", g22::BENCH, g22::STAGED);
    assert!(text.contains(&runs), "{text}");
    let told = |name: &str| {
        text.lines()
            .find(|l| l.starts_with(&format!("g22 {name} ")))
    };
    let still = |l: &str| l.contains("moves nothing");
    let build = |l: &str| l.contains(&g22::worker_build()) && l.contains(g22::CARD_SDK);
    assert!(
        told(g22::BENCH).is_some_and(|l| still(l) && build(l)),
        "{text}"
    );
    assert!(told(g22::STAGED).is_some_and(still), "{text}");
    let product = told(NAME).is_some_and(|l| l.contains(&g22::app_build()) && l.contains("close"));
    assert!(product, "{text}");
    let voiced = format!("g22 {NAME} and g22 {} ", g22::BENCH);
    let hint = text.lines().find(|l| l.starts_with(&voiced));
    assert!(
        hint.is_some_and(|l| l.contains(&g22::voice_build())),
        "{text}"
    );
}

#[test]
fn g22_on_the_product_says_its_cloud_line_borrows_keys_and_uses_the_allowance() {
    let text = usage();
    let cloud = text
        .lines()
        .find(|l| l.starts_with(&format!("g22 {NAME} with {DAILY} ")));
    let says =
        |l: &str| l.contains(LOCAL_FILE) && l.contains("sealed key") && l.contains("allowance");
    assert!(cloud.is_some_and(says), "{text}");
}

#[test]
fn only_g22_on_the_product_or_its_bench_trial_takes_a_device_in_place_of_its_setting() {
    let text = usage();
    let (flag, model, bench) = (g22::DEVICE_FLAG, g22::MODEL_FLAG, g22::BENCH);
    let offered: Vec<&str> = text.lines().filter(|l| l.contains(flag)).collect();
    let forms: Vec<&&str> = offered
        .iter()
        .filter(|l| l.contains(&format!("{PROG} g22")))
        .collect();
    let product = format!("{PROG} g22 {NAME} [{flag} <");
    let trial = format!("{PROG} g22 {bench} {model} <");
    let shaped = |l: &&&str| {
        l.contains(&product) || (l.contains(&trial) && l.contains(&format!("[{flag} <")))
    };
    assert!(
        forms.len() == 2 && forms.iter().all(shaped),
        "{NAME}'s form and the trial's: {text}"
    );
    let device = offered
        .iter()
        .find(|l| l.starts_with(&format!("g22 {NAME} {flag} ")));
    let names = format!("{}, {} or", DevicePick::CPU, DevicePick::AUTO);
    let instead = |l: &&str| l.contains("[g22_product] device") && l.contains(&names);
    assert!(device.is_some_and(instead), "{text}");
}

#[test]
fn g22s_trial_says_what_it_takes_and_prints_never_the_text() {
    let text = usage();
    let line = text
        .lines()
        .find(|l| l.starts_with(&format!("g22 {} {} ", g22::BENCH, g22::MODEL_FLAG)));
    let says = |l: &str| {
        let takes =
            l.contains("row's id") && l.contains("full path") && l.contains(DevicePick::CPU);
        takes && l.contains("cpu_mb") && l.contains("card_mb") && l.contains("never the text")
    };
    assert!(line.is_some_and(says), "{text}");
}

#[test]
fn shots_names_each_of_its_words_and_where_its_pictures_go() {
    let text = usage();
    let line = text
        .lines()
        .find(|l| l.contains("shots ["))
        .unwrap_or_default();
    for word in ["--only", "--lang", "--look", "--keep", "--plan"] {
        assert!(line.contains(word), "{word}: {text}");
    }
    assert!(
        text.lines()
            .any(|l| l.starts_with("shots takes") && l.contains("website")),
        "{text}"
    );
}
