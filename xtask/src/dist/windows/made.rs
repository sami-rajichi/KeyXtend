//! The files the installer is built from, made in `<out_dir>/make`: the agreements and Inno's licence as text with
//! Windows' line ends, the side picture, and the script's own file.

use std::path::{Path, PathBuf};

use kx_platform::LICENCES_DIR;

use super::{MADE, MAKE, SIDE, crlf, helper};
use crate::devtools::{DevError, paths};
use crate::dist::codes;
use crate::dist::job::{DRAFT, Job, agreement};
use crate::dist::script::{self, Inputs, LANG_DIR};
use crate::dist::{DistError, sha256};
use crate::icons::wizard;

/// The files made to build the installer from.
pub(super) struct Made {
    /// Their folder.
    pub dir: PathBuf,
    /// What the made agreements' names start with: the last of the drafts' folder.
    stem: String,
    /// The name Inno's licence takes among the notices.
    notice: String,
}

impl Made {
    /// Where `job`'s files are made, under `out`.
    pub(super) fn plan(job: &Job, out: &Path) -> Self {
        Self {
            dir: out.join(MAKE),
            stem: job.config.agreement_stem().to_owned(),
            notice: job.config.windows.inno.notice.name.clone(),
        }
    }

    /// Every file it makes, by its path in the out folder.
    pub(super) fn files(&self, languages: &[String]) -> Vec<PathBuf> {
        let texts = languages.iter().map(|l| self.text(l));
        let made = [
            self.dir.join(MADE),
            self.dir.join(SIDE),
            self.dir.join(&self.notice),
        ]
        .into_iter()
        .chain(texts);
        made.map(|p| in_out(&p, &self.dir)).collect()
    }

    /// The made text of `lang`'s agreement, named as the notices folder keeps it.
    fn text(&self, lang: &str) -> PathBuf {
        self.dir.join(agreement(&self.stem, lang))
    }

    /// Makes each language's agreement as text with Windows' line ends, and gives them by language.
    pub(super) fn agreements(&self, job: &Job) -> Result<Vec<(String, PathBuf)>, DistError> {
        let drafts = paths::join_rel(job.setup.root.clone(), &job.config.agreement);
        std::fs::create_dir_all(&self.dir)?;
        let one = |lang: &String| {
            let draft = drafts.join(lang).with_extension(DRAFT);
            let body = std::fs::read_to_string(&draft)
                .map_err(|e| DistError::Text(format!("{}: {e}", paths::text(&draft))))?;
            let made = self.text(lang);
            std::fs::write(&made, crlf(&body))?;
            Ok((lang.clone(), made))
        };
        job.config.languages.iter().map(one).collect()
    }

    /// Makes Inno's licence as text with Windows' line ends, and gives its path.
    pub(super) fn notice(&self, job: &Job) -> Result<PathBuf, DistError> {
        let from = paths::join_rel(job.setup.root.clone(), &job.config.windows.inno.notice.from);
        let body = std::fs::read_to_string(&from)
            .map_err(|e| DistError::Text(format!("{}: {e}", paths::text(&from))))?;
        let made = self.dir.join(&self.notice);
        std::fs::write(&made, crlf(&body))?;
        Ok(made)
    }

    /// The installer's pictures, once the side one is made.
    fn pictures(&self, job: &Job) -> Result<wizard::Pictures, DistError> {
        let w = &job.config.windows.wizard;
        let pictures = wizard::pictures(&job.json, &w.icon, &w.small, w.side)?;
        let pictures =
            pictures.ok_or_else(|| DistError::Text(format!("the icon {}'s pictures", w.icon)))?;
        let side = wizard::centred(&std::fs::read(&pictures.side)?, w.canvas);
        std::fs::write(
            self.dir.join(SIDE),
            side.ok_or_else(|| DistError::Text(paths::text(&pictures.side)))?,
        )?;
        Ok(pictures)
    }

