# Building from source

```bash
git clone https://github.com/Stoica-Mihai/recast
cd recast
cargo build --release --workspace --all-features
```

With `rustup`, the first cargo command installs the toolchain that
`rust-toolchain.toml` pins. The oldest one recast supports is
`rust-version` in `Cargo.toml`.

The full check needs [`just`](https://just.systems) and
[`cargo-deny`](https://embarkstudios.github.io/cargo-deny/):

```bash
just check                              # everything a change has to pass
just test                               # one step: fmt, clippy, test, doc or deny
just test-only literal                  # the tests whose name contains "literal"
just test-only -p recast-core literal   # the same, in one package
```

`just check` does nothing when it already passed on the same code, also in
another worktree of the repository. It says so, with the time of that run.
Every file counts as code except `docs`, `.tasks`, `fuzz/Cargo.lock`, the
`*.md` files in the root and the README of a crate. `just check --force` runs
every step anyway, and so does `just check` when `CI` is set. A single step
always runs.

CI runs the same steps. A warning fails them. Each step is stopped, with
every process it started, after 20 minutes, and `just test-only` after 5.
`just limit=60 test` and `just test_only_limit=60 test-only literal` set
another limit in seconds.

Property tests run as part of `just test`; criterion benchmarks are
opt-in:

```bash
cargo bench --features lang-rust,script -p recast-core
```

HTML bench reports land under `target/criterion/`.

## Cutting a release

1. Bump `version` in `Cargo.toml` (workspace) and the
   `recast-core` path-dep pin.
2. Promote `## [Unreleased]` → `## [X.Y.Z] — YYYY-MM-DD` in
   `CHANGELOG.md`.
3. Commit, tag, push:

   ```bash
   git commit -am "chore: bump to X.Y.Z"
   git tag -a vX.Y.Z -m "vX.Y.Z — short tagline"
   git push origin main
   git push origin vX.Y.Z
   ```

4. `.github/workflows/release.yml` cross-compiles seven targets, packages
   each, extracts the `[X.Y.Z]` CHANGELOG section as release notes, and
   attaches everything to the matching GitHub Release. Workflow_dispatch
   re-runs `gh release edit --notes-file` against an existing tag.
