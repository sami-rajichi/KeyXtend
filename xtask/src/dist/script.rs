//! The file `packaging/windows/keyxtend.iss` takes in first: every name and value it uses as a define, its languages
//! with their agreement, the Settings entry's name in each, and one line per file it installs.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use kx_platform::ui::Command;

use super::codes;
use super::config::DistConfig;
use super::facts::Facts;
use super::job::DRAFT;

mod entries;

/// The script's own messages, beside it, one `<language>.isl` each.
pub(super) const LANG_DIR: &str = "lang";
pub(super) const ISL: &str = "isl";
/// What joins a list in a define, and a helper code to its message among the reasons.
pub(super) const LIST_SEP: char = ',';
pub(super) const PAIR_SEP: char = ':';
/// Where Inno finds its own message files.
const COMPILER: &str = "compiler:";
/// The GitHub page of a file at a tag: `<repository>/blob/<tag>/<path>`.
const BLOB: &str = "blob";
/// What an Inno value takes for a literal brace.
const BRACE: &str = "{";
/// What Inno adds to the id to name its key among the installed programs.
const INNO_KEY: &str = "_is1";
/// The flags of every installed file: replaced whatever its version, and deleted at the next restart when in use.
const FILE_FLAGS: &str = "ignoreversion uninsrestartdelete";

/// What the script needs beyond the facts: the files and where they lie.
pub(super) struct Inputs<'a> {
    /// The stage, and each of its files by its path in it.
    pub stage: &'a Path,
    pub files: &'a [PathBuf],
    /// The program and the helper, by name, the program's SHA-256 in hex, and the installed files' size in MB as Windows shows it.
    pub program: &'a str,
    pub helper: &'a str,
    pub program_sha256: &'a str,
    pub install_mb: u64,
    /// Each language's agreement, made as text.
    pub agreements: &'a [(String, PathBuf)],
    /// The made texts that go among the notices, the agreements and Inno's licence, and the notices' folder.
    pub notices: &'a [PathBuf],
    pub notices_dir: &'a str,
    /// The agreement's extension on the project.
    pub agreement_ext: &'a str,
    /// The script's folder, the installer's icon, its small pictures and its side picture.
    pub script_dir: &'a Path,
    pub icon: &'a Path,
    pub images: &'a [PathBuf],
    pub side: &'a Path,
}

/// The whole file, from `facts`, `config` and `inputs`.
pub(super) fn render(
    facts: &Facts,
    config: &DistConfig,
    inputs: &Inputs,
) -> Result<String, String> {
    let mut out = String::new();
    for (name, value) in defines(facts, config, inputs)? {
        let _ = writeln!(out, "#define {name} '{}'", value.replace('\'', "''"));
    }
    languages(&mut out, config, inputs);
    entries::names(&mut out, facts)?;
    entries::stale(&mut out, facts);
    files(&mut out, inputs);
    Ok(out)
}

/// Every define, by name, as the script and its code use them, with one per helper code and the codes' messages.
fn defines(
    facts: &Facts,
    config: &DistConfig,
    inputs: &Inputs,
) -> Result<Vec<(String, String)>, String> {
    let mut all = setup(facts, config, inputs);
    all.extend(pages(config));
    all.extend(app(facts, config, inputs));
    all.extend(person(config));
    let reasons = &config.windows.reasons;
    all.push((
        "Reasons",
        codes::reasons(&facts.codes, facts.sign.codes.done, reasons)?,
    ));
    let mut named: Vec<(String, String)> =
        all.into_iter().map(|(n, v)| (n.to_owned(), v)).collect();
    let each = facts.codes.iter();
    named.extend(each.map(|(name, code)| (codes::define(name), code.to_string())));
    Ok(named)
}

