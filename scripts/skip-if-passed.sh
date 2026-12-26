#!/usr/bin/env bash
# Run a command, unless it already passed on the same code.
# The last pass is recorded in the common git folder, which every worktree shares.
#
# Usage: skip-if-passed.sh [--force] -- COMMAND [ARGUMENT...]
#
# Nothing is skipped with --force, or when CI is set.
# Plain bash 3.2, because macOS ships that.
set -euo pipefail
cd "$(dirname "$0")/.."

force=${CI:-}
while [[ $1 != -- ]]; do
    [[ $1 == --force ]] || { echo "just check: unknown option $1" >&2; exit 2; }
    force=yes
    shift
done
shift

# What no step reads. Any other file counts as code.
not_code=(
    ':!.tasks'
    ':!docs'
    ':!fuzz/Cargo.lock'
    ':(exclude,glob)*.md'
    ':(exclude,glob)crates/*/README.md'
)

# Print one hash for the names, modes and contents of the code, committed or not.
hash_code() (
    set -e
    scratch=$(mktemp -d)
    trap 'rm -rf "$scratch"' EXIT
    git ls-files -z --cached --others --exclude-standard -- . "${not_code[@]}" >"$scratch/files"
    # An index and objects of its own, so that the repository stays as it is.
    mkdir "$scratch/objects"
    export GIT_INDEX_FILE=$scratch/index GIT_OBJECT_DIRECTORY=$scratch/objects
    git update-index -z --add --remove --stdin <"$scratch/files"
    git write-tree
)

record=$(git rev-parse --git-common-dir)/just-check-passed
code=$(hash_code)
if [[ -z $force && -f $record ]]; then
    read -r passed_code passed_at <"$record"
    if [[ $passed_code == "$code" ]]; then
        echo "just check: already passed on this code on $passed_at, \`just check --force\` runs it again" >&2
        exit 0
    fi
fi

# A run that fails or is stopped leaves no record, also not an earlier one.
rm -f "$record"
"$@"
code_after=$(hash_code)
if [[ $code_after == "$code" ]]; then
    echo "$code $(date '+%Y-%m-%d at %H:%M')" >"$record"
else
    echo "just check: passed, but the code changed during the run, so the pass is not recorded" >&2
fi
