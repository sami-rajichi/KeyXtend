//! The UI's texts: Fluent files compiled in, the language choice, and lookups that fall back to English (ADR-0017).
//! A key `group.name` in code is message `group`, attribute `name`, since Fluent ids cannot hold dots.

mod about;
mod clip;
mod cloud;
mod combo;
mod compose;
mod fill;
pub mod keys;
mod langs;
mod lists;
mod parts;
mod said;
mod settings;
mod space;
mod voice;

pub(crate) use compose::clean;
pub use said::{Said, SaidPart};
pub use settings::{aside_key, line_key, row_key, spelled};
pub use space::{SpacePiece, SpaceView};
pub use voice::SetText;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use kx_module_api::HostOs;
use unic_langid::LanguageIdentifier;

/// One language the UI speaks, with its Fluent files.
#[derive(Debug)]
pub struct Lang {
    /// Its BCP-47 tag, the value the `[ui] language` setting names.
    pub tag: &'static str,
    /// It is written right to left: its texts read that way, in the theme's Arabic font, and nothing mirrors.
    pub rtl: bool,
    /// Its main Fluent file, compiled in.
    pub ftl: &'static str,
    /// Its feature files, the clipboard panel's, Quick-fill's, the selection strip's, voice typing's and its cloud
    /// services', Snip's, the Settings window's, its rows' and the languages' names, compiled in and loaded into the same
    /// texts.
    pub extra: &'static [&'static str],
}

impl Lang {
    /// Its Fluent files, the main one first.
    pub fn files(&self) -> impl Iterator<Item = &'static str> + use<> {
        let extra: &'static [&'static str] = self.extra;
        std::iter::once(self.ftl).chain(extra.iter().copied())
    }
}

/// Every language, the fallback first.
pub static LANGS: [Lang; 3] = [
    Lang {
        tag: "en",
        rtl: false,
        ftl: include_str!("../i18n/en.ftl"),
        extra: &[
            include_str!("../i18n/clip/en.ftl"),
            include_str!("../i18n/fill/en.ftl"),
            include_str!("../i18n/sel/en.ftl"),
            include_str!("../i18n/voice/en.ftl"),
            include_str!("../i18n/cloud/en.ftl"),
            include_str!("../i18n/snip/en.ftl"),
            include_str!("../i18n/settings/en.ftl"),
            include_str!("../i18n/rows/en.ftl"),
            include_str!("../i18n/langs/en.ftl"),
        ],
    },
    Lang {
        tag: "fr",
        rtl: false,
        ftl: include_str!("../i18n/fr.ftl"),
        extra: &[
            include_str!("../i18n/clip/fr.ftl"),
            include_str!("../i18n/fill/fr.ftl"),
            include_str!("../i18n/sel/fr.ftl"),
            include_str!("../i18n/voice/fr.ftl"),
            include_str!("../i18n/cloud/fr.ftl"),
            include_str!("../i18n/snip/fr.ftl"),
            include_str!("../i18n/settings/fr.ftl"),
            include_str!("../i18n/rows/fr.ftl"),
            include_str!("../i18n/langs/fr.ftl"),
        ],
    },
    Lang {
        tag: "ar",
        rtl: true,
        ftl: include_str!("../i18n/ar.ftl"),
        extra: &[
            include_str!("../i18n/clip/ar.ftl"),
            include_str!("../i18n/fill/ar.ftl"),
            include_str!("../i18n/sel/ar.ftl"),
            include_str!("../i18n/voice/ar.ftl"),
            include_str!("../i18n/cloud/ar.ftl"),
            include_str!("../i18n/snip/ar.ftl"),
            include_str!("../i18n/settings/ar.ftl"),
            include_str!("../i18n/rows/ar.ftl"),
            include_str!("../i18n/langs/ar.ftl"),
        ],
    },
];

/// The `[ui] language` value that follows the keyboard's language, the one of the layout in front (ADR-0020).
pub const AUTO: &str = "auto";

/// Where a key's group ends and its name starts.
const DOT: char = '.';

/// What separates a language tag's parts: BCP-47's hyphen, and the underscore some systems write.
pub(crate) const TAG_SEPARATORS: [char; 2] = ['-', '_'];

/// A language's texts, safe to share between threads.
type Bundle = FluentBundle<FluentResource>;

/// The keyboard's language: a supported `[ui] language` value `setting` pins it; any other value, `auto` included,
/// follows the layout's language `layout`, else English, also while no layout names one. It never reads the system's.
#[must_use]
pub fn pick(setting: &str, layout: &str) -> &'static Lang {
    find(setting).unwrap_or_else(|| negotiate(layout))
}

/// The system's language, which the tray icon and its menu speak: `os` matched to a language the UI has, else English.
#[must_use]
pub fn os_lang(os: &str) -> &'static Lang {
    negotiate(os)
}

/// The language with tag `tag`, if the UI has it.
#[must_use]
pub fn find(tag: &str) -> Option<&'static Lang> {
    LANGS.iter().find(|l| l.tag == tag)
}

