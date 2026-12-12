//! Icon tests against the shipped `icons.toml`.

use super::*;

fn text() -> String {
    crate::ICONS.to_string()
}

/// The top bar's grip line, which the refusal tests spoil.
const GRIP: &str = "grip = \"grip-horizontal\"";

/// The owner's icon for each shortcut with one (P6 plan, 2026-10-23); F1 to F12 show their text.
const SHORTCUTS: [(&str, &str); 25] = [
    ("copy", "copy"),
    ("paste", "clipboard-paste"),
    ("cut", "scissors"),
    ("select-all", "text-select"),
    ("undo", "undo-2"),
    ("redo", "redo-2"),
    ("copy-all", "clipboard-copy"),
    ("cut-all", "square-scissors"),
    ("delete-all", "eraser"),
    ("find", "search"),
    ("save", "save"),
    ("print", "printer"),
    ("emoji", "smile"),
    ("switch-app", "arrow-left-right"),
    ("show-desktop", "monitor-down"),
    ("file-explorer", "folder-open"),
    ("lock-pc", "lock"),
    ("task-manager", "activity"),
    ("close-window", "square-x"),
    ("new-tab", "plus"),
    ("close-tab", "x"),
    ("reopen-tab", "history"),
    ("refresh", "refresh-cw"),
    ("zoom-in", "a-arrow-up"),
    ("zoom-out", "a-arrow-down"),
];

#[test]
fn the_icons_load_with_no_theme_button_as_settings_picks_the_theme() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let old = text().replacen(GRIP, &format!("{GRIP}\ntheme = \"palette\""), 1);
    let e = parse(&old).expect_err("Settings picks the theme (P13)");
    assert!(e.contains("theme"), "{e}");
    assert_eq!(
        (i.bar.mode.as_str(), i.bar.mode_on.as_str()),
        ("moon", "sun")
    );
    assert!(!i.keys.contains_key("win"), "[system_key] decides it");
    assert_eq!(i.keys["enter"], "corner-down-left", "mock-up keyInner");
    assert_eq!(
        (i.lang.cycle.as_str(), i.lang.list.as_str()),
        ("globe", "chevron-up")
    );
    assert_eq!(i.lang.current, "check", "the list's current row");
    assert_eq!(i.dpad.stop, "square");
    assert_eq!(
        (i.page.back.as_str(), i.page.on.as_str()),
        ("chevron-up", "chevron-down")
    );
    assert_eq!(i.notice.icon, "keyboard");
    assert_eq!(
        (i.tray.show.as_str(), i.tray.quit.as_str()),
        ("keyboard", "power")
    );
    assert!(i.names().contains(&"palette"), "Settings' Look section");
}

#[test]
fn each_shortcut_shows_the_owners_icon_and_the_f_keys_show_their_text() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let got: Vec<(&str, &str)> = i
        .shortcuts
        .iter()
        .map(|(id, n)| (id.as_str(), n.as_str()))
        .collect();
    let mut want = SHORTCUTS.to_vec();
    want.sort_unstable();
    assert_eq!(got, want);
    assert!(!i.shortcuts.contains_key("f5"), "F5 shows its text");
    assert_eq!(i.layer.next, "chevron-right", "the Next key");
    let named = i.named();
    assert!(named.contains(&("shortcuts.zoom-in".into(), "a-arrow-up")));
    assert!(named.contains(&("layer.next".into(), "chevron-right")));
}

#[test]
fn a_name_that_is_not_a_plain_file_name_is_refused() {
    for bad in ["../x", "Palette", "", "a b", "x.svg"] {
        let t = text().replacen(GRIP, &format!("grip = {bad:?}"), 1);
        let e = parse(&t).expect_err(bad);
        assert!(e.contains("bar.grip"), "{bad}: {e}");
    }
}

#[test]
fn a_bad_tray_or_page_name_is_refused_with_where_it_is_used() {
    let t = text().replacen("quit = \"power\"", "quit = \"Power\"", 1);
    assert!(parse(&t).expect_err("a capital").contains("tray.quit"));
    let t = text().replacen("on = \"chevron-down\"", "on = \"../x\"", 1);
    assert!(parse(&t).expect_err("a path").contains("page.on"));
}

#[test]
fn a_bad_shortcut_or_next_icon_is_refused_with_where_it_is_used() {
    let t = text().replacen("cut = \"scissors\"", "cut = \"Scissors\"", 1);
    assert!(parse(&t).expect_err("a capital").contains("shortcuts.cut"));
    let t = text().replacen("next = \"chevron-right\"", "next = \"../x\"", 1);
    assert!(parse(&t).expect_err("a path").contains("layer.next"));
    let t = text().replacen("next = \"chevron-right\"", "nxt = \"chevron-right\"", 1);
    assert!(parse(&t).expect_err("a typo").contains("nxt"));
}

