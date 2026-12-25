//! The release's scripts themselves, on Linux, as GitHub's machine runs them, in a made-up place.

mod place;

use self::place::{Place, TAG, joined};
use crate::dist::sha256;

#[test]
fn the_page_holds_the_packages_and_the_lists_with_one_sha256sums() {
    let place = Place::new("join");
    place.join("").unwrap();
    let mut page: Vec<_> = std::fs::read_dir(place.at("page"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    page.sort();
    assert_eq!(
        page,
        [
            "SHA256SUMS",
            "k-linux.json",
            "k-windows.json",
            "k.deb",
            "k.exe"
        ]
    );
    let sums = place.read("page/SHA256SUMS");
    assert_eq!(sums.lines().count(), 4);
    assert!(
        sums.contains(&format!("{}  k.exe\n", sha256(b"exe"))),
        "{sums}"
    );
    let output = place.read("output");
    for said in [
        "page=../page\n",
        "kept=../files/*/kept/**\n",
        "windows=../files/windows/packages\n",
        "windows-sbom=../files/windows/sbom/k-windows.json\n",
        "linux-sbom=../files/linux/sbom/k-linux.json\n",
    ] {
        assert!(output.contains(said), "{said} in {output}");
    }
}

#[test]
fn a_file_changed_missing_or_added_on_the_way_stops_it() {
    let refused = |label: &str, change: fn(&Place), why: &str| {
        let place = Place::new(label);
        change(&place);
        let said = place.join("").unwrap_err();
        assert!(said.contains(why), "{label}: {said}");
        assert!(!place.at("page/SHA256SUMS").exists(), "{label}");
    };
    let swapped = |p: &Place| p.write("files/windows/packages/k.exe", "other");
    refused("join-swap", swapped, "changed on the way");
    let gone = |p: &Place| std::fs::remove_file(p.at("files/linux/packages/k.deb")).unwrap();
    refused("join-gone", gone, "linux/packages/k.deb");
    let added = |p: &Place| p.write("files/linux/packages/x.deb", "x");
    refused("join-more", added, "linux/packages/x.deb");
    let link = |p: &Place| {
        let (exe, kept) = (p.at("files/windows/packages/k.exe"), p.at("files/extra"));
        std::os::unix::fs::symlink(exe, kept).unwrap();
    };
    refused("join-link", link, "extra");
}

#[test]
fn two_files_of_one_name_never_share_a_place_on_the_page() {
    let place = Place::new("join-twice");
    place.write("files/windows/packages/k.deb", "x");
    let told = format!("{}  windows/packages/k.deb", sha256(b"x"));
    let said = place.join(&told).unwrap_err();
    assert!(said.contains("two files are named k.deb"), "{said}");
}

#[test]
fn a_file_becomes_a_steps_output_whole() {
    let place = Place::new("output");
    place.write("text", "one\nEOF\n\ntwo\n");
    place
        .script("output.sh", &["notes", "../text"], &[])
        .unwrap();
    let output = place.read("output");
    let (first, rest) = output.split_once('\n').unwrap();
    let end = first.strip_prefix("notes<<").unwrap();
    assert_eq!(end.len(), 32);
    assert_eq!(rest, format!("one\nEOF\n\ntwo\n{end}\n"));
}

#[test]
fn a_release_starts_from_a_checked_commit_of_main_alone() {
    let place = Place::new("gate");
    let said = place.script("gate.sh", &[], &[]).unwrap();
    assert!(said.contains(TAG), "{said}");
    let asked = place.read("asked");
    let commit = place.read("commit");
    assert!(
        asked.contains(&format!("event=push&head_sha={}", commit.trim())),
        "{asked}"
    );
    for ran in [
        "",
        "null null\n",
        "completed failure\n",
        "in_progress null\n",
        "completed skipped\n",
    ] {
        place.write("ran", ran);
        let said = place.script("gate.sh", &[], &[]).unwrap_err();
        assert!(said.contains("CI's run on main"), "{ran:?}: {said}");
    }
    place.write("ran", "completed success\n");
    place.write("published", "https://example.org/v1.2.3\n");
    let said = place.script("gate.sh", &[], &[]).unwrap_err();
    assert!(said.contains("is published already"), "{said}");
}

#[test]
fn a_commit_beside_main_starts_nothing() {
    let place = Place::new("gate-aside");
    let who = ["-c", "user.name=a", "-c", "user.email=a@example.org"];
    let more = [&who[..], &["commit", "-q", "--allow-empty", "-m", "b"]].concat();
    place.run("git", &more, &[]).unwrap();
    let said = place.script("gate.sh", &[], &[]).unwrap_err();
    assert!(said.contains("not on main"), "{said}");
    assert_eq!(place.read("asked"), "", "nothing is asked of GitHub");
}

#[test]
fn the_draft_has_the_page_the_title_and_the_notes_and_takes_an_older_drafts_place() {
    let place = joined("draft");
    place.write("drafts", "7\n8\n");
    place.draft().unwrap();
    let asked = place.read("asked");
    for id in [7, 8] {
        assert!(
            asked.contains(&format!("api -X DELETE repos/a/b/releases/{id}\n")),
            "{asked}"
        );
    }
    let made = asked
        .lines()
        .find(|l| l.starts_with("release create"))
        .unwrap();
    for said in [
        TAG,
        "--draft",
        "--verify-tag",
        "--title Some Name 1.2.3",
        "../page/SHA256SUMS",
        "../page/k.exe",
    ] {
        assert!(made.contains(said), "{said} in {made}");
    }
    let commit = place.read("commit");
    let proof = "--repo a/b --signer-workflow a/b/.github/workflows/release.yml --source-ref refs/tags/v1.2.3";
    for file in ["k.deb", "k.exe", "k-linux.json", "SHA256SUMS"] {
        let proof = format!("attestation verify ../page/{file} {proof} --source-digest {commit}");
        assert!(asked.contains(&proof), "{proof} in {asked}");
    }
    let after = asked.split("release create").nth(1).unwrap();
    assert!(!after.contains("DELETE"), "a good draft stays: {after}");
    assert_eq!(place.read("notes").trim_end(), "First `line`.\n\n## More");
    assert!(place.read("summary").contains("https://example.org/draft"));
}

#[test]
fn a_moved_tag_or_a_published_release_is_left_alone() {
    let place = joined("draft-moved");
    place.write("commit", "0123\n");
    assert!(place.draft().unwrap_err().contains("moved"));
    let place = joined("draft-out");
    place.write("drafts", "7\n");
    place.write("published", "https://example.org/v1.2.3\n");
    assert!(place.draft().unwrap_err().contains("is published already"));
    let asked = place.read("asked");
    assert!(
        !asked.contains("DELETE") && !asked.contains("release create"),
        "{asked}"
    );
}

#[test]
fn a_draft_that_took_other_files_is_told_and_goes_alone() {
    let place = joined("draft-other");
    let told = place.read("assets").replace("k.exe", "K.exe");
    place.write("assets", &told);
    let said = place.draft().unwrap_err();
    assert!(
        said.contains("held other files") && said.contains("K.exe"),
        "{said}"
    );
    let asked = place.read("asked");
    let gone: Vec<&str> = asked.lines().filter(|l| l.contains("DELETE")).collect();
    assert_eq!(gone, ["api -X DELETE repos/a/b/releases/9"], "{asked}");
}

/// With none or two, nobody can tell which one was made here, so a person looks.
#[test]
fn without_exactly_one_draft_nothing_is_deleted() {
    for (label, made) in [("draft-none", ""), ("draft-two", "9\n10\n")] {
        let place = joined(label);
        place.write("made", made);
        let said = place.draft().unwrap_err();
        assert!(said.contains("has not one draft"), "{label}: {said}");
        assert!(!place.read("asked").contains("DELETE"), "{label}");
    }
}

#[test]
fn a_wrong_draft_a_person_published_meanwhile_is_told_and_left_alone() {
    let place = joined("draft-other-out");
    place.write("assets", "");
    place.write("still", "false\n");
    let said = place.draft().unwrap_err();
    assert!(
        said.contains("is no draft any more") && said.contains("k.exe"),
        "{said}"
    );
    assert!(!place.read("asked").contains("DELETE"));
}

#[test]
fn a_file_without_our_proof_makes_no_draft() {
    let place = joined("draft-unsigned");
    place.write("drafts", "7\n");
    place.write("unsigned", "");
    assert!(place.draft().unwrap_err().contains("no proof of origin"));
    let asked = place.read("asked");
    assert!(
        !asked.contains("DELETE") && !asked.contains("release create"),
        "{asked}"
    );
}

#[test]
fn a_draft_published_since_it_was_listed_is_left_alone() {
    let place = joined("draft-raced");
    place.write("drafts", "7\n");
    place.write("still", "false\n");
    assert!(place.draft().unwrap_err().contains("is no draft any more"));
    let asked = place.read("asked");
    assert!(
        !asked.contains("DELETE") && !asked.contains("release create"),
        "{asked}"
    );
}
