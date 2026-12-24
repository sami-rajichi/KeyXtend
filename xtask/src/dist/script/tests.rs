//! Tests of the file the installer's script takes in: its names and values come from the tables, the version and the
//! stage.

use super::*;
use crate::dist::config::tests::shipped;
use crate::dist::facts::tests::sample;

/// The rendered file for a stage of `files` at `C:\s`.
fn rendered(files: &[&str]) -> String {
    let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    let agreements: Vec<(String, PathBuf)> = ["en", "fr", "ar"]
        .map(|l| {
            (
                l.to_owned(),
                PathBuf::from(format!(r"C:\m\agreement\{l}.txt")),
            )
        })
        .to_vec();
    let notices: Vec<PathBuf> = agreements.iter().map(|(_, p)| p.clone()).collect();
    let images = [
        PathBuf::from(r"C:\i\64.png"),
        PathBuf::from(r"C:\i\128.png"),
    ];
    let inputs = Inputs {
        stage: Path::new(r"C:\s"),
        files: &files,
        program: "keyxtend.exe",
        helper: "keyxtend-setup.exe",
        program_sha256: "ab12",
        install_mb: 176,
        agreements: &agreements,
        notices: &notices,
        notices_dir: "licenses",
        agreement_ext: ".md",
        script_dir: Path::new(r"C:\w\packaging\windows"),
        icon: Path::new(r"C:\w\packaging\windows\keyxtend.ico"),
        images: &images,
        side: Path::new(r"C:\m\side.png"),
    };
    render(&sample(), &shipped(), &inputs).unwrap()
}

/// True when `text` holds `line` as a whole line.
fn has(text: &str, line: &str) -> bool {
    text.lines().any(|l| l == line)
}

/// Lines the rendered file must hold, each value from its table.
const WANT: [&str; 44] = [
    "#define AppId '{{D3A62547-AA4E-4CBE-BC42-0E80A7A02366}'",
    r"#define UninstallKey 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{D3A62547-AA4E-4CBE-BC42-0E80A7A02366}_is1'",
    "#define CertMark 'KeyXtend on this PC'",
    "#define CertSubject 'CN=KeyXtend on this PC'",
    "#define Product 'KeyXtend'",
    "#define Version '0.9.11-test'",
    "#define VersionNumbers '0.9.11.0'",
    "#define VersionParts '0,9,11,0'",
    "#define HelperCopy 'keyxtend.exe.signing'",
    "#define MakerUrl 'https://github.com/sami-rajichi'",
    "#define Website 'https://sami-rajichi.github.io/KeyXtend/'",
    "#define QuitFlag '--quit'",
    "#define SettingsFlag '--settings'",
    "#define SettingsIcon '1'",
    "#define SettingsId 'KeyXtend.Settings'",
    r"#define Mutex 'Local\KeyXtend.Running'",
    r"#define RunKey 'Software\Microsoft\Windows\CurrentVersion\Run'",
    "#define RunValue 'KeyXtend'",
    r#"#define RunData '"""{app}\keyxtend.exe"" --sign-in"'"#,
    "#define FullPowers '/FULLPOWERS'",
    "#define SignSwitch '--sign'",
    "#define RemoveSwitch '--remove'",
    "#define CodeInUse '6'",
    "#define CodeNotStarted '1'",
    "#define CodeStop '13'",
    "#define ProgramSha256 'ab12'",
    "#define InstallMb '176'",
    "#define WizardSize '140'",
    "#define ButtonHeight '44'",
    "#define RowHeight '44'",
    "#define SignInTask 'signin'",
    "#define QuitCalls '2'",
    "#define ListSep ','",
    "#define SessionUser 'LoggedOnUserSID'",
    r"#define LocalData 'AppData\Local'",
    "#define InstalledVersion 'DisplayVersion'",
    "#define HelperTries '3'",
    "#define MediaDlls 'mfplat.dll,mfreadwrite.dll'",
    "#define DataDir 'KeyXtend'",
    "#define PersonData 'LOCALAPPDATA'",
    r"#define ProfilesKey 'SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList'",
    "#define AgreementUrl 'https://github.com/sami-rajichi/KeyXtend/blob/v0.9.11-test/packaging/agreement/'",
    r"#define SmallImages 'C:\i\64.png,C:\i\128.png'",
    r"#define SideImage 'C:\m\side.png'",
];

#[test]
fn every_value_is_a_define_from_its_table() {
    let s = rendered(&["keyxtend.exe"]);
    for line in WANT {
        assert!(has(&s, line), "missing {line}\n{s}");
    }
}

