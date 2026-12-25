#!/bin/bash
# Checks the one command on this Linux (ADR-0112): command.sh <folder that `dist linux` filled> [<an older one>], as root
# in a container or a chroot, as it installs packages. A person's PC never runs it. The script and its files come from
# this machine over real HTTPS, by whichever of curl and wget is here. Each file's download is cut twice on the way.
#  1. An ordinary account, whose home has a space in its name, runs the website's line. It must take the person's own
#     folder, and what it put there must start (start.sh).
#  2. It runs the line again while a copy runs, which must go on and quit by the new program.
#  3. It removes KeyXtend by the kept script under another copy, which must end. Only the person's data may be left.
#  4. Where apt keeps the system, root then takes the package's way in and out.
#  5. The line tells in one sentence that nothing came, and runs nothing, by curl and by this system's own wget: with no
#     server, no such file, one that moved, and half a script.
#  6. The account installs once more, by that wget alone.
set -euo pipefail

# The seconds a copy gets to fail in after an update.
WATCH=3
# The place of the script and its files on this machine, and a port where nobody listens.
PORT=8443
CLOSED=8444
# What the line says here when nothing came, and the seconds it waits; the texts and the table have the real ones.
FAILED='nothing came'
STALL=30
APP=keyxtend
# The folder in the home, and what lies outside it, one of each kind.
OWN=.local/opt/$APP
OUTSIDE=".local/bin/$APP data/applications/$APP.desktop data/applications/$APP-settings.desktop
    data/icons/hicolor/scalable/apps/$APP.svg"

CHECK='command check'
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/linux/ci/lib.sh
. "$here/lib.sh"
only_ci
dist=$(realpath "${1:?give the folder}")
older=$(realpath "${2:-$1}")
work=$(mktemp -d)
home="$work/a home"
script=$work/web/install.sh
ROOT=$home/$OWN
PROGRAM=$ROOT/bin/$APP
server=
trap '[ -z "$server" ] || kill "$server"; rm -rf "$work" 2>/dev/null || true' EXIT

