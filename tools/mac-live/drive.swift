// The live test on a Mac (P15): it finds KeyXtend's real keys through the Accessibility API, clicks each with the system's
// mouse, and reads in the target's log what arrived. Usage: drive <keyboard pid> <target pid> <target log> <step> …,
// where a step is `windows`, `names`, `sweep[:latch]`, `pass`, `press:<key>` or a file of cases (`en.txt`).
import AppKit
import ApplicationServices

let args = CommandLine.arguments
let (keyboard, target, log) = (pid_t(args[1])!, pid_t(args[2])!, args[3])
var (passed, failed) = (0, 0)

func check(_ ok: Bool, _ name: String, _ detail: String = "") {
    if ok { passed += 1 } else { failed += 1 }
    print("\(ok ? "PASS" : "FAIL") \(name)\(detail.isEmpty ? "" : ": \(detail)")")
}
func wait(_ seconds: Double) { RunLoop.current.run(until: Date(timeIntervalSinceNow: seconds)) }

// MARK: what the screen holds

struct Shown { let owner: pid_t, name: String, layer: Int, box: CGRect }
// Every window on screen, the front one first.
func shown() -> [Shown] {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    return list.compactMap { w in
        guard let box = CGRect(dictionaryRepresentation: w["kCGWindowBounds"] as! CFDictionary) else { return nil }
        return Shown(owner: w["kCGWindowOwnerPID"] as! pid_t, name: w["kCGWindowName"] as? String ?? "",
                     layer: w["kCGWindowLayer"] as! Int, box: box)
    }
}
// The process the system says is in front.
func front() -> pid_t {
    var (app, pid): (CFTypeRef?, pid_t) = (nil, 0)
    AXUIElementCopyAttributeValue(AXUIElementCreateSystemWide(), kAXFocusedApplicationAttribute as CFString, &app)
    if let app { AXUIElementGetPid(app as! AXUIElement, &pid) }
    return pid
}

// MARK: the keyboard's keys, by the names a screen reader hears

struct Key { let name: String, role: String, box: CGRect }
func read(_ e: AXUIElement, _ what: String) -> CFTypeRef? {
    var v: CFTypeRef?
    return AXUIElementCopyAttributeValue(e, what as CFString, &v) == .success ? v : nil
}
func box(_ e: AXUIElement) -> CGRect {
    var (p, s) = (CGPoint.zero, CGSize.zero)
    if let v = read(e, kAXPositionAttribute) { AXValueGetValue(v as! AXValue, .cgPoint, &p) }
    if let v = read(e, kAXSizeAttribute) { AXValueGetValue(v as! AXValue, .cgSize, &s) }
    return CGRect(origin: p, size: s)
}
func keys() -> [Key] {
    var out: [Key] = []
    func walk(_ e: AXUIElement, _ depth: Int) {
        let role = read(e, kAXRoleAttribute) as? String ?? ""
        let names = [kAXTitleAttribute, kAXDescriptionAttribute].compactMap { read(e, $0) as? String }
        if let name = names.first(where: { !$0.isEmpty }) { out.append(Key(name: name, role: role, box: box(e))) }
        if depth > 0 { (read(e, kAXChildrenAttribute) as? [AXUIElement] ?? []).forEach { walk($0, depth - 1) } }
    }
    walk(AXUIElementCreateApplication(keyboard), 24)
    return out
}
// The keyboard's element called `name`, found as `keys` finds it.
func element(_ name: String) -> AXUIElement? {
    func walk(_ e: AXUIElement, _ depth: Int) -> AXUIElement? {
        let names = [kAXTitleAttribute, kAXDescriptionAttribute].compactMap { read(e, $0) as? String }
        if names.contains(name) { return e }
        guard depth > 0 else { return nil }
        return (read(e, kAXChildrenAttribute) as? [AXUIElement] ?? []).lazy.compactMap { walk($0, depth - 1) }.first
    }
    return walk(AXUIElementCreateApplication(keyboard), 24)
}
// Every text the keyboard's notice window holds now, by role, as a failed case's why.
func notice() -> [String] {
    var out: [String] = []
    func walk(_ e: AXUIElement, _ depth: Int) {
        let role = read(e, kAXRoleAttribute) as? String ?? ""
        for what in [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute] {
            if let v = read(e, what) as? String, !v.isEmpty { out.append("\(role) \(v)") }
        }
        if depth > 0 { (read(e, kAXChildrenAttribute) as? [AXUIElement] ?? []).forEach { walk($0, depth - 1) } }
    }
    let windows = read(AXUIElementCreateApplication(keyboard), kAXWindowsAttribute) as? [AXUIElement] ?? []
    windows.filter { read($0, kAXTitleAttribute) as? String == "KeyXtend notice" }.forEach { walk($0, 12) }
    return out
}
var board: [Key] = []
func refresh() { board = keys() }
func find(_ name: String) -> Key? { board.first { $0.name == name && $0.box.width > 0 } }

