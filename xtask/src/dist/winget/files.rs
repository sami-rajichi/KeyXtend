//! The listing's four kinds of file, in winget's field order: the version, the installer, the default locale and each
//! other locale.

use std::collections::BTreeSet;

use super::listing::{ID, KIND, Listing, SCHEMA, SWITCH, Text};
use super::yaml::Doc;
use crate::dist::job::DRAFT;

/// The manifest types, which also name each file's schema in its first line, where winget reads them in this case.
const VERSION: &str = "version";
const INSTALLER: &str = "installer";
const DEFAULT_LOCALE: &str = "defaultLocale";
const LOCALE: &str = "locale";

/// Every value the files take, read and worked out before.
pub(super) struct Values<'a> {
    pub listing: &'a Listing,
    pub version: &'a str,
    pub product: &'a str,
    pub maker: &'a str,
    pub maker_page: &'a str,
    pub repository: &'a str,
    pub copyright: &'a str,
    /// The agreement's folder page, which each language's draft follows, the release's page, and the installer's
    /// address, fingerprint and code.
    pub agreement: &'a str,
    pub release_page: &'a str,
    pub installer_url: &'a str,
    pub sha256: &'a str,
    pub product_code: &'a str,
    /// The oldest Windows, winget's processor name and the full powers switch.
    pub oldest: &'a str,
    pub arch: &'a str,
    pub switch: &'a str,
}

impl Values<'_> {
    /// A file of `kind`, its schema line written and its first two fields.
    fn doc(&self, kind: &str) -> Result<Doc<'_>, String> {
        let l = self.listing;
        let schema = l.schema_url.replace(KIND, kind).replace(SCHEMA, &l.schema);
        let mut doc = Doc::new(&schema, &l.limits);
        doc.text("PackageIdentifier", &l.identifier)?;
        doc.text("PackageVersion", self.version)?;
        Ok(doc)
    }

    /// Ends a file of `kind`.
    fn end(&self, mut doc: Doc<'_>, kind: &str) -> Result<String, String> {
        doc.text("ManifestType", kind)?;
        doc.text("ManifestVersion", &self.listing.schema)?;
        Ok(doc.finish())
    }
}

/// The version file, which names the default locale.
pub(super) fn version(v: &Values, default_locale: &str) -> Result<String, String> {
    let mut doc = v.doc(VERSION)?;
    doc.text("DefaultLocale", default_locale)?;
    v.end(doc, VERSION)
}

/// The installer file: Inno for the whole PC, one x64 installer at the release's address with its fingerprint.
pub(super) fn installer(v: &Values) -> Result<String, String> {
    let i = &v.listing.installer;
    let mut doc = v.doc(INSTALLER)?;
    doc.list("Platform", &i.platform)?;
    doc.text("MinimumOSVersion", v.oldest)?;
    doc.text("InstallerType", &i.kind)?;
    doc.text("Scope", &i.scope)?;
    doc.list("InstallModes", &i.modes)?;
    doc.text("UpgradeBehavior", &i.upgrade)?;
    doc.text("ProductCode", v.product_code)?;
    doc.list("UnsupportedArguments", &i.unsupported)?;
    doc.text("ElevationRequirement", &i.elevation)?;
    let one = [
        ("Architecture", v.arch.to_owned()),
        ("InstallerUrl", v.installer_url.to_owned()),
        ("InstallerSha256", v.sha256.to_owned()),
    ];
    doc.item("Installers", &one)?;
    v.end(doc, INSTALLER)
}

/// The locale file of `lang` with its `text`; the default one also names the maker, the pages and the copyright.
pub(super) fn locale(
    v: &Values,
    lang: &str,
    locale: &str,
    text: &Text,
    default: bool,
) -> Result<String, String> {
    let kind = if default { DEFAULT_LOCALE } else { LOCALE };
    let mut doc = v.doc(kind)?;
    doc.text("PackageLocale", locale)?;
    if default {
        maker(&mut doc, v)?;
    }
    doc.text("License", &text.license)?;
    doc.text("LicenseUrl", &format!("{}{lang}.{DRAFT}", v.agreement))?;
    if default {
        doc.text("Copyright", v.copyright)?;
    }
    doc.text("ShortDescription", &text.short)?;
    let filled = text.description.replace(ID, &v.listing.identifier);
    doc.text("Description", &filled.replace(SWITCH, v.switch))?;
    if default {
        doc.text("Moniker", &v.listing.moniker)?;
    }
    tags(&mut doc, v, lang, &text.tags)?;
    if default {
        doc.text("ReleaseNotesUrl", v.release_page)?;
    }
    v.end(doc, kind)
}

/// The maker, their page, the privacy policy, the product and its page.
fn maker(doc: &mut Doc, v: &Values) -> Result<(), String> {
    doc.text("Publisher", v.maker)?;
    doc.text("PublisherUrl", v.maker_page)?;
    let privacy = format!("{}/{}", v.repository, v.listing.privacy);
    doc.text("PrivacyUrl", &privacy)?;
    doc.text("Author", v.maker)?;
    doc.text("PackageName", v.product)?;
    doc.text("PackageUrl", v.repository)
}

/// The search words of `lang`, each once and no more than the table allows.
fn tags(doc: &mut Doc, v: &Values, lang: &str, tags: &[String]) -> Result<(), String> {
    let most = v.listing.most_tags;
    if tags.len() > most {
        return Err(format!("{lang} has {} tags, over {most}", tags.len()));
    }
    if tags.iter().collect::<BTreeSet<_>>().len() < tags.len() {
        return Err(format!("{lang} repeats a tag, which winget refuses"));
    }
    doc.list("Tags", tags)
}