# Starts HTTPS under a certificate made now, which only this check's curl and wget trust. It serves `$work/web`, sends
# whoever asks for `moved.sh` to the script, and ends in the middle of `half.sh`. A file for the script comes in three
# parts, as each answer that starts in its first half ends early. It takes the signal that ends it, as `account` does.
open_server() {
    openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=localhost -addext subjectAltName=DNS:localhost \
        -keyout "$work/key.pem" -out "$work/cert.pem" 2>/dev/null
    printf 'ca_certificate = %s\n' "$work/cert.pem" >"$work/wgetrc"
    env --default-signal python3 - "$work" "$PORT" >"$work/server.log" 2>&1 <<'END' &
import functools, http.server, ssl, sys
work, port = sys.argv[1:]

class Site(http.server.SimpleHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/moved.sh":
            page = b"<html>The script moved.</html>"
            self.send_response(301)
            self.send_header("Location", "/install.sh")
        elif self.path == "/half.sh":
            page = open(work + "/web/install.sh", "rb").read()
            self.send_response(200)
        elif self.path.startswith("/files/"):
            page = open(work + "/web" + self.path, "rb").read()
            size, start = len(page), int(self.headers.get("Range", "bytes=0-")[6:-1])
            self.send_response(206 if start else 200)
            if start:
                self.send_header("Content-Range", f"bytes {start}-{size - 1}/{size}")
            page = page[start:]
        else:
            return super().do_GET()
        self.send_header("Content-Length", str(len(page)))
        self.end_headers()
        cut = self.path == "/half.sh" or self.path.startswith("/files/") and start <= size // 2
        self.wfile.write(page[: len(page) // 2] if cut else page)
        self.close_connection = True

handler = functools.partial(Site, directory=work + "/web")
server = http.server.ThreadingHTTPServer(("localhost", int(port)), handler)
tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
tls.load_cert_chain(work + "/cert.pem", work + "/key.pem")
server.socket = tls.wrap_socket(server.socket, server_side=True)
server.serve_forever()
END
    server=$!
    within "$WAIT" answers || fail "no server: $(cat "$work/server.log")"
}
answers() { (exec 3<>"/dev/tcp/localhost/$PORT") 2>/dev/null; }

# Serves the folder $1 from now on, and its script, pointed to this machine.
serve() {
    mkdir -p "$work/web"
    ln -sfn "$1" "$work/web/files"
    sed "s|^ADDRESS=.*|ADDRESS='https://localhost:$PORT/files/'|" "$1/install.sh" >"$script"
    grep -q "^ADDRESS='https://localhost:$PORT/files/'$" "$script" || fail 'the script has no address line'
}

# The version line of a script, and a check that the kept copy is of the version served now.
version() { grep '^VERSION=' "$1"; }
came() { [ "$(version "$ROOT/install.sh")" = "$(version "$script")" ] || fail 'another version came'; }

# Fails unless the last file came in its three parts, none of them twice.
in_parts() {
    local codes
    codes=$(sed -n 's|.*"GET /files/.*" \(20[06]\) -$|\1|p' "$work/server.log" | tail -n 3 | tr '\n' ' ')
    [ "$codes" = '200 206 206 ' ] || fail "the file did not go on where it was cut: $codes"
}

# The website's own line from the project's table, for the script at the address $1.
line() {
    sed -n "s/^command = '''\(.*\)'''$/\1/p" "$here/../../../Cargo.toml" |
        sed "s|{script}|$1|g; s|{stall}|$STALL|g; s|{app}|$APP|g; s|{failed}|$FAILED|"
}

# Pastes that line into a shell, for the account, or as root for the package's way, with the word $2 after it, if any.
paste() {
    local as=$1 from
    from=$(line "https://localhost:$PORT/install.sh")
    [ -n "$from" ] || fail 'the table has no line'
    "$as" env CURL_CA_BUNDLE="$work/cert.pem" WGETRC="$work/wgetrc" WGET2RC="$work/wgetrc" bash -c "$from ${2:-}"
}
root() { "$@"; }
by_wget() { account env PATH="$work/bin" "$@"; }

# Fails unless the line says that nothing came, and only that, for each address that brings no script, with the programs
# in the folder $1.
refuses() {
    local from said
    for from in "$CLOSED/install.sh" "$PORT/none.sh" "$PORT/moved.sh" "$PORT/half.sh"; do
        said=$(account env CURL_CA_BUNDLE="$work/cert.pem" WGETRC="$work/wgetrc" WGET2RC="$work/wgetrc" \
            PATH="$1" bash -c "$(line "https://localhost:$from")" 2>&1) && fail "$from ran something: $said"
        [ "$said" = "$FAILED" ] || fail "for $from it said: $said"
    done
}

# Every file, folder and link of the account's home, but its data and what other programs keep there.
listed() { (cd "$home" && find . -path ./data/KeyXtend -prune -o -path ./run -prune -o -print | sort); }

refresh
install python3 openssl
# What every desktop of the system has of the script's and this check's needs, but its bare image lacks; Arch has it all.
case $ID in
debian | ubuntu) install wget xz-utils ;;
fedora) install util-linux findutils tar xz ;;
esac
new_home
listed >"$work/before"
serve "$older"
open_server
paste account
came
in_parts
for place in $OUTSIDE; do
    [ -e "$home/$place" ] || fail "nothing at $place"
done
[ ! -e "/opt/$APP" ] || fail 'the person got the package'
# The start check runs as another folder's owner, who must be able to look through this one.
bash "$here/start.sh" "$ROOT"

leave_running
[ -e "$home/.config/autostart/$APP.desktop" ] || fail 'the first start added no start at sign-in'
# Each copy's program, a worker's too, reads as deleted once the update took its file.
copy=$(copies | sed 's/$/ (deleted)/')
serve "$dist"
paste account
came
same "$copy" 'the update'
account timeout "$WAIT" "$PROGRAM" --quit || fail 'the old copy did not take Quit'
within "$WAIT" none || fail "still running after Quit: $(copies)"
echo "an old copy went on and quit: $copy"

leave_running
account sh "$ROOT/install.sh" --remove
within "$WAIT" none || fail "still running after the removal: $(copies)"
[ -d "$home/data/KeyXtend" ] || fail "the person's data are gone"
listed >"$work/after"
left=$(comm -13 "$work/before" "$work/after")
[ -z "$(grep -i "$APP" <<<"$left")" ] || fail "left behind:"$'\n'"$left"
echo "left by the desktop's own programs, not by it: $(cut -d/ -f1-3 <<<"${left:-nothing}" | sort -u)"

case $ID in
debian | ubuntu)
    paste root
    [ -x "/opt/$APP/bin/$APP" ] || fail 'root did not get the package'
    paste root --remove
    [ ! -e "/opt/$APP" ] || fail 'the package is still here'
    ;;
esac
install curl wget
refuses "$PATH"
mkdir "$work/bin"
ln -s /usr/bin/* "$work/bin/"
rm "$work/bin/curl"
refuses "$work/bin"
paste by_wget
came
in_parts
account sh "$ROOT/install.sh" --remove
echo "the line runs nothing but a whole script, by $(curl -V | head -n 1) and by $(wget -V | head -n 1)"
echo "$PRETTY_NAME: the command installs, updates and removes"
