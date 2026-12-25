#!/bin/bash
# Checks the `.deb` on this Debian or Ubuntu (ADR-0112): deb.sh <package, or its folder> [<older package>], as root in a
# container or a chroot, as it installs and removes packages. A person's PC never runs it.
#  1. It installs the older package (without one, the same files under an older version) and only what that asks for.
#  2. It looks at each part's place and for a missing library, and starts the installed program with start.sh.
#  3. It updates to the package while a copy runs, which must go on, open its Settings for the new version and quit.
#  4. It removes the package under another copy, which must end, and every file that was not there before must be gone.
set -euo pipefail

# The seconds a copy gets to fail in after an update or a command.
WATCH=3
# The package's name, its own folder and what lies outside it, one of each kind.
APP=keyxtend
ROOT=/opt/keyxtend
PROGRAM=$APP
OUTSIDE="/usr/bin/$APP /usr/share/applications/$APP.desktop /usr/share/applications/$APP-settings.desktop
    /usr/share/icons/hicolor/scalable/apps/$APP.svg /usr/lib/udev/rules.d/70-$APP-input.rules
    /etc/xdg/autostart/$APP.desktop /usr/share/doc/$APP/copyright /usr/share/metainfo/*.KeyXtend.metainfo.xml"

CHECK='package check'
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/linux/ci/lib.sh
. "$here/lib.sh"
only_ci
deb=$(realpath "${1:?give the package}")
[ ! -d "$deb" ] || deb=$(echo "$deb"/*.deb)
older=${2:+$(realpath "$2")}
work=$(mktemp -d)
home=$work/home
trap 'rm -rf "$work" 2>/dev/null || true' EXIT

# Packs the package $1 again under a version that sorts just before its own, without pressing it, as it goes at once.
earlier() {
    dpkg-deb --raw-extract "$1" "$work/tree"
    sed -i 's/^Version: .*/&~0/' "$work/tree/DEBIAN/control"
    dpkg-deb --root-owner-group -Znone --build "$work/tree" "$work/older.deb" >/dev/null
    rm -rf "$work/tree"
    older=$work/older.deb
}

# Every file, folder and link of this system, but the package manager's records, caches, logs and what a start clears.
listed() {
    find / -xdev \( -path /proc -o -path /sys -o -path /dev -o -path /run -o -path /tmp -o -path "$work" \
        -o -path /var/cache -o -path /var/log -o -path /var/lib/apt -o -path /var/lib/dpkg \) -prune \
        -o -printf '%p\n' | sort
}

# What the installed packages hold, by the names a system whose /lib is a link gives them.
owned() { cat /var/lib/dpkg/info/*.list | sed -E 's#^/(bin|sbin|lib[^/]*)/#/usr/\1/#' | sort -u; }

[ -n "$older" ] || earlier "$deb"
dpkg --compare-versions "$(dpkg-deb -f "$older" Version)" lt "$(dpkg-deb -f "$deb" Version)" ||
    fail 'the older package is not older'
refresh
listed >"$work/before"

install "$older"
for place in $OUTSIDE; do
    [ -e "$place" ] || fail "nothing at $place"
done
[ -z "$(dpkg --verify "$APP")" ] || fail "files differ from the package's: $(dpkg --verify "$APP")"
lacks=$(missing "$ROOT")
[ -z "$lacks" ] || fail "the package asks for too little:"$'\n'"$lacks"
bash "$here/start.sh" "$ROOT"

new_home
leave_running
# Each copy's program, a worker's too, reads as deleted once the update took its file.
copy=$(copies | sed 's/$/ (deleted)/')
install "$deb"
[ "$(dpkg-query -W -f '${Version}' "$APP")" = "$(dpkg-deb -f "$deb" Version)" ] || fail 'the update did not count'
same "$copy" 'the update'
account timeout "$WAIT" "$APP" --settings || fail 'the old copy did not hear the new version'
same "$copy" 'the new version asked for Settings'
account timeout "$WAIT" "$APP" --quit || fail 'the old copy did not take Quit'
within "$WAIT" none || fail "still running after Quit: $(copies)"
echo "an old copy went on, opened its Settings and quit: $copy"

new_home
leave_running
apt-get -qy remove "$APP"
within "$WAIT" none || fail "still running after the removal: $(copies)"
listed >"$work/after"
left=$(comm -13 "$work/before" "$work/after" | comm -23 - <(owned))
[ -z "$(grep -i "$APP" <<<"$left")" ] || fail "left behind:"$'\n'"$left"
[ -z "$(comm -23 "$work/before" "$work/after")" ] || fail "gone too: $(comm -23 "$work/before" "$work/after")"
echo "left by the packages it brought, not by it: ${left:-nothing}"
apt-get -qy purge "$APP"
[ -z "$(ls /var/lib/dpkg/info/"$APP".* 2>/dev/null)" ] || fail 'the purge left a record'
echo "$PRETTY_NAME: it installs, starts, updates and goes"
