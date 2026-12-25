//! The web addresses the page may lead to, and those found in a source.

/// What starts an address the table may allow, and the two it names by a word: the project's page and the website.
pub(super) const SCHEME: &str = "https://";
pub(super) const REPOSITORY: &str = "{repository}";
pub(super) const WEBSITE: &str = "{website}";
/// What parts any scheme from its host, and what starts a host in any source.
const AFTER_SCHEME: &str = "://";
const WWW: &str = "www.";
/// The one host made-up data may name.
const EXAMPLE: &str = "example.com";
/// The names of the kinds of markup, which look like addresses and are never read from there.
const NAMESPACES: [&str; 3] = [
    "http://www.w3.org/1999/xhtml",
    "http://www.w3.org/1999/xlink",
    "http://www.w3.org/2000/svg",
];
/// Where a project's releases lie under its page, in small letters, as GitHub reads any.
const RELEASES: &str = "/releases/";
/// Steps up and marks a browser reads otherwise than they look; after a `%` any letter can hide.
const TRICKS: [&str; 4] = ["..", "\\", "@", "%"];
/// What a host's ending starts with when it is written for machines, and the least letters of any other.
const CODED: &str = "xn--";
const SHORTEST: usize = 2;
/// The marks an address may hold besides letters and digits, and those that part it.
const HOLDS: &str = "._-~%+@:/?#=&\\";
const PARTS: [char; 6] = ['/', '?', '#', ':', '=', '&'];

/// The allowed addresses, the only files of a release among them, and the endings that make a word a file's name.
#[derive(Debug, Clone, Default)]
pub(super) struct Links {
    allowed: Vec<String>,
    /// Where the project's releases lie, and the files of this one.
    releases: Option<String>,
    offered: Vec<String>,
    files: Vec<String>,
}

impl Links {
    /// The table's `links`, with the project's page and the website in their places, and its kinds of `files`.
    pub(super) fn new(links: &[String], repository: &str, website: &str, files: &[String]) -> Self {
        let fill = |l: &String| l.replace(REPOSITORY, repository).replace(WEBSITE, website);
        Self {
            allowed: links.iter().map(fill).collect(),
            releases: Some(repository.to_lowercase() + RELEASES),
            offered: Vec::new(),
            files: files.to_vec(),
        }
    }

    /// The same with the addresses of a release's files, `offered`, and `more` places.
    pub(super) fn with(mut self, (offered, more): (Vec<String>, Vec<String>)) -> Self {
        self.offered = offered;
        self.allowed.extend(more);
        self
    }

    /// Whether the page may lead to `address`: one of the list, or what lies under it, but under the releases only to
    /// the files of this one.
    pub(super) fn allow(&self, address: &str) -> bool {
        let under = |l: &String| {
            let rest = address.strip_prefix(l.as_str());
            rest.is_some_and(|r| r.is_empty() || l.ends_with('/') || r.starts_with(['/', '?', '#']))
        };
        let small = address.to_lowercase();
        let released = |r: &String| small.starts_with(r.as_str());
        if self.releases.as_ref().is_some_and(released) {
            return self.offered.iter().any(|o| o == address);
        }
        // A browser drops a line end or a tab inside an address, which can hide a step up.
        let odd = |c: char| c.is_whitespace() || c.is_control();
        !small.contains(odd)
            && !TRICKS.iter().any(|t| small.contains(t))
            && self.allowed.iter().any(under)
    }

    /// Whether `text` names a web address that is neither allowed nor made up. With `prose`, a bare host counts too.
    pub(super) fn strange_in(&self, text: &str, prose: bool) -> bool {
        let ends = |c: char| !c.is_alphanumeric() && !HOLDS.contains(c);
        text.split(ends).any(|word| self.strange(word, prose))
    }

    /// Whether `word` holds such an address.
    fn strange(&self, word: &str, prose: bool) -> bool {
        let word = word.trim_end_matches(['.', ':', '?']);
        if word.contains(AFTER_SCHEME) {
            // One address may hold another, as `?to=https://…`.
            let mut all = word.match_indices(AFTER_SCHEME);
            return all.any(|(at, _)| self.strange_at(word, at));
        }
        let mut rest = word;
        loop {
            rest = rest.trim_start_matches(|c: char| !c.is_alphanumeric());
            let part = rest.split(PARTS).next().unwrap_or_default();
            if part.starts_with(WWW) || (prose && self.is_host(part)) {
                return !self.known(part, rest);
            }
            if part.len() == rest.len() {
                return false;
            }
            rest = &rest[part.len()..];
        }
    }

    /// Whether the address in `word` whose `://` stands at `at` is neither allowed nor made up.
    fn strange_at(&self, word: &str, at: usize) -> bool {
        let scheme = |c: char| c.is_ascii_alphanumeric();
        let start = word[..at].trim_end_matches(scheme).len();
        let address = &word[start..];
        let known = NAMESPACES.contains(&address) || self.allow(address);
        !known && !made_up(host(&word[at + AFTER_SCHEME.len()..]))
    }

    /// Whether `part` reads as a host: a name, a dot and an ending in letters that no file has. An e-mail address is
    /// another check's to tell.
    fn is_host(&self, part: &str) -> bool {
        let Some((name, ending)) = part.rsplit_once('.') else {
            return false;
        };
        let ending = ending.to_lowercase();
        let letters = ending.chars().all(char::is_alphabetic) && ending.chars().count() >= SHORTEST;
        name.ends_with(char::is_alphanumeric)
            && !name.contains('@')
            && (letters || ending.starts_with(CODED))
            && !self.files.contains(&ending)
    }

    /// Whether the address `rest`, which starts with `host`, is made up, on the list, or a listed host alone.
    fn known(&self, host: &str, rest: &str) -> bool {
        let small = host.to_lowercase();
        let of = |l: &String| {
            let listed = l.strip_prefix(SCHEME);
            listed.is_some_and(|l| self::host(l) == small)
        };
        let alone = rest.trim_end_matches('/').len() == host.len();
        made_up(host)
            || self.allow(&format!("{SCHEME}{rest}"))
            || (alone && self.allowed.iter().any(of))
    }
}

/// The host that `address`, without its scheme, starts with.
fn host(address: &str) -> &str {
    let host = address.split(['/', '?', '#', ':']).next();
    host.unwrap_or_default()
}

/// Whether `host` is the one for made-up data, or under it.
pub(super) fn made_up(host: &str) -> bool {
    let host = host.to_lowercase();
    host.strip_suffix(EXAMPLE)
        .is_some_and(|h| h.is_empty() || h.ends_with('.'))
}
