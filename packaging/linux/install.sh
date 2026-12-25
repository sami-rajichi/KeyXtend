#!/bin/sh
# Installs @product@ on a Linux PC, updates it, or removes it with --remove (ADR-0112). It is all functions and only the
# last command calls one, so half a download does nothing.
set -eu

# `cargo xtask dist linux` fills in each name between two marks, and no variable of the person's changes one. First the
# version, in Debian's form, and where its files are.
VERSION='@version@'
ADDRESS='@address@'
WEBSITE='@website@'
# The package and the folder's archive: each one's name, the SHA-256 it must have before anything opens it, its bytes, and
# the KiB of free space it needs. The copy of this script that stays in the folder has none, so it can only remove.
PACKAGE='@package_file@'
PACKAGE_SUM='@package_sum@'
PACKAGE_SIZE='@package_size@'
PACKAGE_ROOM='@package_room@'
FOLDER='@folder_file@'
FOLDER_SUM='@folder_sum@'
FOLDER_SIZE='@folder_size@'
FOLDER_ROOM='@folder_room@'
# What the PC must be: its processor, its C library, and that library's package, which tells that apt keeps this system.
CPU='@cpu@'
GLIBC='@glibc@'
LIBC='@libc@'
# The seconds apt waits for another install, a download may stand still, and a copy that runs may still hold a file.
WAIT='@wait@'
STALL='@stall@'
HOLD='@hold@'
# How often a download is tried, and the seconds between two tries.
TRIES='@tries@'
PAUSE='@pause@'
# The program, the person's folder of data, and, in their home, the program's folder and the commands'.
APP='@app@'
DATA='@data@'
ROOT='@root@'
COMMANDS='@commands@'
# In the folder: this script's copy, and what desktops read, which goes under the person's own data folder.
KEPT='@kept@'
SHARE='@share@'
ICONS='@icons@'
# The start at sign-in in the person's settings folder, and how a desktop's own page turns one off (ADR-0110).
ENTRY='@entry@'
OFF='@off@'
# The mouse rule the app's own setup writes (ADR-0100).
RULE='@rule@'

me='' mine='' work='' told='' right=''

@words@
say() { printf '%s\n' "$@"; }

# Says the rest and ends with the code $1.
stop() {
    code=$1
    shift
    told=yes
    say "$@" >&2
    exit "$code"
}

# Speaks the system's language. A text screen without a desktop cannot write Arabic; a terminal that can is asked to
# start such a line at the right.
speak() {
    lang=${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}
    lang=${lang%%[!a-z]*}
    case $lang in
    @others@) ;;
    *) lang=@first@ ;;
    esac
    [ "$lang ${TERM:-}" != 'ar linux' ] || lang=@first@
    "in_$lang"
    if [ "$lang" = ar ] && [ -t 1 ]; then
        printf '\033[?2501h'
        right=yes
    fi
}

has() { command -v "$1" >/dev/null 2>&1; }

# Stops with the code $2 unless the PC has the program $1.
need() { has "$1" || stop "$2" "$t_tool" "  $1"; }

# True when the version $1 is $2 or newer.
at_least() {
    order=0
    printf '%s\n' "$2" "$1" | sort -VC || order=$?
    [ "$order" -lt 2 ] || exit 1
    return "$order"
}

