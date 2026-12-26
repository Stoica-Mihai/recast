#!/usr/bin/env bash
# Refuse text in the code that no lint refuses.
#
# Usage: text-rules.sh
set -euo pipefail
cd "$(dirname "$0")/.."
# In a UTF-8 locale git grep passes over a line that is not UTF-8.
export LC_ALL=C

result=0

# Print each line of the files PATHSPEC that matches PATTERN, then MESSAGE.
#
# Usage: refuse MESSAGE PATTERN PATHSPEC...
refuse() {
    local message=$1 pattern=$2 status=0
    shift 2
    git grep --untracked -nIP -e "$pattern" -- "$@" || status=$?
    case $status in
        0) echo "text-rules: $message" >&2; result=1 ;;
        1) ;;
        *) exit "$status" ;;
    esac
}

# clippy::allow_attributes passes over an attribute for a whole file.
refuse 'silence a lint with #![expect] and a reason, not with #![allow]' \
    '^\s*#!\[.*\ballow\s*\(' '*.rs'

# Documents and the task board are not code.
not_code=(':!*.md' ':!.tasks')
exceptions=(
    # proptest writes it, with the inputs that once failed.
    ':!crates/recast-core/proptest-regressions'
)
refuse 'write ASCII only, and any other character in a string as \u{...}' \
    '[^\x00-\x7F]' . "${not_code[@]}" "${exceptions[@]}"

exit "$result"
