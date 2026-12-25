//! ADR-0120's rules for the workflow's jobs, each broken one told in words, so a test also shows that a weaker workflow
//! is seen.

use super::read::{doings, jobs, keys, lines, steps, under, values};
use super::*;

/// What one job is held to.
struct Job {
    name: &'static str,
    /// The jobs it waits for, as written.
    needs: &'static str,
    /// Its rights beyond the first ones; none for a job that has those alone.
    rights: &'static [&'static str],
    /// How many times it, or a step of it, runs for a tag alone.
    tag_only: usize,
    /// What its steps must do, in this order.
    does: &'static [&'static str],
}

const FILES: &str = "./.github/actions/release-files";
const JOBS: [Job; 7] = [
    Job {
        name: "check",
        needs: "",
        rights: &["contents: read", "actions: read"],
        tag_only: 2,
        does: &[
            "release tag",
            "release/ci/gate.sh",
            "actions/supply",
            "tidy",
        ],
    },
    Job {
        name: "windows",
        needs: "check",
        rights: &[],
        tag_only: 0,
        does: &[
            "windows/ci/build.ps1",
            "xtask dist winget",
            "xtask sbom",
            "xtask release files",
            "ci/output.sh sums",
            "windows/ci/install.ps1",
            "windows/ci/installed.ps1",
            "windows/ci/remove.ps1",
            "upload-artifact@",
        ],
    },
    Job {
        name: "linux",
        needs: "check",
        rights: &[],
        tag_only: 0,
        does: &[
            "linux/ci/build.sh",
            "xtask sbom",
            "xtask release files",
            "ci/output.sh sums",
            "xtask release notes",
            "ci/output.sh notes",
            "upload-artifact@",
        ],
    },
    Job {
        name: "deb",
        needs: "linux",
        rights: &[],
        tag_only: 0,
        does: &["linux/ci/deb.sh", "linux/ci/command.sh"],
    },
    Job {
        name: "collect",
        needs: "[windows, linux, deb]",
        rights: &[],
        tag_only: 0,
        does: &[FILES],
    },
    Job {
        name: "attest",
        needs: "[windows, linux, collect]",
        rights: &["contents: read", "id-token: write", "attestations: write"],
        tag_only: 1,
        does: &[
            FILES,
            "actions/attest@",
            "actions/attest@",
            "actions/attest@",
        ],
    },
    Job {
        name: "draft",
        needs: "[windows, linux, attest]",
        rights: &["contents: write", "attestations: read"],
        tag_only: 1,
        does: &[FILES, "release/ci/draft.sh"],
    },
];

/// What the job `attest` signs, as written: every file of the page and each one that stays with the run, which are
/// `install.sh` and winget's, then each system's packages with the list of their parts.
const SIGNED: [&str; 7] = [
    "subject-path: |",
    "${{ steps.files.outputs.page }}/*",
    "${{ steps.files.outputs.kept }}",
    "subject-path: ${{ steps.files.outputs.windows }}/*",
    "sbom-path: ${{ steps.files.outputs.windows-sbom }}",
    "subject-path: ${{ steps.files.outputs.linux }}/*",
    "sbom-path: ${{ steps.files.outputs.linux-sbom }}",
];

/// What the signing steps of `job` are given, in their order.
fn signed<'a>(job: &[&'a str]) -> Vec<&'a str> {
    let signs = |s: &Vec<&str>| values(s, "uses:").iter().any(|u| u.contains("attest@"));
    let given = steps(job).into_iter().filter(signs);
    given
        .flat_map(|s| under(&s, "with:"))
        .map(str::trim)
        .collect()
}

/// Every rule that the workflow `flow` breaks.
fn faults(flow: &str) -> Vec<String> {
    let all = lines(flow);
    let mut faults = Vec::new();
    let starts = keys(&all, "\"on\":");
    if starts != ["push:", "pull_request:"] || keys(&all, "push:").len() != 1 {
        faults.push(format!("it starts by {starts:?}"));
    }
    if under(&all, "permissions:") != ["  contents: read"] {
        faults.push("the first rights are not to read alone".into());
    }
    // A block alone is read below, so a right in any other form is refused.
    let odd = all.iter().map(|l| l.trim());
    let odd = odd.filter(|l| l.contains("permissions") && *l != "permissions:");
    faults.extend(odd.map(|l| format!("rights in another form: {l}")));
    if all.iter().any(|l| l.contains("continue-on-error")) {
        faults.push("a step may fail unseen".into());
    }
    let jobs = jobs(flow);
    if jobs.len() != JOBS.len() {
        faults.push(format!("its jobs are {:?}", jobs.keys()));
    }
    for want in &JOBS {
        let job = jobs.get(want.name).map_or_default(Vec::as_slice);
        faults.extend(want.faults(job).map(|f| format!("{}: {f}", want.name)));
    }
    let signed = jobs.get("attest").map_or_default(|job| signed(job));
    if signed != SIGNED {
        faults.push(format!("it signs {signed:?}"));
    }
    faults
}

