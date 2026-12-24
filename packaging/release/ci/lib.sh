# What the release's scripts share. Each names itself in CHECK before it reads this file, and gets TAG, GH_TOKEN and
# GITHUB_REPOSITORY from its job.
# shellcheck shell=bash disable=SC2154

fail() {
    echo "::error title=$CHECK::$*" >&2
    exit 1
}

# What the jq filter $1 tells of each release of TAG, as far as this job's token sees them: drafts only with a right to
# write.
releases() {
    gh api --paginate "repos/$GITHUB_REPOSITORY/releases?per_page=100" --jq ".[] | select(.tag_name == env.TAG) | $1"
}

# Fails when TAG has a release that people can see: nothing here ever changes one.
unpublished() {
    local seen
    seen=$(releases 'select(.draft | not) | .html_url')
    [ -z "$seen" ] || fail "$TAG is published already: $seen"
}
