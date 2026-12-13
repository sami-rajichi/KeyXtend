#!/bin/bash
# A one-off CI probe (P15): reports whether this Mac lets a test post keys and clicks, read the screen and reach a
# target window, before the macOS adapter's real tests rely on it.
set -u
dir="${RUNNER_TEMP:-/tmp}/mac-probe"
mkdir -p "$dir" && cd "$dir" || exit 1
: > keys.log

cat > target.swift <<'EOF'
import AppKit
let log = FileHandle(forWritingAtPath: CommandLine.arguments[1])!
func note(_ s: String) { log.write((s + "\n").data(using: .utf8)!) }
final class View: NSTextView {
    override func keyDown(with e: NSEvent) { note("key \(e.keyCode) \(e.characters ?? "")"); super.keyDown(with: e) }
    override func mouseDown(with e: NSEvent) { note("click"); super.mouseDown(with: e) }
}
let app = NSApplication.shared
app.setActivationPolicy(.regular)
let win = NSWindow(contentRect: NSRect(x: 200, y: 200, width: 400, height: 200), styleMask: [.titled],
                   backing: .buffered, defer: false)
let view = View(frame: win.contentView!.bounds)
win.contentView!.addSubview(view)
win.makeKeyAndOrderFront(nil)
win.makeFirstResponder(view)
app.activate(ignoringOtherApps: true)
app.run()
EOF

cat > post.py <<'EOF'
import ctypes, time
cg = ctypes.cdll.LoadLibrary("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
ax = ctypes.cdll.LoadLibrary("/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices")
ax.AXIsProcessTrusted.restype = ctypes.c_bool
names = ["CGPreflightPostEventAccess", "CGPreflightListenEventAccess", "CGPreflightScreenCaptureAccess"]
for n in names:
    getattr(cg, n).restype = ctypes.c_bool
print("accessibility", ax.AXIsProcessTrusted(), *(f"{n[11:]}={getattr(cg, n)()}" for n in names))
cg.CGEventCreateKeyboardEvent.restype = ctypes.c_void_p
cg.CGEventCreateKeyboardEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint16, ctypes.c_bool]
cg.CGEventPost.argtypes = [ctypes.c_uint32, ctypes.c_void_p]
for code in (0, 11):  # a, b
    for down in (True, False):
        cg.CGEventPost(0, cg.CGEventCreateKeyboardEvent(None, code, down)); time.sleep(0.1)
class Point(ctypes.Structure):
    _fields_ = [("x", ctypes.c_double), ("y", ctypes.c_double)]
cg.CGEventCreateMouseEvent.restype = ctypes.c_void_p
cg.CGEventCreateMouseEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint32, Point, ctypes.c_uint32]
cg.CGMainDisplayID.restype = ctypes.c_uint32
cg.CGDisplayPixelsHigh.restype = ctypes.c_size_t
cg.CGDisplayPixelsHigh.argtypes = [ctypes.c_uint32]
# The target's middle, in the top-left origin events use; Cocoa placed it from the bottom left.
spot = Point(400, cg.CGDisplayPixelsHigh(cg.CGMainDisplayID()) - 300)
for kind in (1, 2):  # left down, left up
    cg.CGEventPost(0, cg.CGEventCreateMouseEvent(None, kind, spot, 0)); time.sleep(0.1)
EOF

swiftc -O target.swift -o target 2>&1 | tail -3
./target keys.log & pid=$!
sleep 4
echo "front app: $(lsappinfo info -only name "$(lsappinfo front)")"
python3 post.py
sleep 1
echo "target saw:"; cat keys.log
screencapture -x shot.png 2>&1 | tail -1
echo "screenshot bytes: $(stat -f %z shot.png 2>/dev/null || echo none)"
kill "$pid" 2>/dev/null
exit 0
