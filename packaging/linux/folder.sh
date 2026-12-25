# The part of `install.sh` for the person's own folder (ADR-0112): the program's folder, the menu, the command, and the
# start at sign-in. It never needs an administrator.

# The files that desktops read in the copy at $1, by their paths under its share folder. A half-removed one may have none.
shared() { [ ! -d "$1/$SHARE" ] || (cd "$1/$SHARE" && find . -type f); }

# The text $1 as a menu entry holds it, and the program $1 as an entry's command names it: as `written.rs` writes both.
value() { printf '%s\n' "$1" | sed 's/\\/\\\\/g'; }
quoted() { printf '%s\n' "$1" | sed 's/["`$\\]/\\&/g; s/%/%%/g; s/\\/\\\\/g'; }

# Finds the program by the path the system shows for it, whatever links lead there; its folder need not be there yet.
# `tried` and `called` are how a menu entry names it.
find_program() {
    real=$(cd "$opt" 2>/dev/null && pwd -P) || real=$(cd "$HOME" && pwd -P)/${ROOT%/*}
    program=$real/$APP/@bin@/$APP
    tried=TryExec=$(value "$program")
    called=$(quoted "$program")
}

# Writes the menu entry $1 with the program's whole path, which every desktop finds, and hides once it is gone.
entry() {
    while IFS= read -r line; do
        case $line in
        "Exec=$APP"*) printf '%s\nExec="%s"%s\n' "$tried" "$called" "${line#"Exec=$APP"}" ;;
        *) printf '%s\n' "$line" ;;
        esac
    done <"$1"
}

# Makes the folder $1 if it is missing, and ends the run when nothing can be put into it.
ready() { { mkdir -p "$1" && [ -w "$1" ]; } 2>/dev/null || closed "$1"; }

# Takes away what lies at $1, a menu file's place, as another account's file takes no text from this one. The run ends when
# it stays and is no file to write into.
vacate() {
    rm -f "$1" 2>/dev/null || [ ! -e "$1" ] || { [ -f "$1" ] && [ -w "$1" ]; } || stop 25 "$t_taken" "  $1"
}

# Shows the copy at $1 in the applications menu, and makes the program a command unless one has that name already.
show() {
    list=$(shared "$1")
    while IFS= read -r file; do
        file=${file#./}
        ready "$data/${file%/*}"
        vacate "$data/$file"
        case $file in
        *.desktop) entry "$1/$SHARE/$file" >"$data/$file" ;;
        *) cp "$1/$SHARE/$file" "$data/$file" ;;
        esac
    done <<END
$list
END
    ready "$data/$ICONS"
    touch "$data/$ICONS"
    if [ ! -e "$link" ] && [ ! -L "$link" ]; then
        ready "${link%/*}"
        ln -s "$root/@bin@/$APP" "$link"
    fi
}

# Takes the files $1 out of the menu, but not one that the copy at $2, if any, has too; false when one stays.
hide() {
    kept=''
    while IFS= read -r file; do
        [ -n "$file" ] || continue
        [ -z "${2:-}" ] || [ ! -e "$2/$SHARE/$file" ] || continue
        rm -f "$data/$file" 2>/dev/null || kept=yes
        (cd "$data" && rmdir -p "${file%/*}") 2>/dev/null || :
    done <<END
$1
END
    [ -z "$kept" ]
}

# Puts the new copy in the old one's place, once both are on the disk whole. The old files are deleted where they lie, so
# a copy that still runs goes on, and the next start knows a stuck one by its path.
swap() {
    if [ -e "$root" ]; then
        # A second name for each file, or a copy on a disk that has no such names.
        if ! cp -al "$root" "$work/half" 2>/dev/null; then
            rm -rf "$work/half"
            cp -a "$root" "$work/half"
        fi
        mv -T "$work/half" "$work/old"
    fi
    sync -f "$work"
    gone "$root"
    mv -T "$work/$APP" "$root"
}

# Puts KeyXtend into the person's own folder.
folder() {
    [ "$who" != 0 ] || stop 16 "$t_root"
    ! packaged || stop 17 "$t_packaged"
    need tar 13
    need xz 13
    if [ -z "$work" ]; then
        room "$HOME" "$FOLDER_ROOM"
        closed "$opt"
    fi
    empty
    room "$work" "$FOLDER_ROOM"
    fetch "$FOLDER" "$FOLDER_SUM" "$FOLDER_SIZE" "$work"
    say "$t_own"
    # From inside, as `tar` reads a backslash or a colon in a path its own way. Each file takes today's time, or it
    # would warn about all of them on a PC whose clock is behind.
    (cd "$work" && tar -xmJf "$FOLDER")
    swap
    show "$root"
    sync -f "$root" "$data"
}

# The libraries this system lacks, each by its name without the version, as most systems name its package.
missing() {
    for file in "$root/@bin@/$APP"* "$root/@plugins@"/*/*.so; do
        LC_ALL=C ldd "$file" 2>/dev/null || :
    done | sed -n 's/^[[:space:]]*\([^ ]*\)\.so[^ ]* => not found$/  \1/p' | sort -u
}

# True while the command is the folder's.
linked() {
    case $(readlink "$link" || :) in
    "$root/@bin@/$APP" | "$program") ;;
    *) return 1 ;;
    esac
}

# True while the start at sign-in is the folder's. On a change to the package ($1) one that is turned off counts as the
# person's, as it turns the package's off too.
starts() {
    grep -Fqx "$tried" "$start" 2>/dev/null || return 1
    [ -n "$1" ] || return 0
    off=0
    grep -Eq "$OFF" "$start" || off=$?
    [ "$off" = 1 ]
}

# Takes the folder's copy away but the person's data, each step by itself. A copy that runs goes on, and `rest` names what
# stays, so the tools' own lines are left out.
away() {
    hide "$list" || :
    ! linked || rm -f "$link" || :
    ! starts "$1" || rm -f "$start" || :
    gone "$root" || :
    [ -z "$work" ] || empty || :
    # The folders in the home that are empty now go too.
    rmdir "$data" || :
    (cd "$HOME" && rmdir -p "${ROOT%/*}" "$COMMANDS") || :
} 2>/dev/null

# Prints the path of each thing that is still there of it, one a line; for a removal ($1 is empty) also of what the work
# folder still holds.
rest() {
    while IFS= read -r file; do
        [ -z "$file" ] || [ ! -e "$data/$file" ] || say "  $data/${file#./}"
    done <<END
$list
END
    ! linked || say "  $link"
    ! starts "$1" || say "  $start"
    [ ! -e "$root" ] || say "  $root"
    [ -n "$1" ] || [ -z "$work" ] || for item in "$work"/rest.*; do
        [ ! -e "$item" ] || say "  $item"
    done
}

# Ends the copies that run from the folder, or from what was left of an older one.
finish() {
    ends '' "$real/$APP" "$real/.$APP"
}

# Takes the folder's copy away for good with the copies that run, and again while one of them holds a file. Each step
# comes twice at least, so one that failed by chance does no harm.
clear() {
    tries=$HOLD
    away ''
    finish
    while :; do
        away ''
        finish
        left=$(rest '')
        if [ -z "$left" ] || [ "$tries" = 0 ]; then return; fi
        tries=$((tries - 1))
        sleep 1 || :
    done
}

@ends@
