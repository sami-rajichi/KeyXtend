// A plain Mac app the live test types into (P15): one text view, and the menu keys an editor has. It writes each thing
// that happens to it as one line of the file it is given, so the test checks events, not guesses.
import AppKit

let path = CommandLine.arguments[1]
FileManager.default.createFile(atPath: path, contents: nil)
let log = FileHandle(forWritingAtPath: path)!
func note(_ line: String) { log.write((line + "\n").data(using: .utf8)!) }

final class Pad: NSTextView {
    override func keyDown(with e: NSEvent) {
        note("key \(e.keyCode) \(e.modifierFlags.intersection(.deviceIndependentFlagsMask).rawValue)")
        super.keyDown(with: e)
    }
    override func mouseDown(with e: NSEvent) {
        note("click \(Int(NSEvent.mouseLocation.x)),\(Int(NSEvent.mouseLocation.y))")
        super.mouseDown(with: e)
    }
    override func didChangeText() {
        super.didChangeText()
        note("text \(string.debugDescription)")
    }
}

final class Delegate: NSObject, NSApplicationDelegate, NSWindowDelegate {
    func applicationDidResignActive(_ n: Notification) { note("app off") }
    func applicationDidBecomeActive(_ n: Notification) { note("app on") }
    func windowDidResignKey(_ n: Notification) { note("focus off") }
    func windowDidBecomeKey(_ n: Notification) { note("focus on") }
    // The editor's own commands, noted by name; Edit's own ones reach the text view as in any app.
    @objc func command(_ item: NSMenuItem) { note("menu \(item.title)") }
}

let app = NSApplication.shared
let delegate = Delegate()
app.delegate = delegate
app.setActivationPolicy(.regular)

let bar = NSMenu()
func menu(_ title: String, _ items: [(String, Selector, String, NSEvent.ModifierFlags)]) {
    let holder = NSMenuItem()
    let list = NSMenu(title: title)
    for (name, action, key, mods) in items {
        let item = NSMenuItem(title: name, action: action, keyEquivalent: key)
        item.keyEquivalentModifierMask = mods
        if action == #selector(Delegate.command(_:)) { item.target = delegate }
        list.addItem(item)
    }
    holder.submenu = list
    bar.addItem(holder)
}
let command = #selector(Delegate.command(_:))
menu("App", [])
menu("File", [
    ("Save", command, "s", .command), ("Print", command, "p", .command), ("New tab", command, "t", .command),
    ("Reopen tab", command, "t", [.command, .shift]), ("Close", command, "w", .command),
])
menu("Edit", [
    ("Undo", Selector(("undo:")), "z", .command), ("Redo", Selector(("redo:")), "z", [.command, .shift]),
    ("Cut", #selector(NSText.cut(_:)), "x", .command), ("Copy", #selector(NSText.copy(_:)), "c", .command),
    ("Paste", #selector(NSText.paste(_:)), "v", .command),
    ("Select All", #selector(NSText.selectAll(_:)), "a", .command), ("Find", command, "f", .command),
])
menu("View", [
    ("Refresh", command, "r", .command), ("Zoom in", command, "+", .command), ("Zoom out", command, "-", .command),
])
app.mainMenu = bar

let window = NSWindow(contentRect: NSRect(x: 60, y: 420, width: 620, height: 260), styleMask: [.titled, .closable],
                      backing: .buffered, defer: false)
window.title = "kx-target"
window.delegate = delegate
let pad = Pad(frame: window.contentView!.bounds)
pad.allowsUndo = true
pad.isRichText = false
pad.isAutomaticTextReplacementEnabled = false
pad.isAutomaticQuoteSubstitutionEnabled = false
pad.isAutomaticSpellingCorrectionEnabled = false
pad.isContinuousSpellCheckingEnabled = false
pad.autoresizingMask = [.width, .height]
window.contentView!.addSubview(pad)
// Beside it a long page, whose place is noted each time it scrolls.
let page = NSWindow(contentRect: NSRect(x: 720, y: 420, width: 300, height: 260), styleMask: [.titled],
                    backing: .buffered, defer: false)
page.title = "kx-page"
let roll = NSTextView.scrollableTextView()
roll.frame = page.contentView!.bounds
(roll.documentView as! NSTextView).string = (1...400).map { "Line \($0)" }.joined(separator: "\n")
page.contentView!.addSubview(roll)
roll.contentView.postsBoundsChangedNotifications = true
let scrolled = NSView.boundsDidChangeNotification
NotificationCenter.default.addObserver(forName: scrolled, object: roll.contentView, queue: nil) { _ in
    note("scroll \(Int(roll.contentView.bounds.minY))")
}
page.orderFront(nil)
window.makeKeyAndOrderFront(nil)
window.makeFirstResponder(pad)
app.activate(ignoringOtherApps: true)

// The test empties the text by naming `<log>.clear`.
Timer.scheduledTimer(withTimeInterval: 0.05, repeats: true) { _ in
    let ask = path + ".clear"
    guard FileManager.default.fileExists(atPath: ask) else { return }
    pad.string = ""
    // An undo must not reach back into the case before.
    pad.undoManager?.removeAllActions()
    // Gone before the word of it, so the test's next ask is never taken for this one.
    try? FileManager.default.removeItem(atPath: ask)
    note("cleared")
}
app.run()
