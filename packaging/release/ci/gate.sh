#!/bin/bash
# Lets a release start only from a commit that `main` holds and whose own CI run passed: gate.sh, in a checkout with
# every branch, with TAG and a token that may read.
set -euo pipefail

CHECK='release gate'
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=packaging/release/ci/lib.sh
. "$here/lib.sh"
commit=$(git rev-parse 'HEAD^{commit}')

git merge-base --is-ancestor "$commit" origin/main || fail "$TAG is at $commit, which is not on main"
# The run of the push that brought the commit to main, not the weekly one, which leaves most checks out.
runs="repos/$GITHUB_REPOSITORY/actions/workflows/ci.yml/runs?branch=main&event=push&head_sha=$commit"
state=$(gh api "$runs" --jq '.workflow_runs[0] | "\(.status) \(.conclusion)"')
[ "$state" = 'completed success' ] || fail "CI's run on main for $commit is '$state'; run it again, then this one"
unpublished
echo "$TAG is $commit on main, whose checks passed"
