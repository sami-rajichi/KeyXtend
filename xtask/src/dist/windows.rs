//! `cargo xtask dist windows`: checks the stage and that its program was built at the workspace's version, makes the
//! installer's inputs in `<out_dir>/make`, builds the installer with Inno Setup and zips the portable folder.

mod made;

use std::path::PathBuf;

use kx_platform::LICENCES_DIR;

use self::made::Made;
use super::DistError;
use super::iscc::Iscc;
use super::job::{self, Job, env, ext, named};
use super::portable::{self, Portable};
use crate::devtools::{DevError, own, paths};

/// The folder, under the out folder, of the files the installer is built from, and its made script.
const MAKE: &str = "make";
const MADE: &str = "kx.iss";
/// The side picture, made there.
const SIDE: &str = "side.png";
/// The packages' extensions; Inno adds the installer's.
pub(super) const EXE: &str = "exe";
const ZIP: &str = "zip";

/// Builds the installer and the portable zip, and says where they are.
pub(super) fn run() -> Result<(), DistError> {
    let job = job::read()?;
    let files = job::staged(&job)?;
    let w = &job.config.windows;
    let iscc = Iscc::find(&w.inno, env)?;
    iscc.check(&w.inno.version)?;
    let out = job.setup.path(&job.config.out_dir);
    let (installer, zip) = (
        named(&w.installer, &job.facts),
        named(&w.portable, &job.facts),
    );
    let made = Made::plan(&job, &out);
    let mut planned = made.files(&job.config.languages);
    planned.extend([ext(&installer, EXE), ext(&zip, ZIP)]);
    own::begin(&out, planned.iter())?;
    let agreements = made.agreements(&job)?;
    let mut notices: Vec<PathBuf> = agreements.iter().map(|(_, p)| p.clone()).collect();
    notices.push(made.notice(&job)?);
    let script = made.script(&job, &files, &agreements, &notices)?;
    iscc.build(&script, &made.dir.join(MADE), &out, &installer)?;
    let bytes = zip_portable(&job, &files, &zip, &agreements)?;
    std::fs::write(out.join(ext(&zip, ZIP)), bytes)?;
    for name in [ext(&installer, EXE), ext(&zip, ZIP)] {
        let size = std::fs::metadata(out.join(&name))?.len();
        println!("{} ({} MB)", paths::text(&out.join(name)), paths::mb(size));
    }
    Ok(())
}

/// The portable zip, opening into the folder `top`.
fn zip_portable(
    job: &Job,
    files: &[PathBuf],
    top: &str,
    agreements: &[(String, PathBuf)],
) -> Result<Vec<u8>, DistError> {
    let os = job.stage.os().map_err(DevError::from)?;
    let portable = Portable {
        stage: &job.folder,
        files,
        helper: &os.bin().join(helper(job)?),
        top,
        agreements,
        agreement_dir: LICENCES_DIR,
    };
    portable::make(&portable, level()?).map_err(DistError::Text)
}

/// The setup helper's program, which only Windows' stage ships.
fn helper(job: &Job) -> Result<String, DistError> {
    let os = job.stage.os().map_err(DevError::from)?;
    let setup = os
        .setup
        .as_ref()
        .ok_or_else(|| DistError::Text("the setup helper's table".into()))?;
    Ok(setup.program())
}

/// `text` with Windows' line ends, as the installer's page and Notepad show it.
fn crlf(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// The deflate level of every download, from the words manifest.
fn level() -> Result<u32, DistError> {
    crate::words::download_level().map_err(|e| DistError::Text(format!("the deflate level: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_texts_take_windows_line_ends_once() {
        assert_eq!(crlf("a\nb\r\nc"), "a\r\nb\r\nc");
    }
}