// MARK: the mouse

func move(_ to: CGPoint) {
    let source = CGEventSource(stateID: .hidSystemState)
    CGEvent(mouseEventSource: source, mouseType: .mouseMoved, mouseCursorPosition: to, mouseButton: .left)?
        .post(tap: .cghidEventTap)
    wait(0.1)
}
func click(_ at: CGPoint) {
    let source = CGEventSource(stateID: .hidSystemState)
    for (kind, pause) in [(CGEventType.mouseMoved, 0.03), (.leftMouseDown, 0.05), (.leftMouseUp, 0.05)] {
        CGEvent(mouseEventSource: source, mouseType: kind, mouseCursorPosition: at, mouseButton: .left)?
            .post(tap: .cghidEventTap)
        wait(pause)
    }
}
// Clicks the key called `name`; `ax:<key>` presses it through Accessibility, leaving the mouse where it is,
// `over:page` only moves the mouse over the target's long page, in small steps as a hand does, `wait:S` waits and
// `notice` prints what the notice holds and where our windows lie.
func press(_ name: String) -> Bool {
    if name.hasPrefix("wait:") { wait(Double(name.dropFirst(5))!); return true }
    if name == "notice" {
        wait(0.3)
        print("    the notice holds: \(notice())")
        shown().filter { $0.owner == keyboard }.forEach { print("    window \($0)") }
        return true
    }
    if name.hasPrefix("ax:") {
        guard let e = element(String(name.dropFirst(3))) else { print("    no element: \(name)"); return false }
        return AXUIElementPerformAction(e, kAXPressAction as CFString) == .success
    }
    if name == "over:page" {
        let pages = shown().filter { $0.owner == target && $0.layer == 0 }
        guard let page = pages.max(by: { $0.box.minX < $1.box.minX }) else { return false }
        for step in stride(from: 40.0, through: 0.0, by: -10.0) {
            move(CGPoint(x: page.box.midX - step, y: page.box.midY - step))
        }
        return true
    }
    if find(name) == nil { refresh() }
    guard let key = find(name) else {
        print("    missing key: \(name) in \(board.filter { $0.name.count > 2 }.map(\.name))")
        return false
    }
    click(CGPoint(x: key.box.midX, y: key.box.midY))
    return true
}

// MARK: what the target saw

func lines() -> [String] {
    (try? String(contentsOfFile: log, encoding: .utf8))?.split(separator: "\n").map(String.init) ?? []
}
// Empties the target and gives where its log then ends.
func clear() -> Int {
    let from = lines().count
    FileManager.default.createFile(atPath: log + ".clear", contents: nil)
    // A slow machine may take seconds over its first ones.
    for _ in 0..<200 where !lines().dropFirst(from).contains("cleared") { wait(0.05) }
    return lines().count
}
func text(_ from: Int) -> String {
    let last = lines().dropFirst(from).last { $0.hasPrefix("text ") }
    return last.map { unquoted(String($0.dropFirst(5))) } ?? ""
}
// The menu commands and key codes since line `from`, without the modifiers' own.
func events(_ from: Int) -> [String] {
    lines().dropFirst(from).filter { $0.hasPrefix("menu ") || $0.hasPrefix("key ") }
}
// Where the long page was scrolled to, each time it moved up to line `to`.
func places(_ to: Int) -> [Int] {
    lines().prefix(to).filter { $0.hasPrefix("scroll ") }.compactMap { Int($0.dropFirst(7)) }
}
func unquoted(_ s: String) -> String {
    let body = s.replacingOccurrences(of: "\\'", with: "'")
    return (try? JSONDecoder().decode(String.self, from: Data(body.utf8))) ?? s
}

// MARK: the steps

