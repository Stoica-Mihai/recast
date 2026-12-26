# Seconds each step of `just check` may take, building included.
limit := "1200"
# Seconds `just test-only` may take, building included.
test_only_limit := "300"

# Fail on warnings. Unlike RUSTFLAGS, this does not make cargo build everything again.
export CARGO_BUILD_WARNINGS := "deny"

# List the recipes.
default:
    @just --list

# Run everything a change has to pass, unless this code already passed. `--force` runs it anyway.
[positional-arguments]
check *options:
    @scripts/skip-if-passed.sh "$@" -- just limit={{limit}} fmt text clippy test features doc deny

# Check the formatting.
fmt:
    scripts/time-limit.sh {{limit}} cargo fmt --all -- --check

# Check what no lint covers.
text:
    scripts/time-limit.sh {{limit}} scripts/text-rules.sh

# Run the lints.
clippy:
    scripts/time-limit.sh {{limit}} cargo clippy --workspace --all-targets --all-features

# Run every test.
test:
    scripts/time-limit.sh {{limit}} cargo test --workspace --all-features --no-fail-fast

# Run some of the tests: `just test-only FILTER`, or `just test-only -p PACKAGE FILTER`.
[positional-arguments]
test-only +arguments:
    scripts/time-limit.sh {{test_only_limit}} cargo test --all-features --no-fail-fast "$@"

# Test the documented feature sets, and compile each language alone.
features:
    scripts/time-limit.sh {{limit}} scripts/feature-sets.sh

# Build the API documentation.
doc:
    scripts/time-limit.sh {{limit}} cargo doc --workspace --no-deps --all-features

# Check the licences, the sources and the banned crates.
deny:
    scripts/time-limit.sh {{limit}} cargo deny check bans licenses sources
