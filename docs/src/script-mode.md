# Script mode (`--script`)

When regex's mad-libs template (`$1`, `${name}`) can't compute the
replacement, drop in a Rhai script callback.

## Quick example: version bump

```bash
cat > bump.rhai <<'RHAI'
(parse_int(captures[1]) + 1).to_string()
RHAI

echo "version 3" | recast --stdin --script bump.rhai '(\d+)' ''
# version 4
```

## API the script sees

| Binding   | Type   | Meaning                                         |
|-----------|--------|-------------------------------------------------|
| `captures`| Array  | `captures[0]` is the full match, `captures[1..]` are the named/numbered groups in order |
| `whole`   | String | Alias for `captures[0]` (`match` is a Rhai keyword) |

The return value is coerced to string and used as the replacement.

## Conditional rewrites

```rhai
if captures[1] == "old" {
    "new"
} else {
    captures[1]                 // keep as-is
}
```

## Uppercase a capture

```rhai
captures[1].to_upper()
```

## Mode notes

- The positional `REPLACEMENT` argument is still required when using
  `--script` (pass `""`); its value is ignored.
- Files are read and rewritten in parallel, as in regex mode. Each worker
  thread has a Rhai engine of its own.
- Sandbox limits: 1 M operations, 1 MiB strings, 1024 array entries,
  expression depth 64.
- Match-count guard, idempotency check and rollback-capable apply all still
  apply.
