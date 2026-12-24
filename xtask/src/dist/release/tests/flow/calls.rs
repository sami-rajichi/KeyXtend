//! What the workflow calls and hands on: each script and command as it is, and the files, folders and names of the tables.

use super::read::{commands, jobs, lines, values};
use super::*;
use crate::dist::release::files::Group;

/// How many words `script` needs after its name, and the names of the ones a PowerShell one needs.
fn needs(script: &str) -> (usize, Vec<String>) {
    let words = (1..9)
        .filter(|n| script.contains(&format!("${{{n}:?")))
        .count();
    let marked = script.split("[Parameter(Mandatory)] [string] $").skip(1);
    let named = marked.map(|rest| {
        rest.split([',', ')', '\n'])
            .next()
            .unwrap_or_default()
            .trim()
            .to_owned()
    });
    (words, named.collect())
}

#[test]
fn each_script_is_there_and_gets_what_it_needs() {
    let mut called = 0;
    for (name, text) in texts() {
        for command in commands(&lines(&text)) {
            let words: Vec<&str> = command.split_whitespace().collect();
            let Some(at) = words
                .iter()
                .position(|w| w.trim_start_matches("./").starts_with("packaging/"))
            else {
                continue;
            };
            called += 1;
            let (count, named) = needs(&file(words[at].trim_start_matches("./")));
            let given = &words[at + 1..];
            assert!(
                given.len() >= count,
                "{name}: {command} needs {count} words"
            );
            for one in named {
                assert!(
                    given.contains(&format!("-{one}").as_str()),
                    "{name}: {command} needs -{one}"
                );
            }
        }
    }
    assert!(called > 0);
}

#[test]
fn each_of_the_build_tools_commands_is_one_it_knows() {
    let mut known = Vec::new();
    for (name, text) in texts() {
        for command in commands(&lines(&text)) {
            let Some(rest) = command.strip_prefix("cargo xtask ") else {
                continue;
            };
            let rest = rest
                .split(" > ")
                .next()
                .unwrap_or_default()
                .replace('"', "");
            let args: Vec<String> = rest.split_whitespace().map(str::to_owned).collect();
            assert!(crate::cli::parse(&args).is_ok(), "{name}: {command}");
            known.push(args.join(" "));
        }
    }
    for want in [
        "release tag $TAG",
        "tidy",
        "dist winget",
        "sbom",
        "release files",
        "release notes",
    ] {
        assert!(known.iter().any(|k| k == want), "{want}");
    }
}

#[test]
fn each_system_has_its_job_and_hands_on_the_tables_folder() {
    let (config, jobs) = (shipped(), jobs(FLOW));
    let folder = config.release.out_dir;
    let join = lines(&actions()["release-files"]).join("\n");
    for host in Host::ALL {
        let name = host.name();
        let job = &jobs[name];
        assert_eq!(
            values(job, "name:").last(),
            Some(&format!("release-{name}").as_str())
        );
        assert_eq!(values(job, "path:"), [format!("{folder}/")]);
        let sums = format!("output.sh sums {folder}.sha256");
        assert!(commands(job).iter().any(|c| c.ends_with(&sums)), "{name}");
        assert!(
            join.contains(&format!("steps.join.outputs.{name} }}")),
            "{name}"
        );
        assert!(
            join.contains(&format!("steps.join.outputs.{name}-sbom }}")),
            "{name}"
        );
        for last in ["collect", "attest", "draft"] {
            let sums = format!("needs.{name}.outputs.sums");
            assert!(
                jobs[last].iter().any(|l| l.contains(&sums)),
                "{last} checks {name}'s files"
            );
        }
    }
}

/// The names, the version and the addresses of ours come from the tables, through the build tool.
#[test]
fn nothing_of_ours_is_written_a_second_time() {
    let facts = sample();
    let ours = [
        facts.product.to_lowercase(),
        facts.maker.to_lowercase(),
        "sami-rajichi".into(),
        "http".into(),
    ];
    let mut texts = vec![("release.yml".to_owned(), FLOW.to_owned())];
    texts.push(("release-files".into(), actions()["release-files"].clone()));
    for script in ["draft", "gate", "join", "lib", "output"] {
        texts.push((
            script.into(),
            file(&format!("packaging/release/ci/{script}.sh")),
        ));
    }
    for (name, text) in texts {
        for line in lines(&text) {
            let line = line.to_lowercase();
            let told = ours.iter().find(|o| line.contains(o.as_str()));
            assert_eq!(told, None, "{name}: {line}");
        }
    }
    let trial = lines(FLOW)
        .into_iter()
        .find(|l| l.trim().starts_with("TRIAL:"))
        .unwrap();
    let word = trial
        .split('\'')
        .find(|w| version::release(w).is_ok())
        .unwrap();
    assert!(
        !version::release(word).unwrap().plain(),
        "a trial is no version people get"
    );
}

#[test]
fn the_notes_and_the_scripts_name_the_same_list_and_the_gate_asks_a_workflow_that_runs_on_main() {
    let list = "SHA256SUMS";
    for rel in [
        "packaging/release/ci/join.sh",
        "packaging/release/ci/draft.sh",
    ] {
        assert!(file(rel).contains(&format!("\nLIST={list}\n")), "{rel}");
    }
    assert!(file("packaging/release/notes.md").contains(&format!("`{list}`")));
    assert!(
        file("packaging/release/ci/gate.sh")
            .contains("workflows/ci.yml/runs?branch=main&event=push")
    );
    assert!(CI.contains("  push:\n    branches: [main]\n"));
}

/// The names of the folders that `text` takes a file from, right after one of the `places`.
fn taken(text: &str, places: &[&str]) -> BTreeSet<String> {
    let after = |place: &&str| {
        let rest = text.split(*place).skip(1);
        let name = |r: &str| {
            r.chars()
                .take_while(char::is_ascii_lowercase)
                .collect::<String>()
        };
        rest.map(name).collect::<Vec<_>>()
    };
    places.iter().flat_map(after).collect()
}

#[test]
fn the_folders_of_the_files_have_the_names_the_build_tool_gives_them() {
    let of = |groups: &[Group]| groups.iter().map(|g| g.folder().to_owned()).collect();
    let join = file("packaging/release/ci/join.sh");
    let all: BTreeSet<String> = of(&[Group::Packages, Group::Sbom, Group::Kept]);
    assert_eq!(
        taken(&join, &["\"$system\"/", "=$system/", "$files/*/"]),
        all
    );
    let deb: BTreeSet<String> = of(&[Group::Packages, Group::Kept]);
    assert_eq!(taken(FLOW, &["release/files/linux/"]), deb);
    let skill = file(".claude/skills/kx-release/SKILL.md");
    assert!(skill.contains(&format!("`{}/winget`", Group::Kept.folder())));
}
