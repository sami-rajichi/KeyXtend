#!/bin/bash
# Gives the text of a file as an output of the step that runs it, for later jobs to read: output.sh <name> <file>.
set -euo pipefail

name=${1:?give the name}
file=${2:?give the file}
# A line nobody can guess ends the text, so no text ends it early.
end=$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')
{
    echo "$name<<$end"
    cat "$file"
    echo "$end"
} >>"$GITHUB_OUTPUT"