/// The language the UI has closest to `tag`, such as French for `fr-CA`; `None` when it has none near it.
#[must_use]
pub fn spoken(tag: &str) -> Option<&'static Lang> {
    let wanted: Vec<LanguageIdentifier> = langid(tag).into_iter().collect();
    let have: Vec<LanguageIdentifier> = LANGS
        .iter()
        .map(|l| langid(l.tag).unwrap_or_default())
        .collect();
    let best = negotiate_languages(&wanted, &have, None, NegotiationStrategy::Lookup);
    let at = best
        .first()
        .and_then(|id| have.iter().position(|h| h == *id))?;
    LANGS.get(at)
}

/// The language closest to `tag`, else the fallback.
fn negotiate(tag: &str) -> &'static Lang {
    spoken(tag).unwrap_or(&LANGS[0])
}

/// `tag` as a language id; a tag with extensions, such as `fr-FR-u-ca-gregory`, is read by its first part.
fn langid(tag: &str) -> Option<LanguageIdentifier> {
    tag.parse()
        .ok()
        .or_else(|| tag.split(TAG_SEPARATORS).next()?.parse().ok())
}

/// The message and the attribute `key` names; a key without a dot names a message's own text.
fn split(key: &str) -> (&str, Option<&str>) {
    match key.split_once(DOT) {
        Some((group, name)) => (group, Some(name)),
        None => (key, None),
    }
}

/// The key of `id` in `group`.
fn join(group: &str, id: &str) -> String {
    format!("{group}{DOT}{id}")
}

/// `lang`'s texts from all its files; a broken entry is left out and the rest load, so a bad line never stops the UI.
fn bundle(lang: &Lang) -> Bundle {
    let mut b = Bundle::new_concurrent(vec![langid(lang.tag).unwrap_or_default()]);
    // No bidi isolation marks: Qt searches every system font for their glyph, and they turned Arabic lines around
    // (ADR-0022).
    b.set_use_isolating(false);
    for ftl in lang.files() {
        let res = FluentResource::try_new(ftl.to_owned()).unwrap_or_else(|(res, _)| res);
        // A key written twice keeps its first text; the file tests refuse that.
        let _ = b.add_resource(res);
    }
    b
}

/// The first text of `key` among `bundles` on `host`, with `args`: in each bundle, an attribute's per-host text comes
/// before its plain one, in `HostOs::look_up`'s order. Fluent marks a missing argument in the text.
fn find_in(
    bundles: &[Bundle],
    host: HostOs,
    key: &str,
    args: Option<&FluentArgs>,
) -> Option<String> {
    let (id, attr) = split(key);
    bundles.iter().find_map(|b| {
        let message = b.get_message(id)?;
        let pattern = match attr {
            Some(name) => host.look_up(name, |n| message.get_attribute(n))?.value(),
            None => message.value()?,
        };
        let mut errors = Vec::new();
        Some(b.format_pattern(pattern, args, &mut errors).into_owned())
    })
}

/// The texts of one language on one host, with English behind it for any key it lacks.
pub struct I18n {
    /// The language shown.
    lang: &'static Lang,
    /// The system whose per-host texts it reads.
    host: HostOs,
    /// Its texts first, then the fallback's.
    bundles: Vec<Bundle>,
}

impl I18n {
    /// The texts of `lang` on `host`, falling back to English.
    #[must_use]
    pub fn new(lang: &'static Lang, host: HostOs) -> Self {
        Self::of(lang, &LANGS[0], host)
    }

    /// The texts of `lang` on `host`, falling back to `fallback`.
    fn of(lang: &'static Lang, fallback: &'static Lang, host: HostOs) -> Self {
        let mut langs = vec![lang];
        if fallback.tag != lang.tag {
            langs.push(fallback);
        }
        Self {
            lang,
            host,
            bundles: langs.into_iter().map(bundle).collect(),
        }
    }

    /// The language shown.
    #[must_use]
    pub fn lang(&self) -> &'static Lang {
        self.lang
    }

    /// The system whose per-host texts it reads.
    #[must_use]
    pub fn host(&self) -> HostOs {
        self.host
    }

    /// True when the language itself, without the fallback, has a text for `key`.
    #[must_use]
    pub fn has(&self, key: &str) -> bool {
        let own = self.bundles.get(..1).unwrap_or_default();
        find_in(own, self.host, key, None).is_some()
    }

    /// The text of `key`; a key no language has shows as itself.
    #[must_use]
    pub fn text(&self, key: &str) -> String {
        self.format(key, None)
    }

    /// The text of `id` in `group`, such as a module or theme name, or `id` itself when no language has it.
    #[must_use]
    pub fn name_of(&self, group: &str, id: &str) -> String {
        self.find(&join(group, id), None)
            .unwrap_or_else(|| id.to_owned())
    }

    /// The text of `key` with `args`, or the key itself.
    fn format(&self, key: &str, args: Option<&FluentArgs>) -> String {
        self.find(key, args).unwrap_or_else(|| key.to_owned())
    }

    /// The text of `key` with `args` on this host, if any language has it.
    fn find(&self, key: &str, args: Option<&FluentArgs>) -> Option<String> {
        find_in(&self.bundles, self.host, key, args)
    }
}

#[cfg(test)]
mod tests;
