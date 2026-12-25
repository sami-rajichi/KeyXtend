//! The version a package carries: the workspace's, which a release needs above 0.0.0, and the one the staged program
//! was built with, which must be the same.

/// The version of a workspace before its first release, which no package may carry.
const UNRELEASED: [u16; 3] = [0, 0, 0];
/// What ends a version's numbers and starts its pre-release or build part, as Cargo writes it.
const PARTS: [char; 2] = ['-', '+'];
/// The characters a version's text may hold, so it can name a file and stand in any script.
const MARKS: [char; 3] = ['.', '-', '+'];

/// A version that can name a release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Release {
    /// The version as Cargo writes it.
    pub text: String,
    /// Its three numbers.
    pub numbers: [u16; 3],
}

impl Release {
    /// True for three numbers alone, as every version people get is named.
    pub(super) fn plain(&self) -> bool {
        !self.text.contains(PARTS)
    }

    /// The four numbers Windows' version facts take, the last one 0, as the programs' own build writes them.
    pub(super) fn windows(&self) -> String {
        let [major, minor, patch] = self.numbers;
        format!("{major}.{minor}.{patch}.0")
    }

    /// The version as Debian orders it: a pre-release part follows a `~`, which sorts before the release itself.
    /// A later dash becomes a dot, as Debian starts its own revision there.
    pub(super) fn debian(&self) -> String {
        let [release, _] = PARTS;
        let first = self.text.find(PARTS);
        match first.map(|at| self.text.split_at(at)) {
            Some((numbers, part)) if part.starts_with(release) => {
                format!("{numbers}~{}", part[1..].replace(release, "."))
            }
            Some((numbers, part)) => format!("{numbers}{}", part.replace(release, ".")),
            None => self.text.clone(),
        }
    }
}

/// The release `version`, or why it cannot name one: three numbers above 0.0.0, then any plain pre-release part.
pub(super) fn release(version: &str) -> Result<Release, String> {
    let plain = |c: char| c.is_ascii_alphanumeric() || MARKS.contains(&c);
    if version.is_empty() || !version.chars().all(plain) {
        return Err(format!("{version:?} holds a character no file name takes"));
    }
    let head = version.split(PARTS).next().unwrap_or_default();
    let parts: Result<Vec<u16>, _> = head.split('.').map(str::parse).collect();
    let numbers: [u16; 3] = parts
        .ok()
        .and_then(|p| p.try_into().ok())
        .ok_or_else(|| format!("{version} needs three numbers"))?;
    if numbers == UNRELEASED {
        return Err(format!(
            "{version} is the workspace's version before any release"
        ));
    }
    Ok(Release {
        text: version.to_owned(),
        numbers,
    })
}

/// Why no release has the `version`, if so.
pub(crate) fn unreleased(version: &str) -> Option<String> {
    release(version).err()
}

/// The version text the program `bytes` carries in its version facts, as its build writes them
/// (`apps/keyxtend/build/res.rs`): the block keyed `ProductVersion`, whose value follows its key on a 4-byte boundary.
pub(super) fn stamped(bytes: &[u8]) -> Option<String> {
    const KEY: &str = "ProductVersion";
    /// A block's length, its value's length in characters, and its kind come before its key.
    const HEAD: usize = 6;
    const WORD: usize = 4;
    let key: Vec<u8> = KEY
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let at = bytes.windows(key.len()).position(|w| w == key)?;
    let block = at.checked_sub(HEAD)?;
    let chars = usize::from(u16::from_le_bytes([
        *bytes.get(block + 2)?,
        *bytes.get(block + 3)?,
    ]));
    let value = block + (HEAD + key.len()).next_multiple_of(WORD);
    let raw = bytes.get(value..value + chars.checked_sub(1)? * 2)?;
    let units: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    String::from_utf16(&units).ok().filter(|v| !v.is_empty())
}

#[cfg(test)]
pub(super) mod tests;
