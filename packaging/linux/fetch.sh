# The part of `install.sh` that brings a file over HTTPS (ADR-0112), and first looks for the room it needs.

# Stops unless the folder $1 has $2 KiB free; one that does not tell counts as enough.
room() {
    free=$(df -Pk "$1" | sed -n '2s/.* \([0-9][0-9]*\)  *[0-9][0-9]*% .*/\1/p')
    [ -z "$free" ] || [ "$free" -ge "$2" ] || stop 15 "$t_space" "  $(($2 / 1024 + 1)) $t_mb"
}

# True when curl can bring a file: one from a snap may write to none of our folders.
curls() {
    case $(command -v curl || :) in
    '' | */snap/*) return 1 ;;
    esac
}

# Has wget bring what is missing of the file $1, over HTTPS alone. The new wget has a word for that and another for its
# bar; the old one sends plain HTTP to a port of this PC where nobody listens.
by_wget() {
    if wget --show-progress --version >/dev/null 2>&1; then
        http_proxy=http://127.0.0.1:9 no_proxy='' \
            wget --quiet --show-progress --continue --tries=1 --timeout="$STALL" --output-document="$1" "$ADDRESS$1"
    else
        wget --quiet --force-progress --https-enforce=hard --continue --tries=1 --timeout="$STALL" \
            --output-document="$1" "$ADDRESS$1"
    fi
}

# Brings what is missing of the file $1 into the folder $3, and is true once $2 bytes are there: the new wget ends well
# with half a file too. Every address is HTTPS, a redirect's too, and a download that stands still ends.
load() {
    if curls; then
        # It ends with 33 at a server that sends no parts: what is there goes, so the next try brings the file whole.
        curl --proto '=https' --fail --location --connect-timeout "$STALL" --speed-limit 1 --speed-time "$STALL" \
            --progress-bar --continue-at - --output "$3/$1" "$ADDRESS$1" || [ $? != 33 ] || rm -f "$3/$1"
    else
        # From inside, so its bar shows no long path.
        (cd "$3" && by_wget "$1")
    fi || :
    size=$({ wc -c <"$3/$1"; } 2>/dev/null) || size=0
    [ "$size" -ge "$2" ]
}

# True when the SHA-256 of the file $1 is $2.
ours() {
    sum=$(sha256sum <"$1") || exit 1
    [ "${sum%% *}" = "$2" ]
}

# Brings the file $1 into the folder $4 and stops unless its SHA-256 is $2; it has $3 bytes. A download that is cut goes
# on where it stopped, a few times. Parts that do not fit, as the new wget joins them from a server that began anew, go,
# and it comes whole once more.
fetch() {
    say "$t_download"
    try=1
    until load "$1" "$3" "$4"; do
        [ "$try" -lt "$TRIES" ] || stop 20 "$t_no_download"
        try=$((try + 1))
        say "$t_retry"
        sleep "$PAUSE" || :
    done
    if [ "$try" -gt 1 ] && ! ours "$4/$1" "$2"; then
        rm -f "$4/$1"
        load "$1" "$3" "$4" || stop 20 "$t_no_download"
    fi
    ours "$4/$1" "$2" || stop 21 "$t_wrong_file"
}
