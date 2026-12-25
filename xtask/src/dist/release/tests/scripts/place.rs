//! A place to run the release's scripts in: made-up files of both systems, a made-up project in git and a stand-in for
//! GitHub's own tool, which answers from files and keeps what it was asked.

use std::path::PathBuf;
use std::process::Command;

use super::super::*;
use crate::dist::sha256;
use crate::test_support::TempDir;

/// Stands in for `gh`: it writes down each call, takes the notes, and answers each question from the file for it. The
/// draft it makes is number 9, unless `made` tells of others, and its address changes once it has its files.
const GH: &str = r#"#!/bin/bash
echo "$*" >>"$FAKE/asked"
case "$*" in
*'release create'*) cat >"$FAKE/notes"; cat "$FAKE/made" >"$FAKE/drafts"; echo https://example.org/first ;;
*DELETE*) ;;
*'attestation verify'*) [ ! -e "$FAKE/unsigned" ] ;;
*'--jq .draft') cat "$FAKE/still" ;;
*commits/refs/tags/*) cat "$FAKE/commit" ;;
*workflows/*) cat "$FAKE/ran" ;;
*'select(.draft | not)'*) cat "$FAKE/published" ;;
*'select(.draft) | .id'*) cat "$FAKE/drafts" ;;
*'releases/9 --jq .assets'*) cat "$FAKE/assets" ;;
*'releases/9 --jq .html_url') echo https://example.org/draft ;;
*) exit 9 ;;
esac
"#;
pub(super) const TAG: &str = "v1.2.3";
/// The files of both systems, by their place among those handed on.
const FILES: [(&str, &str); 6] = [
    ("linux/kept/install.sh", "script"),
    ("linux/packages/k.deb", "deb"),
    ("linux/sbom/k-linux.json", "{}"),
    ("windows/kept/winget/a.yaml", "listing"),
    ("windows/packages/k.exe", "exe"),
    ("windows/sbom/k-windows.json", "{ }"),
];

/// A folder with the files, a project whose `main` holds its one commit, and the stand-in's answers for a good release.
pub(super) struct Place(TempDir);

impl Place {
    pub(super) fn new(label: &str) -> Self {
        let place = Self(TempDir::new(label));
        for (file, text) in FILES {
            place.write(&format!("files/{file}"), text);
        }
        place.write("bin/gh", GH);
        place.write("project/a", "a");
        let who = ["-c", "user.name=a", "-c", "user.email=a@example.org"];
        for step in [
            &["init", "-q"][..],
            &["add", "a"],
            &[who[0], who[1], who[2], who[3], "commit", "-qm", "a"],
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
        ] {
            place.run("git", step, &[]).unwrap();
        }
        let commit = place.run("git", &["rev-parse", "HEAD"], &[]).unwrap();
        place.write("commit", &commit);
        place.write("ran", "completed success\n");
        place.write("still", "true\n");
        place.write("made", "9\n");
        for none in ["published", "drafts", "asked", "output", "summary"] {
            place.write(none, "");
        }
        place.run("chmod", &["+x", "../bin/gh"], &[]).unwrap();
        place
    }

    pub(super) fn at(&self, rel: &str) -> PathBuf {
        self.0.path().join(rel)
    }

    pub(super) fn write(&self, rel: &str, text: &str) {
        let path = self.at(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    pub(super) fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.at(rel)).unwrap()
    }

    /// What `program` prints in the project's folder, or all it says when it fails.
    pub(super) fn run(
        &self,
        program: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<String, String> {
        let path = format!(
            "{}:{}",
            self.at("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let out = Command::new(program)
            .args(args)
            .current_dir(self.at("project"))
            .env("PATH", path)
            .env("FAKE", self.0.path())
            .env("TAG", TAG)
            .env("GITHUB_REPOSITORY", "a/b")
            .env("GITHUB_OUTPUT", self.at("output"))
            .env("GITHUB_STEP_SUMMARY", self.at("summary"))
            .envs(env.iter().copied())
            .output()
            .unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
        if out.status.success() {
            Ok(text(&out.stdout))
        } else {
            Err(text(&out.stdout) + &text(&out.stderr))
        }
    }

    /// Runs the release's script `name`.
    pub(super) fn script(
        &self,
        name: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<String, String> {
        let script = root().join("packaging/release/ci").join(name);
        let script = std::fs::canonicalize(script).unwrap();
        let script = script.to_string_lossy();
        self.run("bash", &[&[&*script], args].concat(), env)
    }

    /// Joins the files, told as the build tool tells `FILES`, and the text `more` after them.
    pub(super) fn join(&self, more: &str) -> Result<String, String> {
        let told = FILES.map(|(file, text)| format!("{}  {file}\n", sha256(text.as_bytes())));
        let (linux, windows) = told.split_at(3);
        let sums = format!("{}\n{}{more}\n\n", windows.concat(), linux.concat());
        self.script("join.sh", &["../files", "../page"], &[("SUMS", &sums)])
    }

    /// Drafts the joined page.
    pub(super) fn draft(&self) -> Result<String, String> {
        let notes = "# Some Name 1.2.3\n\nFirst `line`.\n\n## More\n";
        self.script("draft.sh", &["../page"], &[("NOTES", notes)])
    }
}

/// A place whose page is joined, and whose stand-in tells that page's fingerprints as GitHub does.
pub(super) fn joined(label: &str) -> Place {
    let place = Place::new(label);
    place.join("").unwrap();
    let sums = place.read("page/SHA256SUMS");
    let all = format!("{sums}{}  SHA256SUMS", sha256(sums.as_bytes()));
    let told: Vec<String> = all.lines().map(|l| format!("sha256:{l}")).collect();
    place.write("assets", &told.join("\n"));
    place
}
