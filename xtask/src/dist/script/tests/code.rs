//! Tests that read the script's own code, as no test can run an installer: who starts what, with whose rights, and what
//! happens before anything is written.

use crate::dist::codes::tests::script_dir;

/// The call that starts something as Inno's original user, who is the administrator when the installer was opened as one.
const ORIGINAL: &str = "ShellExecAsOriginalUser(";

/// The text of `file` in the script's folder.
fn text_of(file: &str) -> String {
    std::fs::read_to_string(script_dir().join(file)).unwrap()
}

/// `head`, a function or a procedure by its name, in `file` of the code folder, from its first line to its `end;`.
fn code_of(file: &str, head: &str) -> String {
    let text = text_of(&format!("code/{file}"));
    let start = text.find(&format!("\n{head}")).expect(head);
    let body = &text[start..];
    body[..body.find("\nend;").unwrap()].to_owned()
}

/// True when `text` holds every one of `parts`, one after another.
fn in_order(text: &str, parts: &[&str]) -> bool {
    let mut rest = text;
    parts.iter().all(|part| {
        let at = rest.find(part);
        rest = &rest[at.map_or(rest.len(), |i| i + part.len())..];
        at.is_some()
    })
}

#[test]
fn a_silent_run_skips_the_full_powers_page() {
    // Inno clicks Next by itself in a silent run and ends the run when Next is off, as it is there until an answer.
    let skip = code_of("events.iss", "function ShouldSkipPage(");
    assert!(
        skip.contains("WizardSilent and (PageID = FullPage.ID)"),
        "{skip}"
    );
}

#[test]
fn opened_as_administrator_only_explorer_opens_the_program_or_a_page() {
    let open = code_of("start.iss", "function OpenAsPerson(");
    let order = [
        "if OpenedAsPerson then",
        ORIGINAL,
        "else",
        "ThroughExplorer(Target)",
    ];
    assert!(in_order(&open, &order), "{open}");
    let last = code_of("start.iss", "procedure StartFromLastPage;");
    let order = [
        "RunList.Checked[0] := False",
        "not OpenAsPerson(AppFile(ProgramFile))",
        "CustomMessage('StartFailed')",
    ];
    assert!(in_order(&last, &order), "{last}");
    let next = code_of("events.iss", "function NextButtonClick(");
    assert!(
        in_order(&next, &["CurPageID = wpFinished", "StartFromLastPage"]),
        "{next}"
    );
}

#[test]
fn no_other_start_carries_the_installers_rights() {
    let quit = code_of("running.iss", "function QuitCopy(");
    assert!(quit.contains(&format!("{ORIGINAL}'', AppFile(ProgramFile), QuitFlag")));
    let mut calls = 0;
    for entry in std::fs::read_dir(script_dir().join("code")).unwrap() {
        calls += std::fs::read_to_string(entry.unwrap().path())
            .unwrap()
            .matches(ORIGINAL)
            .count();
    }
    assert_eq!(calls, 2, "the program or a page, and `--quit`, which ends");
    let main = text_of("keyxtend.iss");
    let run = main.split("[Run]").nth(1).unwrap();
    let starts: Vec<&str> = (run.lines().skip(1))
        .take_while(|l| !l.starts_with('['))
        .filter(|l| l.starts_with("Filename:"))
        .collect();
    assert_eq!(starts.len(), 1, "{starts:?}");
    assert!(starts[0].contains("runasoriginaluser skipifsilent"));
}

#[test]
fn another_folder_is_refused_before_the_pages_with_its_own_exit_code() {
    let first = code_of("events.iss", "procedure InitializeWizard;");
    assert!(
        in_order(&first, &["begin", "RefuseOtherFolder;", "GrowButtons;"]),
        "{first}"
    );
    let refuse = code_of("place.iss", "procedure RefuseOtherFolder;");
    let order = [
        "SameText(RemoveBackslashUnlessRoot(WizardDirValue), HomeFolder)",
        "CustomMessage('OtherFolder')",
        "ExitProcess({#OtherFolderExit})",
    ];
    assert!(in_order(&refuse, &order), "{refuse}");
    let home = code_of("place.iss", "function HomeFolder:");
    let order = ["UninstallKey, InstallFolder", "ExpandConstant('{#Home}')"];
    assert!(in_order(&home, &order), "an update keeps its place: {home}");
    assert!(text_of("keyxtend.iss").contains("\nDefaultDirName={#Home}\n"));
}

#[test]
fn only_a_first_installs_failed_step_names_no_certificate() {
    // The last answer alone is not enough: a try that failed once has stored "no", with the certificate still there.
    let first = code_of("events.iss", "function InitializeSetup:");
    let read = "WasHere := RegValueExists(HKLM64, UninstallKey, InstallFolder);";
    assert!(first.contains(read), "{first}");
    let simple = code_of("helper.iss", "procedure GoSimpleWay;");
    let order = [
        "if WasHere then",
        "CustomMessage('RemoveFailed')",
        "else",
        "CustomMessage('SimpleFailed')",
    ];
    assert!(in_order(&simple, &order), "{simple}");
    let words = [("en", "ertificate"), ("fr", "ertificat"), ("ar", "شهاد")];
    for (lang, word) in words {
        let texts = text_of(&format!("lang/{lang}.isl"));
        let line = |name: &str| {
            let mut lines = texts.lines();
            lines.find(|l| l.starts_with(name)).unwrap().to_owned()
        };
        assert!(line("RemoveFailed=").contains(word), "{lang}");
        assert!(!line("SimpleFailed=").contains(word), "{lang}");
        assert!(!line("FailStart=").contains(word), "{lang}: a blocked step");
    }
}