impl Job {
    /// Every rule that `job` breaks.
    fn faults(&self, job: &[&str]) -> impl Iterator<Item = String> {
        let mut faults = Vec::new();
        let needs = values(job, "needs:").join(" ");
        if needs != self.needs {
            faults.push(format!("it waits for {needs:?}"));
        }
        let rights = under(job, "permissions:");
        if !rights
            .iter()
            .map(|l| l.trim())
            .eq(self.rights.iter().copied())
        {
            faults.push(format!("its rights are {rights:?}"));
        }
        let ifs = values(job, "if:");
        if ifs != vec![TAG_ONLY; self.tag_only] {
            faults.push(format!("it runs only if {ifs:?}"));
        }
        let machines = values(job, "runs-on:");
        if !matches!(machines[..], [one] if is_numbered(one)) {
            faults.push(format!("it runs on {machines:?}"));
        }
        let mut done = doings(job).into_iter();
        let lost = self
            .does
            .iter()
            .find(|want| !done.any(|d| d.contains(**want)));
        faults.extend(lost.map(|want| format!("it no longer does {want} in its place")));
        faults.into_iter()
    }
}

/// True for a machine named by its system's version, as `-latest` may move between a trial and the tag.
fn is_numbered(machine: &str) -> bool {
    let number = machine.split_once('-').map_or("", |(_, number)| number);
    !number.is_empty() && number.chars().all(|c| c.is_ascii_digit() || c == '.')
}

#[test]
fn the_workflow_keeps_every_rule() {
    assert_eq!(faults(FLOW), Vec::<String>::new());
}

/// Ways to weaken the workflow: what each one is, what it takes out and what it puts there instead.
#[rustfmt::skip]
const WEAKER: [(&str, &str, &str); 23] = [
    ("no gate", "bash packaging/release/ci/gate.sh", "echo"),
    ("no check of the tag", "cargo xtask release tag", "echo"),
    ("a gate that may fail", "        run: bash packaging/release/ci/gate.sh\n", "        continue-on-error: true\n        run: bash packaging/release/ci/gate.sh\n"),
    ("a gate that never runs", TAG_ONLY, "false"),
    ("no signing", "actions/attest@", "actions/checkout@"),
    ("no signing of `install.sh` and winget's files", "            ${{ steps.files.outputs.kept }}\n", ""),
    ("no signing of the page", "            ${{ steps.files.outputs.page }}/*\n", ""),
    ("the parts of another system", "outputs.linux-sbom", "outputs.windows-sbom"),
    ("no removal of the installer", "./packaging/windows/ci/remove.ps1", "echo"),
    ("no start of the `.deb`", "bash packaging/linux/ci/deb.sh", "echo"),
    ("every right", "    name: Windows' files\n", "    name: Windows' files\n    permissions: write-all\n"),
    ("a right in one line", "    name: Windows' files\n", "    name: Windows' files\n    permissions: { contents: write }\n"),
    ("a right in quotes", "    name: Windows' files\n", "    name: Windows' files\n    \"permissions\": write-all\n"),
    ("a right as a block", "    name: Windows' files\n", "    name: Windows' files\n    permissions:\n      contents: write\n"),
    ("a right for all jobs", "\n  contents: read\n", "\n  contents: write\n"),
    ("a build that waits for nothing", "    needs: check\n", ""),
    ("a draft before the signing", ", attest]", "]"),
    ("a stranger's code with rights", "  pull_request:\n", "  pull_request_target:\n"),
    ("a start by hand", "  pull_request:\n", "  workflow_dispatch:\n  pull_request:\n"),
    ("a push to a branch", "    tags: [\"v*\"]\n", "    branches: [main]\n    tags: [\"v*\"]\n"),
    ("a Windows that moves", "windows-2022", "windows-latest"),
    ("a Linux that moves", "ubuntu-26.04", "ubuntu-latest"),
    ("a machine from outside", "ubuntu-26.04", "${{ vars.MACHINE }}"),
];

#[test]
fn each_weaker_workflow_is_seen() {
    for (what, from, to) in WEAKER {
        let weaker = FLOW.replace(from, to);
        assert!(weaker != FLOW, "{what}: the workflow has no {from:?}");
        assert!(!faults(&weaker).is_empty(), "{what} is not seen");
    }
}
