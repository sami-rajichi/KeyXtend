#!/bin/bash
# Checks that the stage starts on this Linux (ADR-0112): start.sh <stage folder>, as root in a container or a chroot, as
# it installs packages. A person's PC never runs it.
#  1. It installs what a desktop here has and what KeyXtend asks for beside it, and no more.
#  2. It looks at every staged program and library for a missing library or version.
#  3. It starts the program on an unseen screen, waits for the keyboard's window, watches that both stay, ends it with
#     --quit and looks for a fault in its log, which it shows.
set -euo pipefail

# The seconds the program and its window must then stay, as what differs between distributions (the tray, sound, the
# session bus) may fail late.
WATCH=10
# The program, which a test holds to the stage's table.
APP=bin/keyxtend
# What the log says of a module that did not start, as the app then goes on without it; a kernel test holds it to this.
FAILED='module failed'

CHECK='start check'
# shellcheck source=packaging/linux/ci/lib.sh
. "$(dirname "$0")/lib.sh"
root=$(cd "$(dirname "$0")/../../.." && pwd)
stage=$(cd "${1:?give the stage folder}" && pwd)

# The one list of packages per distribution, by its ID in /etc/os-release. `desktop`: its GNOME, which has the least of
# what Qt needs. `beside`: the one package GNOME lacks there and KDE has, if any. `tools`: this check's own, installed
# last, as they bring libraries too. Debian and Ubuntu install what the `.deb` will ask for: the stage's own table of
# packages.
lists() {
    case $1 in
    debian | ubuntu)
        desktop=$(named | cut -d' ' -f2 | sort -u)
        beside=
        tools='xvfb xauth x11-utils dbus'
        ;;
    fedora)
        desktop=gnome-shell
        beside=libxkbcommon-x11
        tools='xorg-x11-server-Xvfb xwininfo dbus-daemon'
        ;;
    arch)
        desktop=gnome-shell
        beside=
        tools='xorg-server-xvfb xorg-xwininfo dbus'
        ;;
    *) fail "no list of packages for $1" ;;
    esac
}

# Each library of the stage's table with the first of its packages that this Debian or Ubuntu has.
named() {
    local lib names name found
    while read -r lib names; do
        found=
        for name in $names; do
            [ -n "$found" ] || [ "$(apt-cache show "$name" 2>/dev/null | grep -c '^Package:')" = 0 ] || found=$name
        done
        [ -n "$found" ] || fail "no package here brings $lib: $names"
        echo "$lib $found"
    done < <(awk -F'"' '
        /^\[/ { on = ($0 == "[workspace.metadata.stage.linux.system]") }
        on && /^"/ { line = $2; for (i = 4; i < NF; i += 2) line = line " " $i; print line }
    ' "$root/Cargo.toml")
}

# Fails when a package of the stage's table does not hold the library it is named for.
holds() {
    local lib name
    while read -r lib name; do
        dpkg -L "$name" | grep "/$lib\$" >/dev/null || fail "$name does not hold $lib"
    done < <(named)
}

# The title of the keyboard's window in the app's own English texts, as an unseen screen has the US layout.
title() {
    local texts=$root/crates/kx-ui/i18n/en.ftl name
    name=$(sed -n 's/^-app = //p' "$texts")
    sed -n "s/^ *\.keyboard = { -app }/$name/p" "$texts"
}

# True once the window titled $1 shows; the program has smaller windows too, which do not count.
shown() { xwininfo -name "$1" 2>/dev/null | grep 'Map State: IsViewable' >/dev/null; }

# True once the process $1 has ended.
gone() { ! kill -0 "$1" 2>/dev/null; }

# The program's log, which never holds what a person types; its folder is the only one of that name in the new home.
log() { cat "$XDG_DATA_HOME"/*/logs/*; }

# Ends the program $1 when a failed check left it running, and shows its log, on a pass too.
leave() {
    gone "$1" || kill -KILL "$1" || true
    echo "the program's log:"
    log || true
}

# Starts the program, waits for its window, watches both and ends it; run as an ordinary account on a screen and a
# session bus of their own.
start() {
    local pid name said
    name=$(title)
    [ -n "$name" ] || fail 'the texts name no keyboard window'
    "$stage/$APP" &
    pid=$!
    # shellcheck disable=SC2064 # the program's number now, as `pid` ends with this function
    trap "leave $pid" EXIT
    within "$WAIT" eval 'shown "$name" || gone "$pid"' || fail "no window '$name' after $WAIT s"
    ! gone "$pid" || fail 'the program ended before its window showed'
    ! within "$WATCH" gone "$pid" || fail "the program ended by itself within $WATCH s of its window"
    shown "$name" || fail "the window '$name' went away within $WATCH s"
    "$stage/$APP" --quit || fail '--quit failed'
    within "$WAIT" gone "$pid" || fail "still running $WAIT s after --quit"
    wait "$pid" || fail 'the program ended with an error'
    said=$(log) || fail 'the program kept no log'
    ! grep -E "^[^ ]+ +ERROR |$FAILED" <<<"$said" || fail 'its log tells of a fault'
}

if [ "${2:-}" = as-account ]; then
    start
    exit
fi

# After the part above, as that one runs in the unseen session, which keeps no variable of GitHub's.
only_ci
refresh
lists "$ID"
# shellcheck disable=SC2086 # the lists are words
install $desktop
case $ID in
debian | ubuntu) holds ;;
*)
    echo "$PRETTY_NAME: GNOME alone lacks:"
    missing "$stage" | sed 's/.*: //' | sort -u
    [ -z "$beside" ] || install "$beside"
    ;;
esac
lacks=$(missing "$stage")
[ -z "$lacks" ] || fail "missing on $PRETTY_NAME:"$'\n'"$lacks"
echo "$PRETTY_NAME: no library is missing"

# shellcheck disable=SC2086
install $tools
home=$(mktemp -d)
# A desktop service may hold the folder a moment longer; the container goes anyway, so that never fails the check.
trap 'rm -rf "$home" 2>/dev/null || true' EXIT
mkdir -m 700 "$home/run"
chown -R "$ACCOUNT" "$home"
runuser -u "$ACCOUNT" -- env -i PATH="$PATH" LC_ALL=C.UTF-8 HOME="$home" XDG_DATA_HOME="$home/data" \
    XDG_RUNTIME_DIR="$home/run" \
    xvfb-run -a -s "$SCREEN" dbus-run-session -- bash "$0" "$stage" as-account
echo "$PRETTY_NAME: it starts, shows the keyboard and quits"
