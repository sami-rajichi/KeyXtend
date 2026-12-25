# The part of `install.sh` that lets one run work at a time and brings back what a stopped one left (ADR-0112). At every
# moment a whole copy stands in its place, or waits in the work folder until this puts it back.

# Prints when the process $1 started, by the kernel's clock; nothing once it has ended.
born() {
    { read -r facts <"/proc/$1/stat"; } 2>/dev/null || return 0
    # After the name, which may hold anything, come the state and, as the 20th word, the start.
    # shellcheck disable=SC2086
    set -- ${facts##*)}
    [ "$1" = Z ] || say "${20}"
}

# True when $1 is a run's name, which nothing else has: `run.`, its process, a dash, and when that started.
named() {
    case ${1#run.} in
    "$1" | *[!0-9-]* | *-*-* | -* | *-) return 1 ;;
    *-*) ;;
    *) return 1 ;;
    esac
}

# True while the run $1 goes on: its process and the start of that, as another one may have the number later.
runs() {
    named "$1" || return 1
    id=${1#run.}
    [ "${id#*-}" = "$(born "${id%-*}")" ]
}

# True while another run that goes on has its name in the work folder.
others() {
    for run in "$lock"/run.*; do
        [ "$run" = "$mine" ] || ! runs "${run##*/}" || return 0
    done
    return 1
}

# Ends a run that could not write into the folder $1: the nearest folder that is there is named when it takes nothing from
# this account, and else it was chance and the same command may work.
closed() {
    near=$1
    while [ ! -e "$near" ] && [ ! -L "$near" ]; do near=${near%/*} near=${near:-/}; done
    [ ! -d "$near" ] || [ ! -w "$near" ] || [ ! -x "$near" ] || exit 1
    stop 25 "$t_closed" "  $near"
}

# Tries to take the work folder, in which a file names the run that has it. An ended run gives way: this one's name goes in
# first and then it looks for others, so of two that come at once the later one always sees the other. `unmade` tells that
# there is no folder and none could be made.
turn() {
    unmade=''
    if [ ! -e "$lock" ]; then
        # It comes with its name in it, so no other run ever sees it without.
        if { mkdir -p "$opt" && mkdir "$lock.$me" && true >"$lock.$me/$me"; } 2>/dev/null; then
            mv -T "$lock.$me" "$lock" 2>/dev/null || :
        else
            unmade=yes
        fi
        rm -rf "$lock.$me"
    fi
    for run in "$lock"/run.*; do
        # A living one's name is never changed, and an ended one's only one run can change; a folder may also have none.
        if [ "$run" = "$lock/run.*" ]; then
            { true >"$mine"; } 2>/dev/null || :
        elif ! runs "${run##*/}"; then
            mv -T "$run" "$mine" 2>/dev/null || :
        fi
    done
    ! others || stop 24 "$t_busy"
    [ -e "$mine" ]
}

# Deletes each folder that a run which has ended left at $1.<run>, with anything after a dot.
ended() {
    for dir in "$1".run.*; do
        run=${dir#"$1".run.}
        run=run.${run%%.*}
        if [ -d "$dir" ] && [ ! -L "$dir" ] && named "$run" && ! runs "$run"; then rm -rf "$dir" 2>/dev/null || :; fi
    done
}

# Deletes $1. What resists, such as a file that a disk on the network keeps for a running program, goes into the work
# folder.
gone() {
    rm -rf "$1" 2>/dev/null || [ ! -e "$1" ] || {
        [ -n "$work" ] && rest=$(mktemp -d "$work/rest.XXXXXX") && mv -T "$1" "$rest"
    }
}

# Empties the work folder but for its name. What resisted waits there for a later run.
empty() {
    for item in "$work"/*; do
        case $item in
        "$mine") ;;
        "$work"/rest.*) rm -rf "$item" 2>/dev/null || : ;;
        *) gone "$item" || return 1 ;;
        esac
    done
}

# Puts the old copy back when the new one never took its place.
back() {
    [ -e "$work/old" ] && [ -e "$work/$APP" ] || return 0
    gone "$root" && mv -T "$work/old" "$root"
}

# Takes what only the old copy showed out of the menu, once the new one has its place.
tidy() {
    [ -e "$work/old" ] || return 0
    list=$(shared "$work/old") && hide "$list" "$root"
}

# Begins a run: alone, and with what a stopped one left brought to its end. Where no work folder can be made there is
# nothing to guard either, and the rest goes on without.
begin() {
    lock=$opt/.$APP
    me=run.$$-$(born "$$")
    mine=$lock/$me
    # Another run may clear the folder at that very moment, so there is a second try.
    if turn || turn; then
        work=$lock
    elif [ -z "$unmade" ]; then
        closed "$lock"
    fi
    ended "$opt/.$APP"
    ended "$temp/$APP"
    [ -z "$work" ] || { back && { tidy || :; } && { empty || :; }; }
}

# Gives the work folder back, its name last: with anything left in it, it stays that of a run that has ended. Without this
# run's name it may already be another one's.
release() {
    if [ -e "$mine" ]; then
        tidy && empty && [ "$(say "$work"/*)" = "$mine" ] && rm -f "$mine" || return 1
    fi
    rmdir "$work" 2>/dev/null
}

# Runs at every end. A new copy that never took its place leaves nothing, and the old one comes back or waits.
leave() {
    code=$?
    set +e
    trap '' HUP INT TERM
    trap - EXIT
    if [ "$code" != 0 ] && [ -z "$told" ]; then
        code=1
        say "$t_failed" >&2
    fi
    # The end may have come while it took the work folder, which then is its own only if no other run is in it. Its name
    # is looked for last, as another run may have cleared it.
    if [ -z "$work" ] && [ -n "$mine" ]; then
        if others; then rm -f "$mine"; elif [ -e "$mine" ]; then work=$lock; fi
    fi
    # A step may fail by chance, so each gets a second try.
    [ -z "$me" ] || rm -rf "$lock.$me" "$temp/$APP.$me".* || rm -rf "$lock.$me" "$temp/$APP.$me".*
    if [ -n "$work" ]; then
        if back || back; then release || release; else say "$t_aside" "  $work/old" >&2; fi
        (cd "$HOME" && rmdir -p "${ROOT%/*}") 2>/dev/null
    fi
    # The terminal shows its lines as before.
    [ -z "$right" ] || printf '\033[?2501l'
    exit "$code"
}
