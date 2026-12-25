#!/bin/bash
# Joins what the systems' machines made: join.sh <their folder> <a new folder for the page>, with the fingerprints they
# told in SUMS, so nothing is missing, changed or added on the way. The page's folder then holds the packages, the lists
# of their parts and SHA256SUMS, which is made here alone.
set -euo pipefail
export LC_ALL=C

LIST=SHA256SUMS
CHECK='release files'
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/release/ci/lib.sh
. "$here/lib.sh"
files=${1:?give the folder}
page=${2:?give the page folder}
told=$(sed '/^$/d' <<<"${SUMS:?give the fingerprints}" | sort -k 2)

want=$(sed 's/^[^ ]*  //' <<<"$told")
got=$(cd "$files" && find . ! -type d -printf '%P\n' | sort)
[ "$want" = "$got" ] || fail "other files came than were made: $(diff <(echo "$want") <(echo "$got") || true)"
(cd "$files" && sha256sum --strict --check - <<<"$told") || fail 'a file changed on the way'

mkdir "$page"
for system in "$files"/*/; do
    system=${system%/}
    for file in "$system"/packages/* "$system"/sbom/*; do
        [ ! -e "$page/${file##*/}" ] || fail "two files are named ${file##*/}"
        cp "$file" "$page/"
    done
    name=${system##*/}
    {
        echo "$name=$system/packages"
        echo "$name-sbom=$(echo "$system"/sbom/*)"
    } >>"$GITHUB_OUTPUT"
done
(cd "$page" && sha256sum -- * >"../$LIST" && mv "../$LIST" . && sha256sum --strict --check "$LIST")
{
    echo "page=$page"
    echo "kept=$files/*/kept/**"
} >>"$GITHUB_OUTPUT"
