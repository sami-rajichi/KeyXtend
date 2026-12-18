#!/bin/bash
# The live test on a Mac (P15): starts a plain target app and the real keyboard, clicks the keys in English, French and
# Arabic, and checks what arrived. Usage: run.sh <folder of the built app> <folder for its logs and pictures>
set -u
here=$(cd "$(dirname "$0")" && pwd)
app=$(cd "$1" && pwd)
mkdir -p "$2" && out=$(cd "$2" && pwd)
cd "$out" || exit 1
for tool in target drive sources wheel; do
    swiftc -O "$here/$tool.swift" -o "$out/$tool" || exit 1
done
"$out/sources" com.apple.keylayout.ABC com.apple.keylayout.French com.apple.keylayout.Arabic
"$out/target" "$out/target.log" &
target=$!
sleep 3
"$out/wheel" $target "$out/target.log"
# The probe's own window may take the front for a moment, so only what comes after it counts.
: > "$out/target.log"
# The keyboard runs as P14 will pack it, an agent app: macOS gives the front to a bare program as it starts.
pack="$out/KeyXtend.app/Contents"
mkdir -p "$pack/MacOS" && cp "$app/keyxtend" "$pack/MacOS/" && cp "$here/Info.plist" "$pack/"
app="$pack/MacOS"
# macOS drops DYLD_ variables it hands its own programs, so the keyboard gets Qt's folder straight from this shell.
DYLD_FRAMEWORK_PATH="$FRAMEWORKS" "$app/keyxtend" > "$out/keyxtend.txt" 2>&1 &
keyboard=$!
trap 'kill $keyboard $target 2>/dev/null' EXIT
sleep 12
screencapture -x "$out/start.png"
kill -0 $keyboard || { echo "the keyboard stopped"; cat "$out/keyxtend.txt"; exit 1; }
"$out/drive" $keyboard $target "$out/target.log" windows names pass sweep sweep:Shift press:Shortcuts "$here/en.txt" \
    press:Shortcuts "$here/scroll.txt" press:Language sweep press:Langue sweep press:اللغة "press:Clipboard history" names
code=$?
screencapture -x "$out/end.png"
# Quits through the running copy's socket, as a later copy does, so each module logs its counts as it stops.
alive() { local s; s=$(ps -p "$1" -o stat= 2>/dev/null); [ -n "$s" ] && [ "${s#Z}" = "$s" ]; }
DYLD_FRAMEWORK_PATH="$FRAMEWORKS" "$app/keyxtend" --quit >> "$out/keyxtend.txt" 2>&1
for _ in $(seq 20); do alive $keyboard || break; sleep 0.5; done
if alive $keyboard; then echo "FAIL the keyboard quits when asked"; code=1; else echo "PASS the keyboard quits when asked"; fi
echo "-- what the keyboard said"; tail -40 "$out/keyxtend.txt"
logs="$HOME/Library/Application Support/KeyXtend/logs"
ls "$logs"; tail -60 "$logs/keyxtend.log" | cut -c1-240
echo "-- before each lost focus"; grep -a -B6 "^app off\|^focus off" "$out/target.log"
echo "-- the target's last lines"; tail -20 "$out/target.log"
exit $code
