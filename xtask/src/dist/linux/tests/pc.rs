//! A throwaway PC: a home, the real tools by links, stand-ins for the network and the administrator, and a small stage
//! packed as the real one is. Nothing of this machine's own home, network or packages is touched.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Stdio};

use super::*;

/// The tools the script may use on every Linux; each test's PC has these and the stand-ins, and no more.
const TOOLS: [&str; 28] = [
    "sh",
    "bash",
    "cat",
    "env",
    "id",
    "uname",
    "getconf",
    "sort",
    "head",
    "sed",
    "grep",
    "df",
    "tar",
    "xz",
    "sha256sum",
    "mktemp",
    "mkdir",
    "rmdir",
    "rm",
    "mv",
    "cp",
    "ln",
    "chmod",
    "sync",
    "touch",
    "find",
    "readlink",
    "ldd",
];
/// Copies a file from the folder `served`, as the real ones bring it; each notes its words first, and where it would send
/// plain HTTP. It refuses one word, and tells its version, before all else.
const NETWORK: &str = r#"#!/bin/sh
case " $* " in *' REFUSED '*) exit 2 ;; *' --version '*) exit 0 ;; esac
echo "NAME $*${http_proxy:+ by $http_proxy}" >>"$LOG"
for word; do out=$last last=$word; done
/usr/bin/cp "$SERVED/${last##*/}" "${out#--output-document=}"
"#;
/// Runs the rest, as an administrator would.
const SUDO: &str = "#!/bin/sh\necho \"sudo $*\" >>\"$LOG\"\nexec \"$@\"\n";
/// Notes its words and the rights of the package and its folder, and puts it in or takes it away in dpkg's stand-in.
const APT: &str = r#"#!/bin/sh
echo "apt-get $*" >>"$LOG"
for file; do :; done
case "$*" in
*' install '*)
    /usr/bin/stat -c 'rights %a' "$file" "${file%/*}" >>"$LOG"
    echo installed >"$STATE"
    ;;
*' remove '*) /usr/bin/rm -f "$STATE" ;;
esac
"#;
/// Knows the C library, and the app as `$STATE` says, at `$HAVE`.
const DPKG: &str = r#"#!/bin/sh
case "$*" in
*Version*) echo "$HAVE" ;;
*libc6:amd64) printf installed ;;
*) printf '%s' "$(/bin/cat "$STATE")" ;;
esac
"#;

/// What the script did: its code, and what it said on both ways out.
#[derive(Debug)]
pub(super) struct Done {
    pub code: i32,
    pub said: String,
}

/// The throwaway PC.
pub(super) struct Pc {
    pub dir: TempDir,
    pub home: PathBuf,
    /// The variables beside `HOME` and `PATH`.
    pub vars: Vec<(&'static str, String)>,
    /// The script a person pipes into `sh`.
    pub script: String,
}

impl Pc {
    /// A PC with `curl` and no apt, whose home folder has the name `home`, and the script with its two files.
    pub fn new(home: &str) -> Self {
        let dir = TempDir::new("command-pc");
        let at = |name: &str| dir.path().join(name);
        for folder in ["bin", "served", "stage", "tmp"] {
            std::fs::create_dir(at(folder)).unwrap();
        }
        let home = at(home);
        std::fs::create_dir(&home).unwrap();
        for tool in TOOLS {
            let real = std::env::split_paths("/usr/bin:/bin").map(|d| d.join(tool));
            let real = real.into_iter().find(|p| p.exists());
            std::os::unix::fs::symlink(real.expect(tool), at("bin").join(tool)).unwrap();
        }
        let path = |name: &str| paths(&at(name));
        let vars = vec![
            ("LANG", "en_US.UTF-8".to_owned()),
            ("TMPDIR", path("tmp")),
            ("LOG", path("log")),
            ("SERVED", path("served")),
            ("STATE", path("state")),
            ("HAVE", "0.0.1".to_owned()),
        ];
        let script = made::script(dir.path(), &path("rule"));
        let pc = Self {
            dir,
            home,
            vars,
            script,
        };
        pc.stand_in("curl", &NETWORK.replace("NAME", "curl"));
        // No test waits.
        pc.stand_in("sleep", "#!/bin/sh\necho \"sleep $*\" >>\"$LOG\"\n");
        pc
    }

    /// The same PC with apt, and `sudo` for a person who may use it.
    pub fn with_apt() -> Self {
        let pc = Self::new("home");
        pc.stand_in("sudo", SUDO);
        pc.stand_in("apt-get", APT);
        pc.stand_in("dpkg-query", DPKG);
        pc
    }

