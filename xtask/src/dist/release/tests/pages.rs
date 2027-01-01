//! The pages people read at a release: the README, the notes beside the files, and the pages the README leads to. Their
//! links and what they say of winget are held here; whether their words are right is for a person to read.

use std::path::PathBuf;

use super::*;

/// The page people meet first.
const README: &str = "README.md";
/// The pages whose links are held.
const PAGES: [&str; 7] = [
    README,
    "CHANGELOG.md",
    "CONTRIBUTING.md",
    "PRIVACY.md",
    "SECURITY.md",
    "docs/details.md",
    "docs/systems.md",
];
/// What stands before and after a link's address, what starts an address on the web, and what ends one in a text.
const LINK: (&str, char) = ("](", ')');
const WEB: &str = "https://";
const ENDS: [char; 4] = [')', '>', '"', '`'];
/// What stands in the README for the version in a file's name.
const ANY: &str = "…";
/// What starts a heading, and a place in a page.
const HASH: char = '#';
/// How a page says that winget does not list us yet, and the commands that work only once it does.
const SOON: &str = "Coming soon: winget.";
const COMMANDS: [&str; 2] = ["winget install", "winget upgrade"];

/// The text of `page`, from the workspace's root.
fn read(page: &str) -> String {
    fill::template(&root(), page).unwrap()
}

/// The notes of a release, as people read them.
fn notes() -> String {
    let config = shipped();
    notes::text(&read(&config.release.notes), &config, &facts("1.2.3")).unwrap()
}

/// The address of each link and picture in `text`.
fn links(text: &str) -> impl Iterator<Item = &str> {
    let after = text.split(LINK.0).skip(1);
    after.map(|rest| rest.split(LINK.1).next().unwrap_or(rest))
}

/// Each address on the web in `text`, in a link or not.
fn addresses(text: &str) -> impl Iterator<Item = &str> {
    let starts = text.match_indices(WEB).map(|(at, _)| &text[at..]);
    starts.map(|rest| {
        let end = rest.find(|c: char| c.is_whitespace() || ENDS.contains(&c));
        &rest[..end.unwrap_or(rest.len())]
    })
}

/// The place GitHub gives a heading: its words in small letters, joined by hyphens, without other signs.
fn place(heading: &str) -> String {
    let words = heading.trim_start_matches(HASH).trim().to_lowercase();
    let kept = words.chars().filter_map(|c| match c {
        ' ' => Some('-'),
        '-' | '_' => Some(c),
        _ => c.is_alphanumeric().then_some(c),
    });
    kept.collect()
}

/// True when `text` has a heading at `wanted`.
fn has(text: &str, wanted: &str) -> bool {
    let mut headings = text.lines().filter(|l| l.starts_with(HASH));
    headings.any(|l| place(l) == wanted)
}

#[test]
fn a_heading_has_the_place_that_github_gives_it() {
    let heading = "## Above the Start menu: Windows' full powers";
    assert_eq!(place(heading), "above-the-start-menu-windows-full-powers");
}

#[test]
fn each_link_leads_to_a_file_and_a_heading_that_are_there() {
    let mut lost = Vec::new();
    for page in PAGES {
        let text = read(page);
        let folder = Path::new(page).parent().unwrap();
        for link in links(&text).filter(|l| !l.starts_with(WEB)) {
            let (file, heading) = link.split_once(HASH).unwrap_or((link, ""));
            let file = match file {
                "" => PathBuf::from(page),
                file => folder.join(file),
            };
            let there = root().join(&file).exists();
            if !there || !heading.is_empty() && !has(&read(file.to_str().unwrap()), heading) {
                lost.push(format!("{page}: {link}"));
            }
        }
    }
    assert_eq!(lost, Vec::<String>::new());
}

/// The app comes from two addresses only, so the pages people meet first name no other one.
#[test]
fn the_readme_and_the_notes_lead_only_to_our_own_addresses() {
    let facts = facts("1.2.3");
    let (maker, _) = facts.repository.rsplit_once('/').unwrap();
    let ours = [&*facts.website, &*facts.repository, maker];
    for text in [read(README), notes()] {
        let mut web = addresses(&text).peekable();
        assert!(web.peek().is_some());
        let other = web.find(|link| {
            let known = |ours: &&str| {
                let rest = link.strip_prefix(*ours);
                rest.is_some_and(|r| r.is_empty() || ours.ends_with('/') || r.starts_with('/'))
            };
            !ours.iter().any(known)
        });
        assert_eq!(other, None);
    }
}

#[test]
fn the_readme_names_the_windows_files_as_the_tables_do() {
    let (readme, facts) = (read(README), facts("1.2.3"));
    let files = downloads(&shipped(), &facts.product, ANY, &facts.repository);
    for file in files.iter().filter(|f| f.host == Host::Windows) {
        assert!(
            readme.contains(&format!("`{}`", file.file)),
            "{}",
            file.file
        );
    }
}

#[test]
fn the_notes_say_what_it_is_as_the_readme_does() {
    let notes = notes();
    let first = notes.lines().skip(1).find(|l| !l.is_empty()).unwrap();
    let (said, _) = first.split_once(". ").unwrap();
    assert!(read(README).contains(said), "{said}");
}

/// The line goes once the listing is live; a command before that would lead people to nothing (ADR-0109).
#[test]
fn a_page_names_a_winget_command_only_once_nothing_is_coming_soon() {
    for text in [read(README), notes()] {
        let named = COMMANDS.iter().any(|c| text.contains(c));
        assert!(!text.contains("winget") || named != text.contains(SOON));
    }
}
