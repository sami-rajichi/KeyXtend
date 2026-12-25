# What the checks of this folder share. A check names itself in CHECK before it reads this file; one that runs a copy
# also gives `home`, the account's own folder, ROOT, whose programs count as copies, and PROGRAM, which starts one.
# shellcheck shell=bash disable=SC2034,SC2153,SC2154

# The seconds a copy may take to start or to end, as a container draws without a graphics card.
WAIT=60
# The unseen screen, and the ordinary account that runs the copy, which every Linux has.
SCREEN='-screen 0 1920x1080x24'
ACCOUNT=nobody

# Its names are taken from here on: NAME, VERSION and ID among them.
# shellcheck source=/dev/null
. /etc/os-release

fail() {
    echo "$CHECK: $*" >&2
    exit 1
}

# Stops anywhere but on GitHub's machines, which are thrown away, as a check that calls this changes the system it runs on.
only_ci() {
    [ "${GITHUB_ACTIONS:-}" = true ] ||
        fail 'it changes the system it runs on; in a container of your own, set GITHUB_ACTIONS=true'
}

# Brings the lists of packages up to date. Arch has only its newest state, so it updates whole, its signing keys first,
# as its image comes without a key ring of its own and may be older than a key.
refresh() {
    case $ID in
    debian | ubuntu) apt-get -q update ;;
    fedora) dnf -q makecache ;;
    arch)
        pacman-key --init
        pacman-key --populate
        pacman -Sy --noconfirm --noprogressbar archlinux-keyring
        pacman -Su --noconfirm --noprogressbar
        ;;
    *) fail "no package manager known for $ID" ;;
    esac
}

# Installs these packages, without those they only recommend.
install() {
    case $ID in
    debian | ubuntu) DEBIAN_FRONTEND=noninteractive apt-get -qy install --no-install-recommends "$@" ;;
    fedora) dnf -qy install --setopt=install_weak_deps=False "$@" ;;
    arch) pacman -S --needed --noconfirm --noprogressbar "$@" ;;
    esac
}

# What the programs and libraries in the folder $1 lack here, one a line: a library, or a version of one. A weak version
# is none, as the loader goes on without it. X11's helper libraries name no folder to look in: Qt's files, which name
# them all, bring them from beside themselves, so those files answer for them.
missing() {
    local file said seen=0
    while IFS= read -r -d '' file; do
        case ${file#"$1"/} in lib/libxcb-*) continue ;; esac
        [ "$(od -An -N4 -tx1 "$file" | tr -d ' ')" = 7f454c46 ] || continue
        seen=$((seen + 1))
        said=$(ldd "$file" 2>&1) || said="not found: ldd cannot read it: $said"
        sed -n "/weak version/d; s|^\s*\(.*not found.*\)|${file#"$1"/}: \1|p" <<<"$said"
    done < <(find "$1" -type f -print0)
    [ "$seen" -gt 0 ] || fail "no program or library in $1"
}

# Waits until the command after the seconds $1 succeeds; fails when they are over.
within() {
    local end=$((SECONDS + $1))
    shift
    until "$@"; do
        [ "$SECONDS" -lt "$end" ] || return 1
        sleep 0.2
    done
}

# The program's processes still there, each by its id and the program it runs.
copies() {
    local link program
    for link in /proc/[0-9]*/exe; do
        program=$(readlink "$link" 2>/dev/null) || continue
        case $program in "$ROOT"/*) echo "${link//[^0-9]/} $program" ;; esac
    done
}

# True once the copy tells its log that it started, and once no copy is left.
started() { grep -rqs 'KeyXtend started' "$home/data"; }
none() { [ -z "$(copies)" ]; }

# Makes the account's folder anew.
new_home() {
    rm -rf "$home"
    mkdir -p "$home/run"
    chmod 755 "$(dirname "$home")"
    chmod 700 "$home/run"
    chown -R "$ACCOUNT" "$home"
}

# Runs a command as the ordinary account in that folder. It ignores no signal, as in a person's session, whatever
# started the check.
account() {
    runuser -u "$ACCOUNT" -- env -i --default-signal PATH="$PATH" LC_ALL=C.UTF-8 HOME="$home" \
        XDG_DATA_HOME="$home/data" XDG_RUNTIME_DIR="$home/run" "$@"
}

# Starts the program on a screen and a session bus of its own, and leaves it running. A check of a copy that root cannot
# see would pass without looking.
leave_running() {
    rm -rf "$home/data/KeyXtend"
    account xvfb-run -a -s "$SCREEN" dbus-run-session -- "$PROGRAM" >"$work/copy.log" 2>&1 &
    within "$WAIT" started || fail "no copy started: $(cat "$work/copy.log")"
    [ -n "$(copies)" ] || fail "root cannot see the copy that $ACCOUNT runs: a container needs SYS_PTRACE"
}

# Fails when the copies are no longer the ones $1, some seconds after $2.
same() {
    sleep "$WATCH"
    [ "$(copies)" = "$1" ] || fail "after $2 the copies are no longer '$1' but '$(copies)'"
}
