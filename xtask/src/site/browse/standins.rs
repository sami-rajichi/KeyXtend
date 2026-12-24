//! What stands in for the pictures of the running app until they are taken: the page draws them, and this writes their
//! lines in the table. One of the running app is never written over.

use std::path::{Path, PathBuf};

use super::super::shots::{FOLDER, SHOTS, Shot, Table};
use super::super::sources::PICTURES;
use crate::devtools::paths;

/// What the table starts with.
const HEAD: &str = "# The pictures of the running app on the book's pages, written by the tool that takes them, and by\n\
    # `cargo xtask site stand-ins` for those not taken yet, which have `real = false`. A mark is x, y, width, height.\n\n";

/// The table and the folder of its pictures.
pub(super) struct StandIns {
    file: PathBuf,
    pub folder: PathBuf,
    table: Table,
}

impl StandIns {
    /// Reads the table in the sources' folder `from`, if there is one.
    pub(super) fn read(from: &Path) -> Result<Self, String> {
        let file = from.join(SHOTS);
        let told = |e: String| format!("{}: {e}", paths::text(&file));
        let table = if file.exists() {
            let body = std::fs::read_to_string(&file).map_err(|e| told(e.to_string()))?;
            toml::from_str(&body).map_err(|e| told(e.message().to_owned()))?
        } else {
            Table::default()
        };
        let folder = from.join(PICTURES).join(FOLDER);
        Ok(Self {
            file,
            folder,
            table,
        })
    }

    /// Whether the picture `name` is one of the running app.
    pub(super) fn is_real(&self, name: &str) -> bool {
        self.table.shot.iter().any(|s| s.real && s.stem() == name)
    }

    /// Writes the table with the lines of the `drawn` ones in place of their old ones.
    pub(super) fn write(mut self, drawn: Vec<Shot>) -> Result<(), String> {
        let new = |shot: &Shot| drawn.iter().any(|d| d.stem() == shot.stem());
        self.table.shot.retain(|shot| !new(shot));
        self.table.shot.extend(drawn);
        self.table.shot.sort_by_key(Shot::stem);
        let told = |e: String| format!("{}: {e}", paths::text(&self.file));
        let body = toml::to_string(&self.table).map_err(|e| told(e.to_string()))?;
        std::fs::write(&self.file, format!("{HEAD}{body}")).map_err(|e| told(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    /// The line of the picture `name` in English by day.
    fn line(name: &str, real: bool, wide: u32) -> Shot {
        let text = format!(
            "name = \"{name}\"\nlang = \"en\"\nlook = \"day\"\nsize = [{wide}, 8]\nscale = 2\nreal = {real}\n\
             [marks]\nkey = [1, 2, 3, 4]\n"
        );
        toml::from_str(&text).unwrap()
    }

    #[test]
    fn new_lines_take_the_place_of_old_ones_and_the_table_reads_again() {
        let dir = TempDir::new("standins");
        let read = || StandIns::read(dir.path()).unwrap();
        read()
            .write(vec![line("b", false, 8), line("a", true, 8)])
            .unwrap();
        assert!(read().is_real("a-en-day") && !read().is_real("b-en-day"));
        read().write(vec![line("b", false, 4)]).unwrap();
        assert_eq!(read().table.shot, [line("a", true, 8), line("b", false, 4)]);
        let body = std::fs::read_to_string(dir.path().join(SHOTS)).unwrap();
        assert!(
            body.starts_with(HEAD) && body.contains("key = [1, 2, 3, 4]"),
            "{body}"
        );
        // The tool that takes the real ones reads a whole number.
        assert!(body.contains("scale = 2\n"), "{body}");
    }
}
