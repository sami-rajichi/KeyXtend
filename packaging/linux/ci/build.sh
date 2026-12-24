#!/bin/bash
# Builds the stage and everything made of it for Linux: build.sh [<test version>]; a release gives none and keeps the
# workspace's own. Only CI runs it, as it changes the workspace's version and lock file in its own checkout.
set -euo pipefail

version=${1:-}
if [ -n "$version" ]; then
    sed -i "/^\[workspace\.package\]/,/^version = /s/^version = .*/version = \"$version\"/" Cargo.toml
    grep -q "^version = \"$version\"$" Cargo.toml || {
        echo 'the workspace version line was not found' >&2
        exit 1
    }
    cargo update --workspace
fi
cargo xtask stage
cargo xtask dist linux
# The script as a person gets it; its template is no script yet.
dash -n target/dist/install.sh
shellcheck target/dist/install.sh
