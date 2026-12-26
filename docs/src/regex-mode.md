# Regex mode

Default mode. The syntax is that of the [`regex`](https://docs.rs/regex) crate,
which searches in linear time, plus lookaround.

## Lookaround

`(?=...)`, `(?!...)`, `(?<=...)` and `(?<!...)` look at the text around a match
without taking it:

```bash
recast '(?<!Read)Outcome' 'ReadOutcome' src/   # leaves `ReadOutcome` alone
recast '(?<=\s)x(?=\s)' 'y' src/               # rewrites every x in ` x x x `
```

A pattern with lookaround runs on the
[`fancy-regex`](https://docs.rs/fancy-regex) crate, and is over 100 times slower
than an ordinary pattern on a large file. A very large file can be refused with
`pattern_too_complex`, which names it: nothing is written then, and a file is
never reported as having no match because the search gave up.

Backreferences in a pattern, such as `(a)\1`, and `\K` are not supported.

## Multi-line by default

`.` matches `\n` by default (implicit `(?s)`); `--single-line` (`-s`)
turns that off. This matches what LLMs usually expect.

## Capture interpolation

```bash
recast 'fn (\w+)_old\b' 'fn ${1}_new' src/
```

`$1`, `${name}` interpolated. To treat the pattern and replacement as
literal text, pass `--literal` (`-L`). A `$` in the replacement is then an
ordinary character, so `$100` is written as `$100`.

Without braces, a name runs on for as long as there are letters, digits and
underscores. `$1_new` therefore means a group called `1_new`, not group 1
followed by `_new`. Write `${1}_new` for that, and `$$` for a dollar sign.

A replacement that names a group the pattern does not have is refused with
`unknown_group` before any file is read, because the text it stands for
would otherwise be deleted:

```bash
recast '(\w+)_old' '$1_new' src/
# recast: the replacement refers to `$1_new`, but the pattern has no such
# group; write `${1}_new` for a group followed by text, or `$$` for a dollar sign
```

A group that exists but took no part in a match, such as `$2` when
`(a)|(b)` matches `a`, is legal and adds nothing. With `--script` the
replacement is not used, so it is not checked.

## Whole words

`--word` (`-w`) matches only whole words:

```bash
recast --apply --word 'foo' 'X' src/   # rewrites `foo`, leaves `foobar` alone
```

It wraps the pattern as `\b{start-half}(?:PATTERN)\b{end-half}`, the same
semantics as `rg --word-regexp`. Those are *half* boundaries: each one
needs only a non-word character (or the edge of the file) on its own
side. Plain `\b(?:PATTERN)\b` is **not** the same thing — it needs a word
character on the outside too, which makes a pattern whose own edges are
punctuation impossible to match:

```bash
printf 'x -foo- y\n' > t.txt
recast --search --literal --word -- '-foo-' t.txt   # 1 match
recast --search --at-least 0 '\b(?:-foo-)\b' t.txt  # 0 matches
```

`--word` is applied *after* `--literal` escaping, so the two combine.
That combination is the usual fix for a rewrite rejected as
`non_convergent_replacement`:

```bash
recast --literal 'Outcome' 'ReadOutcome' src/           # non_convergent_replacement
recast --literal --word 'Outcome' 'ReadOutcome' src/    # fine — `ReadOutcome` no longer re-matches
```

`--word` is rejected with `--lang`; structural mode does not go through
the regex pipeline. It does apply to `--search` and `--stdin`.

## Case-insensitive

```bash
recast -i 'todo' 'TODO' .
```

## Match-count guard

`--at-least N` (default `1`) and `--at-most N` (default unbounded) bracket
the total matches across all files. Violations exit `2`. When nothing matched
at all, the error says [what was close](cli-reference.md#when-nothing-matches).

```bash
recast --at-least 5 'foo' 'bar' src/       # require ≥5 matches
recast --at-least 0 --at-most 0 'TODO' 'FIXME' src/  # CI gate: there must be zero TODOs
recast --at-least 0 'maybe' 'def' src/     # allow zero matches (no guard)
```

## Idempotency check

The plan step reapplies the pattern to its own post-image. If any file
would change again, recast aborts — the rewrite isn't safe to run twice.
Override with `--allow-non-convergent` if you know what you're doing.

A rewrite can fail to converge for two different reasons, and they need
different fixes, so they get different error types:

| Type | Cause | Fix |
|---|---|---|
| `non_convergent_replacement` | The replacement still matches the pattern. `'Outcome' -> 'ReadOutcome'` | Add `--word`, or narrow the pattern by hand |
| `non_convergent_context` | The replacement is clean; the rewrite pulls surrounding text into a new match. `'ab' -> 'a'` over `aabb` | Word boundaries won't help. The pattern overlaps itself; rewrite it |

A third type, `non_convergent_script`, covers `--script` runs. The
script computes its replacement per match, so recast can't say which of
the two causes applies.

Examples of patterns recast rejects:

- `'a' -> 'aa'`   (grows on every run)
- `'foo' -> 'foofoo'`

Examples it accepts:

- `'old' -> 'new'`
- `'fn (\w+)_old' -> 'fn ${1}_new'`

## Filters

```bash
recast -t rust 'Old' 'New' .                # only Rust files
recast -T markdown 'Old' 'New' .            # everything except Markdown
recast -g '!vendor/**' 'Old' 'New' .        # exclude vendor dir
recast --no-ignore 'Old' 'New' .            # bypass .gitignore
recast --hidden 'Old' 'New' .               # include dot-files
recast --max-bytes 102400 'Old' 'New' .     # skip files > 100KiB
recast --max-files 50 'Old' 'New' .         # refuse to change more than 50 files
recast --strict 'Old' 'New' .               # stop on a file that cannot be searched
```

`-t` / `-T` accept the same shorthand vocabulary as ripgrep
(`rust`, `js`, `py`, `markdown`, …). `-g` accepts ripgrep-style
include/exclude globs.

## Stdin mode

```bash
echo 'fn old_name() {}' | recast --stdin 'old_name' 'new_name'
# fn new_name() {}
```

Read one buffer, rewrite once, write to stdout. Skips the walker and
commit phases. The match-count guard still applies.