# The folder $1 when it is a whole path, else $2, as the desktops' own rule says.
whole() {
    case $1 in
    /*) say "$1" ;;
    *) say "$2" ;;
    esac
}

# Who runs it, and where everything of theirs lies. By way of sudo, the home would be another's.
places() {
    who=$(id -u)
    [ "$who" != 0 ] || [ "${SUDO_USER:-root}" = root ] || stop 16 "$t_root"
    case ${HOME:-} in
    *[[:cntrl:]]*) stop 23 "$t_home" ;;
    /*) ;;
    *) stop 23 "$t_home" ;;
    esac
    [ -d "$HOME" ] || stop 23 "$t_home"
    # The same home may be written with more slashes another day.
    HOME=$(printf '%s\n' "$HOME" | sed 's|//*|/|g; s|\(.\)/$|\1|')
    root=$HOME/$ROOT
    opt=${root%/*}
    link=$HOME/$COMMANDS/$APP
    data=$(whole "${@data_var@:-}" "$HOME/@data_home@")
    config=$(whole "${@config_var@:-}" "$HOME/@config_home@")
    start=$config/$ENTRY
    temp=$(whole "${TMPDIR:-}" /tmp)
}

# Stops on a PC that cannot run it, or that lacks what every install needs.
suits() {
    bits=$(getconf LONG_BIT 2>/dev/null) || bits=64
    cpu=$(uname -m)
    if [ "$cpu" != "$CPU" ] || [ "$bits" != 64 ]; then stop 10 "$t_cpu"; fi
    libc=$(getconf GNU_LIBC_VERSION 2>/dev/null) || libc=''
    at_least "${libc#glibc }" "$GLIBC" || stop 11 "$t_glibc"
    curls || need wget 12
    need sha256sum 14
}

# What dpkg says of the package $1: 1 where it does not know it, and more where it cannot tell.
state() { has dpkg-query && dpkg-query -W -f "\${db:Status-Status}" "$1" 2>/dev/null; }

# True when dpkg keeps this system.
keeps() { [ "$(state "$LIBC" || :)" = installed ]; }

# True when the package is here, a half-installed one too. Where dpkg keeps the system it must be able to tell.
packaged() {
    known=$(state "$APP") || [ $? = 1 ] || ! keeps || exit 1
    case $known in
    '' | not-installed | config-files) return 1 ;;
    esac
}

# True when apt keeps this system and there is a way to become its administrator.
fits() { keeps && has apt-get && { [ "$who" = 0 ] || has sudo; }; }

# The version that is here now: the package's, else the one the script kept in the person's folder names.
version() {
    if packaged; then
        dpkg-query -W -f "\${Version}" "$APP"
    elif [ -f "$root/$KEPT" ]; then
        sed -n "s/^VERSION='\(.*\)'\$/\1/p" "$root/$KEPT"
    fi
}

# Runs the rest as the administrator; sudo itself asks for the password, which may have to be typed before KeyXtend is
# there. Only when it will ask, the first time or once its pass ran out, a person reads of it. That look reads nothing, as
# the text on its way in is for the command.
admin() {
    if [ "$who" = 0 ]; then
        "$@"
        return
    fi
    has sudo || return 1
    sudo -n true </dev/null 2>/dev/null || say "$t_password" "$t_keyboard"
    sudo "$@"
}

# Prints the command $1 as an administrator has to type it: without sudo, with root's own password and paths.
typed() { if has sudo; then say "  sudo $1"; else say "  su - -c '$1'"; fi; }

# Has apt do the rest without a question, once no other install runs.
apt() { admin env DEBIAN_FRONTEND=noninteractive apt-get -qq -o "DPkg::Lock::Timeout=$WAIT" "$@" </dev/null; }

# Puts the package in for everyone; apt reads it with an account of its own, which may not look into a home. The password
# comes first, as a download would be for nothing without it.
package() {
    brought=$(mktemp -d "$temp/$APP.$me.XXXXXX") || return 1
    room "$brought" "$PACKAGE_ROOM"
    admin true || return 1
    fetch "$PACKAGE" "$PACKAGE_SUM" "$PACKAGE_SIZE" "$brought"
    chmod -R a+rX "$brought"
    say "$t_everyone"
    apt install -y "$brought/$PACKAGE"
}

@parts@
# Tells that it is in, how to take it away again ($1), and last where to start it, as this never starts it. $2 names what
# the system lacks.
tell() {
    say "$t_installed"
    [ -z "$have" ] || say "$t_updated"
    [ -z "$moved" ] || say "$t_changed"
    [ -z "$left" ] || say "$t_left" "$left"
    [ -z "$2" ] || say "$t_lacks" "$2"
    say "$t_later" "$1" "$t_open"
}

# Takes the folder's copy away once the package is in.
change() {
    [ -e "$root" ] || return 0
    list=$(shared "$root")
    # Twice, so a step that failed by chance does no harm.
    away change
    away change
    left=$(rest change)
    have='' moved=yes
}

# Takes the way that fits: the package where apt and an administrator are, else the person's own folder ($1: only that).
install() {
    begin || exit 1
    find_program
    [ -n "$FOLDER_SUM" ] || stop 3 "$t_kept" "  $WEBSITE"
    suits
    left='' moved=''
    have=$(version)
    [ -z "$have" ] || at_least "$VERSION" "$have" || stop 19 "$t_newer"
    if [ -z "${1:-}" ] && fits; then
        if package; then
            change
            tell "$(typed "apt remove $APP")" ''
            return
        fi
        ! packaged || stop 22 "$t_half"
        say "$t_refused"
        rm -rf "$brought" || :
    elif [ -z "${1:-}" ] && packaged; then
        stop 22 "$t_update" '  su -'
    fi
    folder
    again=$(printf '%s\n' "$root/$KEPT" | sed "s/'/'\\\\''/g; s/.*/'&'/")
    tell "  sh $again --remove" "$(missing)"
}

# Takes the mouse rule of the app's own setup away with the rights it gave, or says how.
unrule() {
    admin sh -s <<'END' && return
rm -f '@rule@' || exit 1
@unrule@
END
    [ ! -e "$RULE" ] || say "$t_rule" "$(typed "rm $RULE")"
}

# Removes whichever way it came in. The running copy ends last, as the password may be typed with it.
remove() {
    # A disk on the network keeps a file while it is open, so the copy in the folder is read whole and let go first.
    case $0 in
    */"$KEPT") text=$(cat "$0") && exec sh -c "$text" "$APP" --remove ;;
    esac
    begin || exit 1
    find_program
    list=$(shared "$root")
    if ! packaged && [ ! -e "$root" ]; then
        finish
        stop 18 "$t_none"
    fi
    say "$t_removing"
    [ ! -e "$RULE" ] || unrule
    if packaged; then
        apt remove -y "$APP" || ! packaged || stop 22 "$t_admin" "$(typed "apt remove $APP")"
    fi
    clear
    [ -n "$left" ] || say "$t_removed"
    [ ! -d "$data/$DATA" ] || say "$t_data" "  $data/$DATA"
    [ -z "$left" ] || stop 25 "$t_left" "$left"
}

# Reads the one word a person may give: $1 says how many came, and $2 is the first.
main() {
    trap leave EXIT
    trap 'exit 130' HUP INT TERM
    speak
    places
    case $1$2 in
    0) install ;;
    1--folder) install own ;;
    1--remove) remove ;;
    *) stop 2 "$t_usage" '  --folder' '  --remove' ;;
    esac
}

main "$#" "${1:-}"
# end
