# Cargo features

`recast` (the binary) and `recast-core` (the library) expose a matching
set of cargo features so users can opt out of grammars or modes they
don't need.

## `recast` binary

| Feature       | Default | Pulls in                                          |
|---------------|:-------:|---------------------------------------------------|
| `script`      | ✅      | `recast-core/script` (Rhai callback)              |
| `lang-rust`   | ✅      | `tree-sitter` + `tree-sitter-rust`                |
| `lang-ts`     | ✅      | `tree-sitter` + `tree-sitter-typescript`          |
| `lang-js`     | ✅      | `tree-sitter` + `tree-sitter-javascript`          |
| `lang-python` | ✅      | `tree-sitter` + `tree-sitter-python`              |
| `lang-bash`   | ✅      | `tree-sitter` + `tree-sitter-bash`                |
| `lang-go`     | ✅      | `tree-sitter` + `tree-sitter-go`                  |
| `lang-json`   | ✅      | `tree-sitter` + `tree-sitter-json`                |
| `lang-md`     | ✅      | `tree-sitter` + `tree-sitter-md`                  |
| `lang-all`    | ✅      | Meta — enables every `lang-*` above               |

Stock install:

```bash
cargo install --path crates/recast
```

Slim install — Rust grammar only, no script engine:

```bash
cargo install --path crates/recast \
  --no-default-features \
  --features lang-rust
```

Slim install — Python + TypeScript only:

```bash
cargo install --path crates/recast \
  --no-default-features \
  --features lang-python,lang-ts
```

A build without `script` still knows `--script`, and one without any `lang-*`
still knows `--lang`. Using one of them is an error that names the missing
feature. The [syntax guard](safety.md#3-syntax-regression-guard) checks the
languages that are built in, and passes over other files.

Every `lang-*` feature switches on one more, `structural`. It is of no use by
itself.

## `recast-core` library

The library exposes the same `script` and `lang-*` features plus `serde` (JSON
output schema). None of them is on by default. The functions for a mode are there
only with its feature, those of structural mode with at least one `lang-*`.

## Binary size

On x86-64 Linux the release build of `recast` with every feature is about 14 MB,
and one with only `lang-rust` about 6 MB.