/// The installer's own defines: its id, names, version, limits, pictures, agreement page, switches and own exit code.
fn setup(facts: &Facts, config: &DistConfig, inputs: &Inputs) -> Vec<(&'static str, String)> {
    let w = &config.windows;
    let images: Vec<String> = inputs.images.iter().map(|p| text(p)).collect();
    vec![
        ("AppId", format!("{BRACE}{BRACE}{}}}", w.app_id)),
        ("Product", facts.product.clone()),
        ("Maker", facts.maker.clone()),
        ("MakerUrl", maker_page(&facts.repository)),
        ("Website", facts.website.clone()),
        ("Version", facts.version.text.clone()),
        ("VersionNumbers", facts.version.windows()),
        ("VersionParts", facts.version.windows().replace('.', ",")),
        ("Arch", w.arch.clone()),
        ("MinWindows", w.oldest.clone()),
        ("SetupMutex", w.setup_mutex.clone()),
        ("SetupIcon", text(inputs.icon)),
        ("SmallImages", images.join(&LIST_SEP.to_string())),
        ("SideImage", text(inputs.side)),
        ("AgreementUrl", agreement_page(facts, config)),
        ("AgreementExt", inputs.agreement_ext.to_owned()),
        ("FullPowers", w.full_powers.clone()),
        ("OtherFolderExit", w.other_folder.to_string()),
        ("SpawnSwitch", w.inno.spawned.clone()),
    ]
}

/// The pages' sizes for one finger, the packing, the sign-in task, the `--quit` calls and the separators.
fn pages(config: &DistConfig) -> Vec<(&'static str, String)> {
    let w = &config.windows;
    let [width, height] = w.pages.button;
    vec![
        ("WizardSize", w.pages.size.to_string()),
        ("ButtonWidth", width.to_string()),
        ("ButtonHeight", height.to_string()),
        ("RowHeight", w.pages.row.to_string()),
        ("Compression", w.compression.clone()),
        ("SignInTask", w.signin_task.clone()),
        ("QuitCalls", w.quit_calls.to_string()),
        ("ListSep", LIST_SEP.to_string()),
        ("PairSep", PAIR_SEP.to_string()),
    ]
}

/// The program's and the helper's defines: names, its hash, switches, the sign-in entry and the helper's tries.
fn app(facts: &Facts, config: &DistConfig, inputs: &Inputs) -> Vec<(&'static str, String)> {
    let (w, sign) = (&config.windows, &facts.sign.switch);
    vec![
        ("Program", inputs.program.to_owned()),
        ("Helper", inputs.helper.to_owned()),
        ("ProgramSha256", inputs.program_sha256.to_owned()),
        ("InstallMb", inputs.install_mb.to_string()),
        ("HelperCopy", facts.sign.files.copy.clone()),
        ("QuitFlag", Command::Quit.flag()),
        ("SettingsFlag", Command::Settings.flag()),
        ("SettingsIcon", facts.settings_icon.to_string()),
        ("SettingsId", facts.settings_id.clone()),
        ("Mutex", facts.mutex.clone()),
        ("RunKey", facts.entry.key.clone()),
        ("RunValue", facts.entry.value.clone()),
        ("RunData", quoted(&facts.entry.command)),
        ("MarksKey", facts.marks.clone()),
        ("SignSwitch", sign.sign.clone()),
        ("CertMark", facts.sign.certificate.mark.clone()),
        ("CertSubject", facts.sign.certificate.subject.clone()),
        ("RemoveSwitch", sign.remove.clone()),
        ("HelperTries", w.helper.tries.to_string()),
        ("HelperWaitMs", w.helper.wait_ms.to_string()),
        ("MediaDlls", facts.media.join(&LIST_SEP.to_string())),
        ("DataDir", facts.app.clone()),
    ]
}

/// The maker's page: the repository's address without its last part.
pub(super) fn maker_page(repository: &str) -> String {
    repository
        .rsplit_once('/')
        .map_or_default(|(maker, _)| maker.to_owned())
}

/// The agreement's folder on the project at the version's tag; a language's `<language>.md` follows.
pub(super) fn agreement_page(facts: &Facts, config: &DistConfig) -> String {
    agreement_folder(config, &facts.repository, &facts.version.text)
}