#[test]
fn the_chip_lane_and_its_menu_show_the_controllers_icons() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let w = &i.words;
    let got = [
        &w.domain, &w.email, &w.saved, &w.more, &w.undo, &w.locked, &w.fill, &w.menu, &w.forget,
        &w.pause, &w.resume, &w.power, &w.cancel,
    ];
    let want = [
        "at-sign",
        "at-sign",
        "key-round",
        "chevron-right",
        "undo-2",
        "lock",
        "key-round",
        "square-menu",
        "eraser",
        "eye-off",
        "eye",
        "power",
        "x",
    ];
    assert_eq!(got.map(String::as_str), want);
    assert!(i.named().contains(&("words.menu".into(), "square-menu")));
    let fill = ("words.fill".into(), "key-round");
    assert!(i.named().contains(&fill), "the Quick-fill chip");
}

#[test]
fn a_bad_words_icon_is_refused_with_where_it_is_used() {
    let t = text().replacen("forget = \"eraser\"", "forget = \"Eraser\"", 1);
    assert!(parse(&t).expect_err("a capital").contains("words.forget"));
}

#[test]
fn a_misspelt_or_missing_button_is_refused() {
    let typo = text().replacen(GRIP, "gripp = \"grip-horizontal\"", 1);
    assert!(parse(&typo).expect_err("a typo").contains("gripp"));
}

#[test]
fn the_clipboard_panel_shows_its_icons_by_role() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let want = "title=clipboard-clock search=search close=x kind_text=file-text kind_link=link \
                kind_image=image kind_file=file kind_media=film pin=pin unpin=pin-off preview=eye \
                delete=trash-2 insert=clipboard-paste cancel=x shown=check room=hard-drive \
                folder=folder-open back=arrow-left";
    let named = i.clip.named();
    let got = named.map(|(role, name)| format!("{}={name}", role.trim_start_matches("clip.")));
    let want: Vec<&str> = want.split_whitespace().collect();
    assert_eq!(
        got.as_slice(),
        want.as_slice(),
        "mock-up buildClip and TYPEICON"
    );
    assert!(i.named().contains(&("clip.kind_media".into(), "film")));
    let t = text().replacen("unpin = \"pin-off\"", "unpin = \"Pin-off\"", 1);
    assert!(parse(&t).expect_err("a capital").contains("clip.unpin"));
}

#[test]
fn the_selection_keycaps_show_the_owners_icons_by_chip() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let got = i.chips.named().map(|(role, name)| format!("{role}={name}"));
    let want = [
        "chips.copy=copy",
        "chips.cut=scissors",
        "chips.paste=clipboard-paste",
        "chips.translate=languages",
        "chips.tick=check",
    ];
    assert_eq!(got, want, "design \"The keycaps\"");
    assert!(i.named().contains(&("chips.translate".into(), "languages")));
    let t = text().replacen("translate = \"languages\"", "translate = \"Languages\"", 1);
    assert!(
        parse(&t)
            .expect_err("a capital")
            .contains("chips.translate")
    );
}

#[test]
fn the_quick_fill_panel_shows_its_icons_by_role() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let want = "title=key-round search=search new=plus backup=archive close=x back=arrow-left \
                edit=text-select save=check cancel=x delete=trash-2 add_field=plus own_label=tag \
                shown=check kind_person=user kind_login=globe kind_wifi=wifi kind_card=id-card \
                kind_note=sticky-note kind_other=key-round label=tag user=user password=key-round \
                both=arrow-right-to-line insert=clipboard-paste open=chevron-right show=eye \
                hide=eye-off hidden_on=check hidden_off=square paste=clipboard-paste \
                make=wand-sparkles waiting=archive remove=minus pick=check place_cloud=cloud \
                place_removable=usb place_drive=hard-drive place_folder=folder place_file=file-input \
                back_up_now=archive add_place=plus change_password=key-round checks_on=check \
                checks_off=square bring_back=history keepass=file-input other_folder=folder-open \
                here=check done=check lock=lock";
    let named = i.fill.named();
    let got: Vec<_> = named
        .map(|(role, name)| format!("{}={name}", role.trim_start_matches("fill.")))
        .collect();
    let want: Vec<&str> = want.split_whitespace().collect();
    assert_eq!(got, want, "design \"The panel\"");
    assert!(i.named().contains(&("fill.make".into(), "wand-sparkles")));
    let t = text().replacen("make = \"wand-sparkles\"", "make = \"Wand\"", 1);
    assert!(parse(&t).expect_err("a capital").contains("fill.make"));
}

