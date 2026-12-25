//! One tab of the browser, asked over its debugging port: it opens a page in a window of any size, answers a script's
//! expression, and gives a picture of what it shows.

use std::net::TcpStream;

use serde::Deserialize;
use serde_json::{Value, json};

use super::super::base64;
use super::socket::Socket;

/// The events that tell of a fault in the page, and where each says what it is.
const THROWN: &str = "Runtime.exceptionThrown";
const LOGGED: &str = "Log.entryAdded";
const BAD: &str = "error";
/// The events that say which page the tab goes to, and that it is there with all it holds.
const CAME: &str = "Page.frameNavigated";
const LOADED: &str = "Page.loadEventFired";
/// An empty page, which every page is opened from, so that one with only another `#` loads too.
const EMPTY: &str = "about:blank";

/// The window and the reader's wishes a page is opened with.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub(in crate::site) struct Room {
    pub name: String,
    pub wide: u32,
    pub high: u32,
    /// How many of the screen's points lie in one of the page's.
    pub sharp: f64,
    /// The system asks for dark colours, and for less motion.
    pub dark: bool,
    pub still: bool,
    /// How often it is opened.
    pub times: u32,
}

/// A tab, and what its page complained of.
pub(in crate::site) struct Tab {
    socket: Socket<TcpStream>,
    session: String,
    last: u64,
    faults: Vec<String>,
    /// The page the tab went to last, and the last one that was there with all it holds, by the browser's own names.
    came: String,
    loaded: String,
}

impl Tab {
    /// The browser itself at the other end of `socket`, asked before it has a tab.
    pub(super) fn over(socket: Socket<TcpStream>) -> Self {
        Self {
            socket,
            session: String::new(),
            last: 0,
            faults: Vec::new(),
            came: String::new(),
            loaded: String::new(),
        }
    }

    /// Opens an empty tab.
    pub(super) fn new(socket: Socket<TcpStream>) -> Result<Self, String> {
        let mut tab = Self::over(socket);
        let made = tab.call("Target.createTarget", &json!({ "url": EMPTY }))?;
        let to = json!({ "targetId": made["targetId"], "flatten": true });
        let taken = tab.call("Target.attachToTarget", &to)?;
        taken["sessionId"]
            .as_str()
            .unwrap_or_default()
            .clone_into(&mut tab.session);
        for part in ["Page.enable", "Runtime.enable", "Log.enable"] {
            tab.call(part, &json!({}))?;
        }
        Ok(tab)
    }

    /// Closes the browser.
    pub(super) fn quit(&mut self) {
        self.session.clear();
        // The browser may close the connection before it answers; it is ended by hand then.
        let _ = self.call("Browser.close", &json!({}));
    }

    /// Opens `url` in `room` and waits until all of it is there. This computer's own lamp, motion and high contrast never
    /// count.
    pub(in crate::site) fn open(&mut self, url: &str, room: &Room) -> Result<(), String> {
        let size = json!({
            "width": room.wide, "height": room.high, "deviceScaleFactor": room.sharp, "mobile": false,
        });
        self.call("Emulation.setDeviceMetricsOverride", &size)?;
        let wish = |name: &str, value: &str| json!({ "name": name, "value": value });
        let light = if room.dark { "dark" } else { "light" };
        let motion = if room.still {
            "reduce"
        } else {
            "no-preference"
        };
        let wishes = [
            wish("prefers-color-scheme", light),
            wish("prefers-reduced-motion", motion),
            wish("forced-colors", "none"),
        ];
        self.call("Emulation.setEmulatedMedia", &json!({ "features": wishes }))?;
        self.go(EMPTY)?;
        self.go(url)
    }

    /// Goes to `url` and waits until all of it is there.
    fn go(&mut self, url: &str) -> Result<(), String> {
        let gone = self.call("Page.navigate", &json!({ "url": url }))?;
        if let Some(why) = gone["errorText"].as_str() {
            return Err(format!("the page did not open: {why}"));
        }
        // An event of the page before may still be on its way, so this one is told by its name.
        while gone["loaderId"] != self.loaded.as_str() {
            let said = self.next()?;
            self.hear(&said);
        }
        Ok(())
    }

    /// Leaves the page, and says what went wrong in it until then.
    pub(in crate::site) fn leave(&mut self) -> Result<Vec<String>, String> {
        self.go(EMPTY)?;
        Ok(std::mem::take(&mut self.faults))
    }

    /// What the page's own scripts make of `expression`, once it is ready.
    pub(in crate::site) fn ask(&mut self, expression: &str) -> Result<Value, String> {
        let asked =
            json!({ "expression": expression, "awaitPromise": true, "returnByValue": true });
        let said = self.call("Runtime.evaluate", &asked)?;
        match said.get("exceptionDetails") {
            Some(thrown) => {
                // A script that did not even start is why its names are missing.
                let mut all = std::mem::take(&mut self.faults);
                all.push(what(thrown));
                Err(all.join("\n"))
            }
            None => Ok(said["result"]["value"].clone()),
        }
    }

    /// The window as it looks, as the bytes of a PNG.
    pub(in crate::site) fn picture(&mut self) -> Result<Vec<u8>, String> {
        let said = self.call("Page.captureScreenshot", &json!({ "format": "png" }))?;
        let data = said["data"].as_str().and_then(base64::decode);
        data.ok_or_else(|| "the browser gave no picture".to_owned())
    }

    /// Has the browser do `method`, and gives its answer.
    pub(super) fn call(&mut self, method: &str, params: &Value) -> Result<Value, String> {
        self.last += 1;
        let mut asked = json!({ "id": self.last, "method": method, "params": params });
        if !self.session.is_empty() {
            asked["sessionId"] = self.session.as_str().into();
        }
        let sent = self.socket.send(&asked.to_string());
        sent.map_err(|e| format!("{method}: {e}"))?;
        loop {
            let mut said = self.next().map_err(|e| format!("{method}: {e}"))?;
            if said["id"] != self.last {
                self.hear(&said);
                continue;
            }
            return match said.get("error") {
                Some(why) => Err(format!("{method}: {}", why["message"])),
                None => Ok(said["result"].take()),
            };
        }
    }

    /// The browser's next message.
    fn next(&mut self) -> Result<Value, String> {
        let text = self
            .socket
            .next()
            .map_err(|e| format!("the browser said no more: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("the browser's answer did not read: {e}"))
    }

    /// Notes what an event tells.
    fn hear(&mut self, said: &Value) {
        let params = &said["params"];
        match said["method"].as_str() {
            Some(CAME) if params["frame"]["parentId"].is_null() => {
                let name = params["frame"]["loaderId"].as_str();
                name.unwrap_or_default().clone_into(&mut self.came);
            }
            Some(LOADED) => self.loaded.clone_from(&self.came),
            Some(THROWN) => self.faults.push(what(&params["exceptionDetails"])),
            Some(LOGGED) if params["entry"]["level"] == BAD => {
                let text = params["entry"]["text"].as_str();
                self.faults.push(text.unwrap_or_default().to_owned());
            }
            _ => {}
        }
    }
}

/// What the browser says of something thrown.
fn what(thrown: &Value) -> String {
    let told = [&thrown["exception"]["description"], &thrown["text"]];
    let told = told.into_iter().find_map(Value::as_str);
    told.unwrap_or("something was thrown").to_owned()
}
