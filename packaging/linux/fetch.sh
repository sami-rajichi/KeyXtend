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

# Has wget bring the file $1 over HTTPS alone. The new wget has a word for that and another for its bar; the old one sends
# plain HTTP to a port of this PC where nobody listens.
by_wget() {
    if wget --show-progress --version >/dev/null 2>&1; then
        http_proxy=http://127.0.0.1:9 no_proxy='' \
            wget --quiet --show-progress --tries=1 --timeout="$STALL" --output-document="$1" "$ADDRESS$1"
    else
        wget --quiet --force-progress --https-enforce=hard --tries=1 --timeout="$STALL" \
            --output-document="$1" "$ADDRESS$1"
    fi
}

# Brings the file $1 into the folder $3 and stops unless its SHA-256 is $2. Every address is HTTPS, a redirect's too, and a
# download that stands still ends.
fetch() {
    say "$t_download"
    if curls; then
        curl --proto '=https' --fail --location --connect-timeout "$STALL" --speed-limit 1 --speed-time "$STALL" \
            --progress-bar --output "$3/$1" "$ADDRESS$1"
    else
        # From inside, so its bar shows no long path.
        (cd "$3" && by_wget "$1")
    fi || stop 20 "$t_no_download"
    sum=$(sha256sum <"$3/$1") || exit 1
    [ "${sum%% *}" = "$2" ] || stop 21 "$t_wrong_file"
}