func windows() {
    let all = shown()
    for w in all where [keyboard, target].contains(w.owner) { print("  window \(w)") }
    let (ours, theirs) = (all.filter { $0.owner == keyboard }, all.first { $0.owner == target && $0.layer == 0 })
    let screen = NSScreen.screens[0].frame
    check(!ours.isEmpty, "the keyboard shows")
    check(ours.allSatisfy { $0.layer > 0 }, "its windows lie over every app", "\(ours.map(\.layer))")
    check(ours.allSatisfy { screen.insetBy(dx: -60, dy: -60).contains($0.box) }, "they lie on the screen", "\(screen)")
    check(theirs != nil && front() == target, "the target app stays in front", "front pid \(front())")
}
// Each key that shows one character types it, after `latch` when given; a dead key types it before Space. The only key
// named by two letters is lam-alef, so a short word such as Arabic's Cut is none.
func sweep(_ latch: String?) {
    refresh()
    let space = ["Space", "Espace", "مسافة"].first { find($0) != nil } ?? "Space"
    let letter = { (k: Key) in k.name.count == 1 || k.name.compatibilityMapping().hasPrefix("ل") && k.name.count == 2 }
    let spots = board.filter { $0.role == kAXButtonRole && letter($0) }.map(\.box)
    var (good, bad) = (0, 0)
    for at in spots {
        let from = clear()
        if let latch { _ = press(latch); wait(0.15); refresh() }
        guard let key = board.first(where: { $0.box == at }) else { continue }
        click(CGPoint(x: at.midX, y: at.midY))
        wait(0.15)
        var got = text(from)
        let dead = got.isEmpty
        if dead { _ = press(space); wait(0.15); got = text(from) }
        // A lam-alef key shows its drawn form, so both are compared as the letters they stand for.
        let same = got.compatibilityMapping() == key.name.compatibilityMapping()
        if same { good += 1; continue }
        bad += 1
        print("  \(key.name) typed \(got.debugDescription)\(dead ? " (dead)" : ""), seen: \(lines().dropFirst(max(from - 1, 0)))")
    }
    check(bad == 0 && good > 30, "sweep \(latch ?? "plain")", "\(good) right, \(bad) wrong")
}
// Clicks beside the keys, where the window is clear, reach the app below.
func pass() {
    guard let w = shown().first(where: { $0.owner == keyboard }), let t = shown().first(where: { $0.owner == target })
    else { return check(false, "a clear pixel passes a click") }
    let spot = CGPoint(x: w.box.midX, y: w.box.minY + 3)
    print("  clear spot \(spot), target \(t.box)")
    let from = lines().count
    click(CGPoint(x: t.box.midX, y: t.box.maxY - 30))
    let heard = { lines().dropFirst(from).contains { $0.hasPrefix("click") } }
    // The first click of a run may take a slow machine longer.
    for _ in 0..<60 where !heard() { wait(0.05) }
    check(heard(), "the target hears a click of its own")
}
// Each case of file `path`: name | key ; key ; … | text="…", events=menu Save, scroll=down or scroll=up, or any.
func cases(_ path: String) {
    let all = (try? String(contentsOfFile: path, encoding: .utf8)) ?? ""
    for line in all.split(separator: "\n") where !line.hasPrefix("#") {
        let part = line.components(separatedBy: " | ")
        guard part.count == 3 else { check(false, "case", String(line)); continue }
        let from = clear()
        var ok = part[1].components(separatedBy: " ; ").allSatisfy(press)
        wait(0.4)
        let (got, saw) = (text(from), events(from))
        if part[2].hasPrefix("text=") {
            ok = ok && got == unquoted(String(part[2].dropFirst(5)))
        } else if part[2].hasPrefix("events=") {
            ok = ok && saw.joined(separator: ", ") == part[2].dropFirst(7)
        }
        if part[2].hasPrefix("scroll=") {
            let (was, now) = (places(from).last ?? 0, places(.max).last ?? 0)
            ok = ok && (part[2] == "scroll=down" ? now > was : now < was)
            check(ok, part[0], "from \(was) to \(now)")
            if !ok { print("    the notice holds: \(notice())") }
            continue
        }
        check(ok, part[0], "text \(got.debugDescription), \(saw.joined(separator: ", "))")
    }
}

extension String {
    func compatibilityMapping() -> String { precomposedStringWithCompatibilityMapping }
}

print("accessibility \(AXIsProcessTrusted()), posting \(CGPreflightPostEventAccess())")
for step in args.dropFirst(4) {
    print("== \(step)")
    switch step.split(separator: ":", maxSplits: 1).map(String.init) {
    case ["windows"]: windows()
    case ["names"]: refresh(); board.forEach { print("  \($0.role) \($0.name.debugDescription) \($0.box)") }
    case ["pass"]: pass()
    case ["sweep"]: sweep(nil)
    case let parts where parts.count == 2 && parts[0] == "sweep": sweep(parts[1])
    case let parts where parts.count == 2 && parts[0] == "press": check(press(parts[1]), step); wait(1); refresh()
    default: cases(step)
    }
}
let lost = lines().filter { $0 == "app off" || $0 == "focus off" }.count
check(lost == 0, "the target never lost the focus", "\(lost) times")
// What the target heard just before each loss, so a failed run says which step took the focus.
let heard = lines()
for (i, line) in heard.enumerated() where line == "app off" || line == "focus off" {
    print("    \(line) after: \(heard[max(0, i - 4)..<i].joined(separator: " | "))")
}
print("== \(passed) passed, \(failed) failed")
exit(failed == 0 ? 0 : 1)
