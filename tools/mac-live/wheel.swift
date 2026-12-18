// A one-time question to a Mac (P15): which way of turning the wheel scrolls another app's window while the pointer rests
// elsewhere, and whether an app hears the pointer move over other apps. Usage: wheel <target pid> <target log>
import AppKit

let (target, log) = (pid_t(CommandLine.arguments[1])!, CommandLine.arguments[2])
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
func wait(_ seconds: Double) { RunLoop.current.run(until: Date(timeIntervalSinceNow: seconds)) }
func offset() -> Double {
    let all = (try? String(contentsOfFile: log, encoding: .utf8)) ?? ""
    let last = all.split(separator: "\n").last { $0.hasPrefix("scroll ") }
    return last.flatMap { Double($0.dropFirst(7)) } ?? 0
}
func pointer() -> CGPoint { CGEvent(source: nil)!.location }
func move(_ to: CGPoint) {
    CGEvent(mouseEventSource: nil, mouseType: .mouseMoved, mouseCursorPosition: to, mouseButton: .left)!
        .post(tap: .cghidEventTap)
}
func wheel(_ units: CGScrollEventUnit, _ by: Int32) -> CGEvent {
    CGEvent(scrollWheelEvent2Source: nil, units: units, wheelCount: 1, wheel1: by, wheel2: 0, wheel3: 0)!
}

let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
let boxes = list.filter { $0["kCGWindowOwnerPID"] as! pid_t == target && $0["kCGWindowLayer"] as! Int == 0 }
    .map { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary)! }
guard let box = boxes.max(by: { $0.minX < $1.minX }) else { print("no window to scroll"); exit(1) }
let (over, rest) = (CGPoint(x: box.midX, y: box.midY), CGPoint(x: 40, y: 900))
print("window \(box), screens \(NSScreen.screens.map(\.frame))")

var heard: [CGPoint] = []
let monitor = NSEvent.addGlobalMonitorForEvents(matching: [.mouseMoved, .leftMouseDown]) { e in
    if let at = e.cgEvent?.location { heard.append(at) }
}
for x in stride(from: 100.0, to: 500.0, by: 50) { move(CGPoint(x: x, y: 300)); wait(0.03) }
wait(0.3)
print("the monitor heard \(heard.count) moves, the last at \(heard.last.map { "\($0)" } ?? "none")")

func ask(_ name: String, _ act: () -> Void) {
    move(rest)
    wait(0.3)
    let before = offset()
    for _ in 0..<5 { act(); wait(0.05) }
    wait(0.6)
    print("\(name): scrolled \(offset() - before), the pointer is at \(pointer())")
}
for (unit, name, by) in [(CGScrollEventUnit.line, "lines", Int32(-3)), (.pixel, "pixels", -30)] {
    ask("\(name), under the pointer") { move(over); wheel(unit, by).post(tap: .cghidEventTap) }
    ask("\(name), placed, posted at the start") {
        let e = wheel(unit, by); e.location = over; e.post(tap: .cghidEventTap)
    }
    ask("\(name), placed, posted to the session") {
        let e = wheel(unit, by); e.location = over; e.post(tap: .cgSessionEventTap)
    }
    ask("\(name), placed, posted to the app") { let e = wheel(unit, by); e.location = over; e.postToPid(target) }
    ask("\(name), a trip in one go") { move(over); wheel(unit, by).post(tap: .cghidEventTap); move(rest) }
    // How long the pointer must stay for the wheel to land before it goes back.
    for ms in [20, 50, 100] {
        ask("\(name), a trip back after \(ms) ms") {
            move(over); wheel(unit, by).post(tap: .cghidEventTap); wait(Double(ms) / 1000); move(rest)
        }
    }
}
if let monitor { NSEvent.removeMonitor(monitor) }
