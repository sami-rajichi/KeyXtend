//! What the workflow takes from outside: each action by one commit, each image by its digest, each Python package by its
//! hash, and nothing from a cache.

use super::read::{commands, doings, jobs, lines, steps, values};
use super::*;

#[test]
fn every_action_is_ours_or_pinned_to_one_commit() {
    for (name, text) in texts() {
        for used in values(&lines(&text), "uses:") {
            if used.starts_with("./") {
                continue;
            }
            let (_, pin) = used
                .split_once('@')
                .unwrap_or_else(|| panic!("{name}: {used}"));
            let (commit, version) = pin
                .split_once(" # v")
                .unwrap_or_else(|| panic!("{name}: {used}"));
            let hex = commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit());
            assert!(hex && !version.is_empty(), "{name}: {used}");
        }
    }
}

#[test]
fn nothing_comes_from_a_cache() {
    for (name, job) in jobs(FLOW) {
        for step in steps(&job) {
            let used = values(&step, "uses:").first().copied().unwrap_or_default();
            assert!(!used.contains("cache@"), "{name}: {used}");
            let action = used.rsplit('/').next().unwrap_or_default();
            let wants = match action {
                "qt" | "base" => Some(("fresh:", "\"true\"")),
                "inno" | "vulkan" => Some(("cache:", "\"false\"")),
                _ => None,
            };
            if let Some((key, value)) = wants {
                assert_eq!(values(&step, key), [value], "{name}: {action}");
            }
        }
    }
    for (name, text) in actions() {
        for step in steps(&lines(&text)) {
            let used = values(&step, "uses:").first().copied().unwrap_or_default();
            let when = values(&step, "if:").first().copied().unwrap_or_default();
            let wants = match used {
                u if u.starts_with("actions/cache/") => "inputs.cache == 'true'",
                u if u.contains("install-qt-action") => "inputs.fresh != 'true'",
                _ => "",
            };
            assert!(when.starts_with(wants), "{name}: {used} runs if {when:?}");
        }
    }
    let base = actions().remove("base").unwrap();
    assert_eq!(values(&lines(&base), "fresh:"), ["", "${{ inputs.fresh }}"]);
}

#[test]
fn qts_python_packages_are_pinned_by_their_hashes() {
    let qt = actions().remove("qt").unwrap();
    let installs: Vec<String> = commands(&lines(&qt))
        .into_iter()
        .filter(|c| c.contains("pip install"))
        .collect();
    let [packages, aqt] = &installs[..] else {
        panic!("{installs:?}")
    };
    assert!(
        packages.contains("--require-hashes --only-binary :all:"),
        "{packages}"
    );
    assert!(
        aqt.contains("--no-index --no-deps --no-build-isolation"),
        "{aqt}"
    );
    let list = file(&format!("{ACTIONS}/qt/requirements.txt"));
    let list = list.lines().filter(|l| !l.starts_with('#'));
    let list: Vec<&str> = list.map(|l| l.trim().trim_end_matches(" \\")).collect();
    let mut hashes = 0;
    for (at, line) in list.iter().enumerate() {
        if let Some(hash) = line.strip_prefix("--hash=sha256:") {
            assert!(
                hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()),
                "{line}"
            );
            hashes += 1;
        } else {
            assert!(line.contains("=="), "{line}");
            assert!(
                list.get(at + 1).is_some_and(|l| l.starts_with("--hash")),
                "{line}"
            );
        }
    }
    assert!(hashes > 20, "{hashes}");
}

#[test]
fn the_containers_are_the_ones_ci_proves_every_day() {
    let ours: Vec<&str> = FLOW.lines().filter(|l| l.contains("@sha256:")).collect();
    assert_eq!(ours.len(), 2);
    for line in ours {
        let image = line.trim().rsplit(' ').next().unwrap();
        assert!(CI.contains(image), "{image}");
    }
}

/// The one machine that the job `name` of `flow` runs on.
fn machine<'a>(flow: &'a str, name: &str) -> &'a str {
    let machines = values(&jobs(flow)[name], "runs-on:");
    assert_eq!(machines.len(), 1, "{name}");
    machines[0]
}

#[test]
fn the_machines_are_the_ones_ci_and_the_installers_round_prove() {
    let windows = machine(FLOW, "windows");
    assert_eq!(machine(CI, "windows-stage"), windows);
    assert_eq!(machine(ROUND, "round"), windows);
    let linux = machine(FLOW, "linux");
    assert_eq!(machine(CI, "linux-stage"), linux);
    assert_eq!(machine(CI, "linux-start"), linux);
    // Each job that makes a stage is one of those above.
    for (flow, made) in [
        (CI, ["linux-stage", "windows-stage"].as_slice()),
        (ROUND, &["round"]),
    ] {
        let stages = |job: &[&str]| {
            commands(job).iter().any(|c| {
                ["xtask stage", "ci/build.sh", "ci/build.ps1"]
                    .iter()
                    .any(|s| c.contains(s))
            })
        };
        let found = jobs(flow).into_iter().filter(|(_, job)| stages(job));
        assert_eq!(found.map(|(name, _)| name).collect::<Vec<_>>(), made);
    }
}

/// The folder of the tools on GitHub's machine, which GitHub builds its Pythons for.
const TOOLS: &str = "/opt/hostedtoolcache";
/// The other folder there that a container shares, then where all of them are in a container. Before each step in one,
/// GitHub's runner turns a value in a shared folder into the same place in the container, so into the machine's tools.
const SHARED: [&str; 5] = ["/home/runner", "/__t", "/__w", "/__e", "/github"];

/// True for a folder that GitHub's runner leaves to the container.
fn is_the_containers_own(folder: &str) -> bool {
    let inside = |shared: &str| {
        let rest = folder.strip_prefix(shared);
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };
    folder.starts_with('/') && !inside(TOOLS) && !SHARED.iter().any(|shared| inside(shared))
}

#[test]
fn a_container_gets_a_python_made_for_its_own_linux() {
    for shared in [
        TOOLS,
        "/opt/hostedtoolcache/own",
        "/home/runner/work",
        "/__t",
    ] {
        assert!(!is_the_containers_own(shared), "{shared}");
    }
    let base = actions().remove("base").unwrap();
    let done = doings(&lines(&base));
    let before = done.iter().take_while(|d| *d != "./.github/actions/qt");
    let before: Vec<&str> = before.map(String::as_str).collect();
    let folders: Vec<&str> = before
        .iter()
        .filter_map(|d| d.strip_prefix("own="))
        .collect();
    assert!(
        matches!(folders[..], [one] if is_the_containers_own(one)),
        "{folders:?}"
    );
    // Python goes there, and finds its library and headers by a link in the place it was built for.
    let link = format!("ln -sT \"$own\" {TOOLS}");
    for want in [
        link.as_str(),
        "echo \"AGENT_TOOLSDIRECTORY=$own\" >> \"$GITHUB_ENV\"",
    ] {
        assert!(before.contains(&want), "{want}: {before:?}");
    }
}

#[test]
fn a_container_takes_qt_by_the_base_alone() {
    for flow in [FLOW, CI] {
        for (name, job) in jobs(flow) {
            let inside = job.iter().any(|l| l.trim().starts_with("container:"));
            let straight = values(&job, "uses:").contains(&"./.github/actions/qt");
            assert!(!(inside && straight), "{name} takes Qt without the base");
        }
    }
}