#[test]
fn the_dictation_bar_and_its_tray_row_show_the_mock_ups_icons() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let want = "cancel=x stop=square gear=settings-2 close=x copy=copy copied=check undo=undo-2 \
                anyway=rotate-ccw again=rotate-ccw listen=mic download=download service=file \
                service_key=key-round local=cpu cloud=cloud device=cpu \
                transcribing=audio-lines text=captions password=lock note=square-x notes.cancelled=x \
                notes.checking=refresh-cw \
                notes.folder=folder notes.full=hard-drive notes.language=languages notes.mic-busy=mic-off \
                notes.mic-refused=mic-off notes.net=wifi notes.no-fit=cpu notes.no-language=languages \
                notes.no-mic=mic-off notes.no-model=hard-drive notes.nothing=mic-off notes.print=download \
                notes.taken=file notes.unplugged=mic-off";
    let got: Vec<_> = i
        .voice
        .named()
        .into_iter()
        .map(|(role, name)| format!("{}={name}", role.trim_start_matches("voice.")))
        .collect();
    let want: Vec<&str> = want.split_whitespace().collect();
    assert_eq!(got, want, "design/voice-bar.js bar() and voice-cloud.js");
    assert_eq!(i.tray.voice, "mic", "the Dictation key's icon");
    assert!(
        i.named()
            .contains(&("voice.notes.no-mic".into(), "mic-off"))
    );
    let t = text().replacen("no-fit = \"cpu\"", "no-fit = \"Cpu\"", 1);
    assert!(
        parse(&t)
            .expect_err("a capital")
            .contains("voice.notes.no-fit")
    );
    let t = text().replacen("voice = \"mic\"", "voice = \"../mic\"", 1);
    assert!(parse(&t).expect_err("a path").contains("tray.voice"));
}

#[test]
fn the_voice_panel_shows_the_mock_ups_icons() {
    let i = parse(crate::ICONS).expect("icons.toml loads");
    let want = "room=hard-drive minus=minus plus=plus before=chevron-left after=chevron-right pinned=pin \
                ticked=check unpin=pin-off slow=cpu untested=languages folder=folder pages.card=file-text \
                pages.cloud=cloud pages.compare=scale pages.device=cpu pages.folders=folder-open \
                pages.history=history pages.home=mic pages.models=audio-lines pages.options=settings-2 \
                pages.service=key-round buttons.again=rotate-ccw buttons.back=arrow-left buttons.cancel=x \
                buttons.change=folder buttons.check=activity buttons.close=x buttons.compare=mic buttons.copy=copy \
                buttons.delete=trash-2 buttons.delete-all=trash-2 buttons.download=download \
                buttons.facts=file-text buttons.here=check buttons.insert=clipboard-paste buttons.lines=key-round \
                buttons.link=link buttons.off=power buttons.on=power buttons.open=folder-open \
                buttons.paste=clipboard-paste buttons.pause=pause buttons.pin=pin buttons.remove=trash-2 \
                buttons.rerun=rotate-ccw buttons.resume=play buttons.summary=list-ordered buttons.test=activity \
                buttons.use=check \
                marks.cloud=cloud marks.done=check marks.download=download marks.failed=x \
                marks.needs-address=globe marks.needs-key=key-round marks.not-here=x marks.off=power marks.on=check \
                marks.other=file marks.passed=check marks.ready=check marks.run-failed=x marks.unavailable=x \
                marks.untested=activity marks.used=check tops.best=check tops.failed=x tops.kept=check \
                tops.step=scale kinds.auto=arrow-left-right kinds.built-in=gpu kinds.card=gpu kinds.cpu=cpu \
                cloud.no-test=activity cloud.off=power cloud.ok=check cloud.read=history cloud.site=key-round \
                cloud.switch=cloud cloud.testing=activity cloud.untested=activity hints.insert=clipboard-paste";
    let got: Vec<_> = (i.voice.panel.named().into_iter())
        .map(|(role, name)| format!("{}={name}", role.trim_start_matches("voice.panel.")))
        .collect();
    let want: Vec<&str> = want.split_whitespace().collect();
    assert_eq!(got, want, "design/voice-bar.js PAGE and voice-cloud.js");
    let named = i.named();
    assert!(named.contains(&("voice.panel.kinds.card".into(), "gpu")));
    let t = text().replacen("built-in = \"gpu\"", "built-in = \"Gpu\"", 1);
    assert!(
        parse(&t)
            .expect_err("a capital")
            .contains("voice.panel.kinds.built-in")
    );
}

/// The Settings window's header and tray row.
mod settings;
/// Snip's keys, tools and tray row.
mod snip;
/// The system key's icon per host.
mod system;