    pub fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Puts the script `text` in the place of the tool `name`.
    pub fn stand_in(&self, name: &str, text: &str) {
        let tool = self.at("bin").join(name);
        let _ = std::fs::remove_file(&tool);
        std::fs::write(&tool, text).unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    pub fn without(&self, name: &str) {
        std::fs::remove_file(self.at("bin").join(name)).unwrap();
    }

    /// Puts `wget` in the place of `curl`; the one of now and the new one each refuse the other's word `refused`.
    pub fn with_wget(&self, refused: &str) {
        self.without("curl");
        let text = NETWORK.replace("NAME", "wget");
        self.stand_in("wget", &text.replace("REFUSED", refused));
    }

    /// Gives the variable `name` the value `value`.
    pub fn set(&mut self, name: &'static str, value: &str) {
        self.vars.retain(|(n, _)| *n != name);
        self.vars.push((name, value.to_owned()));
    }

    /// Pipes the script into `sh` with the words `args`.
    pub fn run(&self, args: &[&str]) -> Done {
        self.pipe(&self.script, args)
    }

    /// Pipes `text` into `sh` with the words `args`.
    pub fn pipe(&self, text: &str, args: &[&str]) -> Done {
        let mut shell = self.shell();
        shell.args(["-s", "--"]).args(args).stdin(Stdio::piped());
        let mut child = shell.spawn().unwrap();
        // A script that ends early leaves the rest unread.
        let _ = child.stdin.take().unwrap().write_all(text.as_bytes());
        done(child)
    }

    /// Runs the copy the folder kept with `--remove`, as the script told the person.
    pub fn remove(&self) -> Done {
        self.kept(&self.root(), &["--remove"])
    }

    /// Runs the script that the copy in `folder` kept, with the words `args`.
    pub fn kept(&self, folder: &Path, args: &[&str]) -> Done {
        let mut shell = self.shell();
        shell.arg(folder.join("install.sh")).args(args);
        done(shell.stdin(Stdio::null()).spawn().unwrap())
    }

    /// A shell of this PC that has no script yet.
    pub fn shell(&self) -> Command {
        let mut shell = Command::new("/bin/sh");
        shell
            .current_dir("/")
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", self.at("bin"))
            .envs(self.vars.iter().map(|(n, v)| (n, v)))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        shell
    }

    /// The program's folder in the home.
    pub fn root(&self) -> PathBuf {
        self.home.join(".local/opt/keyxtend")
    }

    /// Every file, folder and link of the home.
    pub fn listed(&self) -> BTreeSet<String> {
        let mut all = BTreeSet::new();
        let mut todo = vec![self.home.clone()];
        while let Some(folder) = todo.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let entry = entry.unwrap();
                all.insert(paths(entry.path().strip_prefix(&self.home).unwrap()));
                if entry.file_type().unwrap().is_dir() {
                    todo.push(entry.path());
                }
            }
        }
        all
    }

    /// What the stand-ins noted.
    pub fn log(&self) -> String {
        std::fs::read_to_string(self.at("log")).unwrap_or_default()
    }

    /// Starts the installed program, which here only waits.
    pub fn start(&self) -> Running {
        let program = self.root().join("bin/keyxtend");
        Running(Command::new(program).arg("60").spawn().unwrap())
    }

    /// Writes `text` under the home at `place`.
    pub fn write(&self, place: &str, text: &str) -> PathBuf {
        let file = self.home.join(place);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        file
    }
}

/// A copy of the program that a test started; it ends with the test.
pub(super) struct Running(Child);

impl Running {
    /// The program the kernel shows for it.
    pub fn program(&self) -> String {
        let link = format!("/proc/{}/exe", self.0.id());
        paths(&std::fs::read_link(link).unwrap())
    }

    /// True once it ended by itself or by a signal, which it gets a moment for.
    pub fn ended(&mut self) -> bool {
        self.0.wait().is_ok_and(|s| !s.success())
    }

    /// Its process.
    pub fn id(&self) -> u32 {
        self.0.id()
    }

    pub fn runs(&mut self) -> bool {
        self.0.try_wait().unwrap().is_none()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn paths(path: &Path) -> String {
    path.to_str().unwrap().to_owned()
}

/// What `child` said and ended with.
pub(super) fn done(child: Child) -> Done {
    let out = child.wait_with_output().unwrap();
    let said = [out.stdout, out.stderr].concat();
    Done {
        code: out.status.code().unwrap_or(-1),
        said: String::from_utf8(said).unwrap(),
    }
}