fn agreement_folder(config: &DistConfig, repository: &str, version: &str) -> String {
    let tag = config.tag(version);
    format!("{repository}/{BLOB}/{tag}/{}/", config.agreement)
}

/// The page of each language's agreement, for the release `version` of the project at `repository`.
pub(crate) fn agreements(
    config: &DistConfig,
    repository: &str,
    version: &str,
) -> BTreeMap<String, String> {
    let folder = agreement_folder(config, repository, version);
    let page = |lang: &String| (lang.clone(), format!("{folder}{lang}.{DRAFT}"));
    config.languages.iter().map(page).collect()
}

/// The name Inno gives the install `app_id` among Windows' installed programs.
pub(super) fn uninstall_name(app_id: &str) -> String {
    format!("{{{app_id}}}{INNO_KEY}")
}

/// Where Windows names the person removing the app and their folders, and where it lists this install.
fn person(config: &DistConfig) -> Vec<(&'static str, String)> {
    let (w, p) = (&config.windows, &config.windows.person);
    vec![
        (
            "UninstallKey",
            format!("{}\\{}", w.uninstall.key, uninstall_name(&w.app_id)),
        ),
        ("InstallFolder", w.uninstall.folder.clone()),
        ("InstalledVersion", w.uninstall.version.clone()),
        ("SessionsKey", p.sessions.clone()),
        ("SessionUser", p.user.clone()),
        ("ProfilesKey", p.profiles.clone()),
        ("ProfileValue", p.profile.clone()),
        ("LocalData", p.local.clone()),
        ("PersonKey", p.key.clone()),
        ("PersonData", p.data.clone()),
    ]
}

/// `[Languages]`: each language with Inno's messages, the script's own and its agreement.
fn languages(out: &mut String, config: &DistConfig, inputs: &Inputs) {
    let _ = writeln!(out, "\n[Languages]");
    let ours = inputs.script_dir.join(LANG_DIR);
    for (lang, agreement) in inputs.agreements {
        let inno = config
            .windows
            .inno
            .messages
            .get(lang)
            .map_or_default(|m| m.replace('/', "\\"));
        let own = ours.join(lang).with_extension(ISL);
        let messages = format!("{COMPILER}{inno},{}", text(&own));
        let _ = writeln!(
            out,
            "Name: {}; MessagesFile: {}; LicenseFile: {}",
            quoted(lang),
            quoted(&messages),
            quoted(&text(agreement))
        );
    }
}

/// `[Files]`: each staged file in its folder under the install folder, and the made texts among the notices.
fn files(out: &mut String, inputs: &Inputs) {
    let _ = writeln!(out, "\n[Files]");
    for file in inputs.files {
        let folder = file.parent().filter(|p| !p.as_os_str().is_empty());
        let dest = folder.map_or_else(
            || "{app}".to_owned(),
            |f| format!("{{app}}\\{}", inno(&text(f))),
        );
        let source = text(&inputs.stage.join(file));
        let _ = writeln!(
            out,
            "Source: {}; DestDir: {}; Flags: {FILE_FLAGS}",
            quoted(&source),
            quoted(&dest)
        );
    }
    let dest = quoted(&format!("{{app}}\\{}", inno(inputs.notices_dir)));
    for made in inputs.notices {
        let _ = writeln!(
            out,
            "Source: {}; DestDir: {dest}; Flags: {FILE_FLAGS}",
            quoted(&text(made))
        );
    }
}

/// `path` as text with Windows' separators.
fn text(path: &Path) -> String {
    path.to_string_lossy().replace('/', "\\")
}

/// `value` as one Inno parameter in quotes, each quote doubled.
fn quoted(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

/// `value` with each brace doubled, so Inno takes it as text and not as a constant.
fn inno(value: &str) -> String {
    value.replace(BRACE, "{{")
}

#[cfg(test)]
mod tests;
