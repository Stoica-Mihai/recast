#!/usr/bin/env bash
# Test the feature sets that the documentation offers, and compile each
# feature alone, so that no import or test depends on a feature it does not
# name. The set with every feature is what the other checks build.
#
# Usage: feature-sets.sh
#
# Plain bash 3.2, because macOS ships that.
set -euo pipefail
cd "$(dirname "$0")/.."

run() {
    echo "feature-sets: cargo $*" >&2
    cargo "$@"
}

for features in "" lang-rust script script,lang-go lang-python,lang-ts script,lang-rust,lang-ts; do
    for package in recast-core recast-cli; do
        run test --quiet --package "$package" --no-default-features --features "$features"
    done
done

# Read from the manifest, so that a new language cannot be forgotten here.
languages=$(sed -n 's/^\(lang-[a-z]*\) = .*/\1/p' crates/recast/Cargo.toml | grep -v '^lang-all$')
for feature in $languages; do
    for package in recast-core recast-cli; do
        run check --quiet --all-targets --package "$package" --no-default-features --features "$feature"
    done
done