    /// Makes the side picture and the script's file, once every helper code's message is in every language, and gives
    /// the script's path.
    pub(super) fn script(
        &self,
        job: &Job,
        files: &[PathBuf],
        agreements: &[(String, PathBuf)],
        notices: &[PathBuf],
    ) -> Result<PathBuf, DistError> {
        let w = &job.config.windows;
        let pictures = self.pictures(job)?;
        let script = paths::join_rel(job.setup.root.clone(), &w.script);
        let script_dir = script.parent().unwrap_or(&job.setup.root);
        let messages = w.reasons.values().map(String::as_str);
        codes::check_texts(&script_dir.join(LANG_DIR), &job.config.languages, &messages)
            .map_err(DistError::Text)?;
        let os = job.stage.os().map_err(DevError::from)?;
        let program = os.bin().join(job.stage.program());
        let inputs = Inputs {
            stage: &job.folder,
            files,
            program: &paths::text(&program),
            helper: &paths::text(&os.bin().join(helper(job)?)),
            program_sha256: &sha256(&std::fs::read(job.folder.join(&program))?),
            install_mb: shown_mb(installed_bytes(&job.folder, files, notices)?)?,
            agreements,
            notices,
            notices_dir: LICENCES_DIR,
            agreement_ext: &format!(".{DRAFT}"),
            script_dir,
            icon: &pictures.ico,
            images: &pictures.small,
            side: &self.dir.join(SIDE),
        };
        let text = script::render(&job.facts, &job.config, &inputs).map_err(DistError::Text)?;
        std::fs::write(self.dir.join(MADE), text)?;
        Ok(script)
    }
}

/// The bytes the stage's `files` and the made `notices` take once installed, as the full powers page tells.
fn installed_bytes(stage: &Path, files: &[PathBuf], notices: &[PathBuf]) -> std::io::Result<u64> {
    let paths = files.iter().map(|f| stage.join(f));
    let add =
        |sum: u64, path: PathBuf| std::fs::metadata(path).map(|m| sum.saturating_add(m.len()));
    paths.chain(notices.iter().cloned()).try_fold(0, add)
}

/// `bytes` in MB as Windows shows sizes, `kx_ipc::MIB` bytes each, rounded up; the stage budget keeps its 10⁶.
fn shown_mb(bytes: u64) -> Result<u64, DistError> {
    let mib = u64::try_from(kx_ipc::MIB).map_err(|e| DistError::Text(e.to_string()))?;
    Ok(bytes.div_ceil(mib))
}

/// `path`, which lies under `dir` in the out folder, as its path in the out folder.
fn in_out(path: &Path, dir: &Path) -> PathBuf {
    let rel = path.strip_prefix(dir).unwrap_or(path);
    Path::new(MAKE).join(rel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installed_size_counts_the_staged_files_and_the_notices_only() {
        let dir = crate::test_support::TempDir::new("dist-size");
        std::fs::create_dir_all(dir.path().join("qml")).unwrap();
        std::fs::write(dir.path().join("a.dll"), [0; 10]).unwrap();
        std::fs::write(dir.path().join("qml").join("b"), [0; 20]).unwrap();
        std::fs::write(dir.path().join("unlisted"), [0; 40]).unwrap();
        let notice = dir.path().join("notice.txt");
        std::fs::write(&notice, [0; 5]).unwrap();
        let files = [PathBuf::from("a.dll"), Path::new("qml").join("b")];
        assert_eq!(installed_bytes(dir.path(), &files, &[notice]).unwrap(), 35);
        let gone = [PathBuf::from("gone")];
        assert!(installed_bytes(dir.path(), &gone, &[]).is_err());
        assert!(installed_bytes(dir.path(), &[], &gone).is_err());
    }

    #[test]
    fn the_size_line_counts_mb_as_windows_shows_them() {
        let mib = u64::try_from(kx_ipc::MIB).unwrap();
        assert_eq!(shown_mb(mib).unwrap(), 1);
        assert_eq!(shown_mb(mib + 1).unwrap(), 2);
        // A stage of 184,109,739 bytes shows as 176 MB in Explorer, where 10⁶-byte MB would say 185.
        assert_eq!(shown_mb(184_109_739).unwrap(), 176);
    }

    #[test]
    fn the_made_files_are_listed_under_make() {
        let made = Made {
            dir: Path::new("out").join(MAKE),
            stem: "agreement".into(),
            notice: "inno-setup.txt".into(),
        };
        let got = made.files(&["en".into(), "ar".into()]);
        let want: Vec<PathBuf> = [
            "make/kx.iss",
            "make/side.png",
            "make/inno-setup.txt",
            "make/agreement-en.txt",
            "make/agreement-ar.txt",
        ]
        .iter()
        .map(|p| p.split('/').collect())
        .collect();
        assert_eq!(got, want);
    }
}