#[test]
fn every_helper_code_has_a_define_and_a_message() {
    let s = rendered(&[]);
    let facts = sample();
    for (name, code) in &facts.codes {
        let line = format!("#define {} '{code}'", codes::define(name));
        assert!(has(&s, &line), "missing {line}");
    }
    let reasons = s.lines().find_map(|l| l.strip_prefix("#define Reasons '"));
    let reasons = reasons.unwrap_or_default().trim_end_matches('\'');
    assert!(reasons.starts_with("1:FailStart,2:FailRun,"), "{reasons}");
    assert_eq!(reasons.split(LIST_SEP).count(), facts.codes.len() - 1);
}

#[test]
fn each_language_has_inno_s_messages_ours_and_its_agreement() {
    let s = rendered(&[]);
    let en = r#"Name: "en"; MessagesFile: "compiler:Default.isl,C:\w\packaging\windows\lang\en.isl"; LicenseFile: "C:\m\agreement\en.txt""#;
    let ar = r#"Name: "ar"; MessagesFile: "compiler:Languages\Arabic.isl,C:\w\packaging\windows\lang\ar.isl"; LicenseFile: "C:\m\agreement\ar.txt""#;
    assert!(has(&s, en) && has(&s, ar), "{s}");
    assert!(has(&s, "fr.SettingsName=Paramètres de KeyXtend"), "{s}");
    assert!(has(&s, "ar.SettingsName=إعدادات KeyXtend"), "{s}");
}

#[test]
fn an_install_deletes_the_settings_entry_of_every_other_language() {
    let s = rendered(&[]);
    let want = [
        r#"Type: files; Name: "{autoprograms}\KeyXtend Settings.lnk"; Languages: fr ar"#,
        r#"Type: files; Name: "{autoprograms}\Paramètres de KeyXtend.lnk"; Languages: en ar"#,
        r#"Type: files; Name: "{autoprograms}\إعدادات KeyXtend.lnk"; Languages: en fr"#,
    ];
    let start = s.find("\n[InstallDelete]\n").expect("the section");
    let lines: Vec<&str> = s[start..].lines().skip(2).take(want.len()).collect();
    assert_eq!(lines, want);
}

#[test]
fn a_settings_name_two_languages_share_stays_in_both() {
    let mut facts = sample();
    facts.settings_names = [("en", "S"), ("fr", "S"), ("ar", "T{")]
        .map(|(l, n)| (l.to_owned(), n.to_owned()))
        .to_vec();
    let mut out = String::new();
    entries::stale(&mut out, &facts);
    let shared = r#"Type: files; Name: "{autoprograms}\S.lnk"; Languages: ar"#;
    let braced = r#"Type: files; Name: "{autoprograms}\T{{.lnk"; Languages: en fr"#;
    assert!(has(&out, shared) && has(&out, braced), "{out}");
}

#[test]
fn each_staged_file_installs_in_its_own_folder() {
    let s = rendered(&["keyxtend.exe", "qml/QtQuick/qmldir", "odd{name}.dll"]);
    let want = [
        r#"Source: "C:\s\keyxtend.exe"; DestDir: "{app}"; Flags: ignoreversion uninsrestartdelete"#,
        r#"Source: "C:\s\qml\QtQuick\qmldir"; DestDir: "{app}\qml\QtQuick"; Flags: ignoreversion uninsrestartdelete"#,
        r#"Source: "C:\s\odd{name}.dll"; DestDir: "{app}"; Flags: ignoreversion uninsrestartdelete"#,
        r#"Source: "C:\m\agreement\fr.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion uninsrestartdelete"#,
    ];
    for line in want {
        assert!(has(&s, line), "missing {line}\n{s}");
    }
}

#[test]
fn a_quote_in_a_value_is_doubled() {
    assert_eq!(quoted(r#"a"b"#), r#""a""b""#);
    assert_eq!(inno(r"x\{y}"), r"x\{{y}");
}

/// The `[Code]` function `name` in `file` of the script's code folder, from its first line to its `end;`.
fn code_of(file: &str, name: &str) -> String {
    let path = crate::dist::codes::tests::script_dir()
        .join("code")
        .join(file);
    let text = std::fs::read_to_string(path).unwrap();
    let start = text.find(&format!("function {name}(")).unwrap();
    let body = &text[start..];
    body[..body.find("\nend;").unwrap()].to_owned()
}

#[test]
fn a_silent_run_skips_the_full_powers_page() {
    // Inno clicks Next by itself in a silent run and ends the run when Next is off, as it is there until an answer.
    let skip = code_of("events.iss", "ShouldSkipPage");
    assert!(
        skip.contains("WizardSilent and (PageID = FullPage.ID)"),
        "{skip}"
    );
}
