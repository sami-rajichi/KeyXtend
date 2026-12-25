#!/bin/bash
# Makes the draft of a release: draft.sh <the page's folder>, with TAG, NOTES, whose first line is the title, and a
# token that may write. It replaces an older draft of the tag, but never touches a release that people can see.
set -euo pipefail
export LC_ALL=C

LIST=SHA256SUMS
CHECK='release draft'
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/release/ci/lib.sh
. "$here/lib.sh"
page=${1:?give the page folder}
title=$(head -n 1 <<<"${NOTES:?give the notes}")

# A tag that moved while the files were made would put them beside another source. GitHub finds a tag with a message of its
# own only under its full name.
commit=$(git rev-parse 'HEAD^{commit}')
now=$(gh api "repos/$GITHUB_REPOSITORY/commits/refs/tags/$TAG" --jq .sha)
[ "$now" = "$commit" ] || fail "$TAG moved from $commit to $now"
# Each file needs this workflow's own proof for this very tag and commit; the job before signed them.
for file in "$page"/*; do
    gh attestation verify "$file" --repo "$GITHUB_REPOSITORY" \
        --signer-workflow "$GITHUB_REPOSITORY/.github/workflows/release.yml" \
        --source-ref "refs/tags/$TAG" --source-digest "$commit" || fail "${file##*/} has no proof of origin"
done
# Deletes the draft $1. It is asked again right before, as a person may have published it since; GitHub takes no condition
# with a deletion.
drop() {
    local still
    still=$(gh api "repos/$GITHUB_REPOSITORY/releases/$1" --jq .draft)
    [ "$still" = true ] || fail "the release $1 is no draft any more"
    gh api -X DELETE "repos/$GITHUB_REPOSITORY/releases/$1"
}

unpublished
drafts=$(releases 'select(.draft) | .id')
for old in $drafts; do
    drop "$old"
    echo "the older draft $old went"
done

tail -n +2 <<<"$NOTES" | sed '1{/^$/d}' |
    gh release create "$TAG" "$page"/* --repo "$GITHUB_REPOSITORY" --draft --verify-tag \
        --title "${title#\# }" --notes-file - >/dev/null
# Its number names it from here on, as a draft's address may change. None before it is left, so it is the only one.
id=$(releases 'select(.draft) | .id')
[[ $id =~ ^[0-9]+$ ]] || fail "$TAG has not one draft but these: ${id:-none}"
made() { gh api "repos/$GITHUB_REPOSITORY/releases/$id" --jq "$1"; }

# GitHub tells the fingerprint of each file it took. A draft that holds anything else looks good to a person, so it goes.
want=$(cat "$page/$LIST" <(cd "$page" && sha256sum "$LIST") | sort)
got=$(made '.assets[] | "\(.digest)  \(.name)"' | sed 's/^sha256://' | sort)
if [ "$want" != "$got" ]; then
    diff <(echo "$want") <(echo "$got") >&2 || true
    drop "$id"
    fail "the draft held other files, so it was deleted"
fi
address=$(made .html_url)
echo "The draft of $TAG waits for a person: $address" | tee -a "$GITHUB_STEP_SUMMARY"
