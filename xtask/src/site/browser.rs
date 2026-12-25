//! A browser of this computer, started without a window and with an empty profile of its own, which goes with it.

mod find;
mod home;
mod socket;
mod tab;

use std::io;
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub(super) use self::find::BrowserConfig;
use self::home::Home;
use self::socket::Socket;
pub(super) use self::tab::{Room, Tab};
use crate::devtools::paths;

/// Never a window, an empty profile, and a port the browser picks and writes into its profile.
const HIDDEN: &str = "--headless=new";
const PROFILE: &str = "--user-data-dir=";
const PORT: &str = "--remote-debugging-port=0";
const PORT_FILE: &str = "DevToolsActivePort";
/// What Windows calls the folder for passing files. Edge leaves empty ones there, so it gets one that goes with it.
const TEMPS: [&str; 2] = ["TEMP", "TMP"];
/// How long until that file, the browser's end and its closed files are looked for again, and how often the last two are.
const LOOK: Duration = Duration::from_millis(50);
const LOOKS: u32 = 20;

/// The browser while it runs. It ends, and its folder goes, when this is dropped.
pub(super) struct Browser {
    child: Child,
    pub tab: Tab,
    // Dropped after the browser has ended.
    _home: Home,
}

/// Ends the browsers that commands ended from outside left in the folder `under`, and removes their folders.
pub(super) fn sweep(under: &Path) {
    home::sweep(under);
}

impl Browser {
    /// Starts the first browser found as number `n` of this command, with its folder in `under`.
    pub(super) fn start(config: &BrowserConfig, under: &Path, n: usize) -> Result<Self, String> {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let found = config.find(
            |name| std::env::var(name).ok(),
            std::env::split_paths(&path),
            Path::is_file,
        );
        let program = found.ok_or(
            "there is no Edge, Chrome or Chromium on this computer, so the page was not opened",
        )?;
        let home = Home::new(under, &format!("{}-{n}", std::process::id()))
            .map_err(|e| format!("{}: {e}", paths::text(under)))?;
        let profile = home.profile();
        let mut child = Command::new(&program)
            .args([HIDDEN, PORT])
            .arg(format!("{PROFILE}{}", paths::text(&profile)))
            .args(&config.flags)
            .envs(TEMPS.map(|name| (name, home.temp())))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{} did not start: {e}", paths::text(&program)))?;
        match connect(&profile, &mut child, Duration::from_secs(config.wait_s)) {
            Ok(tab) => Ok(Self {
                child,
                tab,
                _home: home,
            }),
            Err(why) => {
                end(&mut child);
                Err(why)
            }
        }
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        self.tab.quit();
        for _ in 0..LOOKS {
            if !matches!(self.child.try_wait(), Ok(None)) {
                break;
            }
            std::thread::sleep(LOOK);
        }
        end(&mut self.child);
    }
}

/// A tab of the browser `child`, whose profile is `profile`, once it listens.
fn connect(profile: &Path, child: &mut Child, wait: Duration) -> Result<Tab, String> {
    let start = Instant::now();
    loop {
        if let Some(socket) = socket_of(profile, wait) {
            return Tab::new(socket.map_err(|e| format!("the browser did not answer: {e}"))?);
        }
        if let Ok(Some(how)) = child.try_wait() {
            return Err(format!("the browser ended before it listened: {how}"));
        }
        if start.elapsed() > wait {
            return Err("the browser did not start in time".to_owned());
        }
        std::thread::sleep(LOOK);
    }
}

/// A connection to the browser whose profile is `profile`; `None` while it has not said where it listens.
fn socket_of(profile: &Path, wait: Duration) -> Option<io::Result<Socket<TcpStream>>> {
    let told = std::fs::read_to_string(profile.join(PORT_FILE)).ok()?;
    let (port, path) = told.split_once('\n')?;
    let port = port.trim().parse().ok()?;
    Some(socket::connect(port, path.trim(), wait))
}

/// Ends `child` if it still runs; one that is gone already is fine.
fn end(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn a_browser_that_ends_at_once_is_not_waited_for() {
        let under = TempDir::new("no-browser");
        // This test program, asked for its tests' names, ends at once and never listens.
        let mut child = Command::new(std::env::current_exe().unwrap())
            .arg("--list")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let why = connect(under.path(), &mut child, Duration::from_secs(600)).err();
        assert!(why.unwrap().contains("ended before it listened"));
    }
}
