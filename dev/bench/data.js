window.BENCHMARK_DATA = {
  "lastUpdate": 1798363653752,
  "repoUrl": "https://github.com/Stoica-Mihai/recast",
  "entries": {
    "recast-core engine benches": [
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "7527efb11e98dd06ed8f97ee909cb844f93c544b",
          "message": "ci: criterion regression gate via github-action-benchmark\n\nAdds .github/workflows/bench.yml so the criterion suite in\ncrates/recast-core/benches/engine.rs runs on every push to main and\nevery PR against main:\n\n- Bench output piped through criterion's --output-format=bencher so\n  each measurement comes out as a single\n  `test … bench: N ns/iter (+/- M)` line that\n  benchmark-action/github-action-benchmark parses natively.\n- On push to main: stores the run as the new baseline on the\n  gh-pages branch (auto-created).\n- On pull_request: compares against the latest baseline, comments\n  on the PR if any bench slows by more than 50%, and fails the job\n  so the regression is visible in the required-checks list.\n\nThreshold is intentionally loose (150%) at first; tighten as a\nstable baseline accumulates over a couple of weeks. The workflow\ninherits the FORCE_JAVASCRIPT_ACTIONS_TO_NODE24 env so it doesn't\nre-introduce the Node 20 deprecation noise.",
          "timestamp": "2026-05-22T16:58:10+03:00",
          "tree_id": "434a032728275c2b258a9eb5508e87bfc3646e33",
          "url": "https://github.com/Stoica-Mihai/recast/commit/7527efb11e98dd06ed8f97ee909cb844f93c544b"
        },
        "date": 1779459023196,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2301,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 625622,
            "range": "± 3162",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1767635,
            "range": "± 153881",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2404290,
            "range": "± 95779",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3686039,
            "range": "± 141139",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3810443,
            "range": "± 30148",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3494321,
            "range": "± 145932",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4549355,
            "range": "± 171040",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7408378,
            "range": "± 192226",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "5598fafc2ae4df548843204bb0758161b22e6109",
          "message": "docs: README \"For AI agents\" section + CHANGELOG entry for recast-mcp\n\nREADME gains a top-level \"For AI agents (MCP server)\" section that\nexplains the install path, the Claude Desktop config snippet, the\nfour tools, and the safety pitch (\"why agents reach for it instead\nof write_file loops or sed\"). Test-count headline bumped 130 → 136\nto reflect the symlink + concurrent-apply regression tests added in\nrecent commits.\n\nCHANGELOG [Unreleased] section accumulates everything since 0.1.8:\nthe MCP server, walker symlink tests, concurrent-apply tests, fuzz\n+ bench workflows, walker WalkParallel switch, label_for_path fast\npath, from_apply header collapse, lockfile error classification,\ncanonical workspace lock derivation, and the EXDEV rename fallback.",
          "timestamp": "2026-05-22T17:42:53+03:00",
          "tree_id": "1f7465fdac4541ba94f14fe138a0e07740848d96",
          "url": "https://github.com/Stoica-Mihai/recast/commit/5598fafc2ae4df548843204bb0758161b22e6109"
        },
        "date": 1779461136027,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2360,
            "range": "± 222",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 619626,
            "range": "± 10994",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1679617,
            "range": "± 143604",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2452557,
            "range": "± 86372",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3828455,
            "range": "± 153260",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3175926,
            "range": "± 20123",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3414444,
            "range": "± 181143",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4557566,
            "range": "± 138709",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7524582,
            "range": "± 247072",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "ad7d2adcfb26280bd88112ece5f7ee6d31577f65",
          "message": "feat(mcp): close CLI parity gaps — Rhai scripts + friendly ast_pattern\n\nRewriteArgs gains `script_source: Option<String>` + `script_path:\nOption<PathBuf>`, mutually exclusive. When either is set, the tool\nroutes through plan_rewrite_scripted and the regex match's\nreplacement comes from the Rhai callback instead of the static\ntemplate. Closes the CLI's `--script PATH` gap.\n\nStructuralArgs gains `ast_pattern: Option<String>`. Exactly one of\n`query` / `ast_pattern` is now required; when `ast_pattern` is set,\nthe engine compiles it via compile_friendly_query before planning.\nCloses the CLI's `--ast` gap so agents can write\n`fn $NAME() {}` instead of memorizing tree-sitter S-expressions.\n\nTool bodies route through new `plan_for(&args)` helper and a small\n`invalid_args` constructor that distinguishes caller-side mistakes\n(mutual-exclusion violations, missing required fields) from\nengine-side errors in the MCP error payload.\n\nSmoke-verified end-to-end:\n- recast_structural with ast_pattern + ${NAME} template renames `fn foo() {}`\n  to `fn foo_v2() {}` in 1 match across 1 file.\n- recast_preview with script_source `(parse_int(captures[0]) + 1).to_string()`\n  on a `\\d+` pattern correctly increments and surfaces the\n  non-convergent guard (kind: \"non_convergent\") in the McpError data.\n\nRemaining CLI flags without MCP equivalents — stdin, completions,\ndiff/quiet/verbose, force, threads — are either pipe-shaped\n(meaningless in MCP), output-knob style (MCP is always structured\nJSON), or server-controlled. No real parity gap left.",
          "timestamp": "2026-05-22T17:50:11+03:00",
          "tree_id": "693d335ae76d9829797eddd71b04ebdde581e6a0",
          "url": "https://github.com/Stoica-Mihai/recast/commit/ad7d2adcfb26280bd88112ece5f7ee6d31577f65"
        },
        "date": 1779461563753,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2398,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 622895,
            "range": "± 6688",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1787032,
            "range": "± 168098",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2389638,
            "range": "± 107406",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3626663,
            "range": "± 139730",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3193531,
            "range": "± 40072",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3443309,
            "range": "± 128540",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4514320,
            "range": "± 146140",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7228475,
            "range": "± 181184",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "0db4938962b83221697f9fd0be495d650980fc6c",
          "message": "test(mcp): in-process unit tests for tool handlers\n\n11 #[tokio::test]s in crates/recast-mcp/src/server_tests.rs call\neach tool handler directly with constructed Parameters<T> values —\nno JSON-RPC framing, no transport, no subprocess. Faster than the\nstdio smoke tests and runs in the normal `cargo test` suite.\n\nCoverage:\n- preview emits plan JSON, dry-run leaves files untouched\n- apply writes new content to disk, returns apply JSON\n- zero matches on a convergent rewrite returns already_applied\n  (success outcome, not a guard violation)\n- at_least > actual matches surfaces TooFewMatches with\n  kind=\"too_few_matches\" in McpError data\n- non-convergent rewrite (a -> aa) surfaces NonConvergent with\n  kind=\"non_convergent\"\n- script_source drives Rhai callback per match\n- mutual exclusion: script_source + script_path is rejected\n- structural ast_pattern compiles to query and runs end-to-end\n- mutual exclusion: query + ast_pattern is rejected\n- requires one of query / ast_pattern\n- recover with no leftovers returns zero summary\n\nTotal test count 136 -> 147.",
          "timestamp": "2026-05-22T17:57:50+03:00",
          "tree_id": "378f32a851ffa20a5c592b1317a57b39993d2a08",
          "url": "https://github.com/Stoica-Mihai/recast/commit/0db4938962b83221697f9fd0be495d650980fc6c"
        },
        "date": 1779462025024,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2323,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 608020,
            "range": "± 4063",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1490886,
            "range": "± 96091",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2127067,
            "range": "± 143831",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3392171,
            "range": "± 141662",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3168376,
            "range": "± 24384",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3284007,
            "range": "± 114784",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4250817,
            "range": "± 164243",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 6975865,
            "range": "± 211853",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "d17e28ba2948285c849811c7b8ef92bdd87dc3bf",
          "message": "chore: bump to 0.1.9",
          "timestamp": "2026-05-22T18:02:46+03:00",
          "tree_id": "e8bbe7dcf825234a7e1f897ba29f22e892d19650",
          "url": "https://github.com/Stoica-Mihai/recast/commit/d17e28ba2948285c849811c7b8ef92bdd87dc3bf"
        },
        "date": 1779462343553,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2390,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 622884,
            "range": "± 10981",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1684098,
            "range": "± 157063",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2530060,
            "range": "± 92292",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3812440,
            "range": "± 122023",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3198033,
            "range": "± 49961",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3439515,
            "range": "± 142693",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4585325,
            "range": "± 157804",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7362591,
            "range": "± 180767",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "3d5b5a1ed0d5cd181efc04a47e073a521a949f29",
          "message": "chore: bump to 0.1.10 — dedicated recast-mcp README on crates.io\n\nrecast-mcp's crates.io page was rendering the CLI-focused root\nREADME (it told visitors to `cargo install recast-cli`). Added\ncrates/recast-mcp/README.md with MCP-specific install, Claude\nDesktop / Cursor config snippets, the four tools, and the safety\npitch. Pointed crates/recast-mcp/Cargo.toml at the new file.\n\nWorkspace version bumped to 0.1.10 so the new README ships to\ncrates.io on the next release. recast-cli and recast-core\nrepublish alongside (no material change in either); they continue\nto share the root README, which is close enough to their actual\naudience.",
          "timestamp": "2026-05-22T18:12:48+03:00",
          "tree_id": "1ca02c15d5244bd55f7429bc1757dddaf710bbb6",
          "url": "https://github.com/Stoica-Mihai/recast/commit/3d5b5a1ed0d5cd181efc04a47e073a521a949f29"
        },
        "date": 1779462939447,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2405,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 618218,
            "range": "± 3864",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1682817,
            "range": "± 124002",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2423639,
            "range": "± 93571",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3805426,
            "range": "± 121019",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3203090,
            "range": "± 19536",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3446264,
            "range": "± 132079",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4598873,
            "range": "± 147820",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7472476,
            "range": "± 243502",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "6ab56392f4e4352d1d5c7ddf7dac080cf03c4963",
          "message": "chore: bump to 0.1.11",
          "timestamp": "2026-05-23T15:21:04+03:00",
          "tree_id": "603c7b33dad340febc041b60e9d1e6c7aa44f5cb",
          "url": "https://github.com/Stoica-Mihai/recast/commit/6ab56392f4e4352d1d5c7ddf7dac080cf03c4963"
        },
        "date": 1779539490661,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2322,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 623166,
            "range": "± 6733",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1634912,
            "range": "± 139577",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2385584,
            "range": "± 119547",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3705017,
            "range": "± 143941",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3164594,
            "range": "± 47786",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3360888,
            "range": "± 120114",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4528314,
            "range": "± 158821",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7279774,
            "range": "± 227983",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "00ed3a4c71ddf64f4d566574d7351e47e47d00f7",
          "message": "docs(mcp): \\n footgun warning + refined site-count threshold\n\nReal-session feedback from a Claude Code user surfaced two\ndocumentation gaps in the v0.1.11 tool descriptions:\n\n1. The replacement template is a regex template, not a C string —\n   `\\n` / `\\t` are NOT decoded. Agent passed `\"foo\\nbar\"` in JSON,\n   recast wrote literal backslash-n to disk, build broke. Doc fix:\n   new FOOTGUN block in recast_preview / recast_apply descriptions\n   spells out the rule (use real LFs in the JSON string value, not\n   `\\n` escape) and notes that backrefs ARE interpolated.\n\n2. The flat \"3+ files\" threshold under-served simple 4-site edits\n   where Edit is genuinely faster than the recast preview-then-apply\n   round-trip. New WHEN TO USE / WHEN NOT TO USE blocks distinguish:\n   5+ sites for simple text changes; any count for shape-sensitive\n   changes (use recast_structural); any count when atomicity is\n   required. Agent can now opt out for small jobs without abandoning\n   recast for the harder cases.\n\nDoc-only patch release — no engine changes, no API changes.",
          "timestamp": "2026-05-24T00:56:30+03:00",
          "tree_id": "015f784fc6bd1d924b66ce08d129088676539d92",
          "url": "https://github.com/Stoica-Mihai/recast/commit/00ed3a4c71ddf64f4d566574d7351e47e47d00f7"
        },
        "date": 1779573534122,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2327,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 607925,
            "range": "± 2860",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1665836,
            "range": "± 143061",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2246884,
            "range": "± 208222",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 3107023,
            "range": "± 175163",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3003682,
            "range": "± 11610",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3061755,
            "range": "± 76652",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3633826,
            "range": "± 62352",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 6436914,
            "range": "± 135823",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "5245431f3dba3ed184d3113ce4078d10d4a69a2b",
          "message": "feat(core): post-apply syntax-regression guard\n\nAdds a third planner guard alongside match-count and convergence: for\nevery changed file whose extension maps to a compiled tree-sitter\ngrammar, re-parse the post-image and reject the rewrite if it\nintroduces new parse errors relative to the pre-image. Catches greedy\nregex that strands a brace or truncates an expression, before anything\nis written. Count-delta comparison so pre-existing parse errors don't\ntrip it. Runs at plan time, so --diff / recast_preview surface it too.\n\nSyntactic only by design: an orphaned #[test] on the wrong item parses\nclean and is not caught (rustc-level, out of scope) — structural mode\nis the fix for that class.\n\n- Language::from_path (extension -> grammar) + Language::name\n- count_error_nodes + guard_syntax helpers in structural.rs\n- Error::SyntaxRegression + ErrorKind::syntax_regression (exit 3)\n- PlanOptions::allow_syntax_errors (on-by-default opt-out)\n- CLI --allow-syntax-errors; MCP allow_syntax_errors on rewrite +\n  structural args; tool-description + ServerInfo notes\n- docs: safety.md (now six guards), cli-reference, exit-codes, README",
          "timestamp": "2026-05-29T21:19:38+03:00",
          "tree_id": "3322881fa096927638523705b07e78affecf9e68",
          "url": "https://github.com/Stoica-Mihai/recast/commit/5245431f3dba3ed184d3113ce4078d10d4a69a2b"
        },
        "date": 1780079088021,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2328,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 666310,
            "range": "± 5232",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1821370,
            "range": "± 113690",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2767213,
            "range": "± 140702",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 6705186,
            "range": "± 179087",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2995078,
            "range": "± 18036",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3535468,
            "range": "± 135497",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4663157,
            "range": "± 158176",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9866748,
            "range": "± 180843",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "5f648b8be2a4a12acb0837fb0fc6f21e20b94dcb",
          "message": "feat(structural): attr-aware delete via --include-leading-attrs\n\nDeleting an item in structural mode replaces only its node, leaving\npreceding #[attr] / doc-comment siblings orphaned (they are siblings of\nthe function_item, not children). --include-leading-attrs extends each\nmatch backward over the contiguous run of leading attribute_item /\ndoc-comment siblings so deleting a fn also removes its #[test] / #[cfg]\n/ /// lines.\n\nThis is the real fix for the orphaned-attribute class the syntactic\nsyntax-regression guard (0.1.13) cannot catch — an orphaned #[test]\nparses clean.\n\n- A blank line ends the run (attribute separated by an empty line is\n  treated as detached). Plain // and /* */ comments are never swallowed,\n  only doc comments (///, //!, /**, /*!).\n- Node kinds are tree-sitter-rust's; languages without attribute_item\n  never extend (no-op), so the flag is safe in any language.\n- CompiledStructural carries the flag; structural_rewrite keeps its\n  4-arg public signature and delegates to structural_rewrite_attrs.\n- CLI --include-leading-attrs (structural only); MCP\n  include_leading_attrs on recast_structural + tool-desc note.\n- Tests: stacked attrs+doc removed, multi-adjacent delete (the\n  motivating plural case), blank-line gap stops run, non-doc comment\n  preserved, flag-off leaves orphan; CLI integration both ways.\n- docs: structural-mode, cli-reference, CHANGELOG [0.1.14], plan status.",
          "timestamp": "2026-05-29T21:34:54+03:00",
          "tree_id": "fe6fc3cdba398252534b2ada4b01a7c75b059b25",
          "url": "https://github.com/Stoica-Mihai/recast/commit/5f648b8be2a4a12acb0837fb0fc6f21e20b94dcb"
        },
        "date": 1780082999186,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2369,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 666745,
            "range": "± 4447",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1763036,
            "range": "± 114744",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2498803,
            "range": "± 112165",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 6750607,
            "range": "± 164441",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3025907,
            "range": "± 92051",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3453669,
            "range": "± 163829",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4475337,
            "range": "± 125265",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9807925,
            "range": "± 134185",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "fb8b79ddc2fab94edf1cec03ca5d3bb1d91fd322",
          "message": "fix: show REPLACEMENT as optional in usage hint",
          "timestamp": "2026-05-31T01:52:50+03:00",
          "tree_id": "30a14a86d18694f07bcee7df3f0295dc69b6d8a6",
          "url": "https://github.com/Stoica-Mihai/recast/commit/fb8b79ddc2fab94edf1cec03ca5d3bb1d91fd322"
        },
        "date": 1780181789132,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2311,
            "range": "± 191",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 615072,
            "range": "± 3267",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1804293,
            "range": "± 104454",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2754266,
            "range": "± 188336",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7042092,
            "range": "± 226606",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3189378,
            "range": "± 18558",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3596608,
            "range": "± 128930",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4838250,
            "range": "± 193254",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10276070,
            "range": "± 151824",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "f840a9629227980cbe04a1f41b3b6a614b9db46f",
          "message": "chore: bump to 0.1.15",
          "timestamp": "2026-05-31T01:55:20+03:00",
          "tree_id": "dc22d4b94a2ca3eabda5a6c08e4c3bfbce04782a",
          "url": "https://github.com/Stoica-Mihai/recast/commit/f840a9629227980cbe04a1f41b3b6a614b9db46f"
        },
        "date": 1780181872864,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2464,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 669656,
            "range": "± 2902",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1620950,
            "range": "± 101361",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2435475,
            "range": "± 87969",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 6639591,
            "range": "± 117679",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3046872,
            "range": "± 13432",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3427995,
            "range": "± 123688",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4595271,
            "range": "± 174769",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9868589,
            "range": "± 163561",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "880d328c62ac84678f679bb83beff0d5c35de8dd",
          "message": "fix: use struct update syntax in SearchOptions test fixtures",
          "timestamp": "2026-05-31T01:55:52+03:00",
          "tree_id": "9a37b1a74f38c6a6adb1136eed77a8b1769e912d",
          "url": "https://github.com/Stoica-Mihai/recast/commit/880d328c62ac84678f679bb83beff0d5c35de8dd"
        },
        "date": 1780181898901,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2367,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 664863,
            "range": "± 4064",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1694825,
            "range": "± 106976",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2492332,
            "range": "± 140947",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 6704058,
            "range": "± 162884",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3048313,
            "range": "± 18235",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3501928,
            "range": "± 139046",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4603996,
            "range": "± 200650",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9834722,
            "range": "± 164751",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "218c173c3fbafd9dc4ffd952537ee1d2db61304d",
          "message": "Ignore local .claude/ config directory",
          "timestamp": "2026-08-05T20:59:22+03:00",
          "tree_id": "a2b7c98d9977d0fb2039ade5f8ad8f94fb22ef0d",
          "url": "https://github.com/Stoica-Mihai/recast/commit/218c173c3fbafd9dc4ffd952537ee1d2db61304d"
        },
        "date": 1785952955879,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2528,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 641236,
            "range": "± 3737",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1728687,
            "range": "± 111566",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 3013821,
            "range": "± 131370",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7377392,
            "range": "± 234150",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3155793,
            "range": "± 18945",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3423412,
            "range": "± 135256",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5154136,
            "range": "± 175949",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10556767,
            "range": "± 203889",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "a8fbfcb1f3d73de3ad87fbdc9d7d5ec336cc02e3",
          "message": "chore: bump to 0.2.0\n\nMinor rather than patch, because three changes break callers:\n\n- A zero-match run exits 2. A --check CI gate on a clean tree and a\n  retry loop re-running a finished rewrite both need --at-least 0.\n- The non_convergent JSON discriminant became three.\n- The error object gained `remedies`, Error::Locked gained a field, and\n  most error wording changed.\n\nCalling that a patch would tell people it is safe to take.\n\nAlso corrects docs that were already wrong:\n\n- README said \"Status: alpha (v0.1.6)\" while the workspace was on\n  0.1.15 -- nine releases of drift.\n- AGENTS.md listed recast-cli and recast-core as the crates.io\n  releases; recast-mcp has shipped there too, with its own README and\n  badge, so only the operating manual disagreed. Noted the publish\n  ordering while there: recast-core first, since the other two pin an\n  exact version the registry has to already have.\n- docs/src/install.md covered only `cargo install recast-cli`, so the\n  hosted install page never told anyone how to get the MCP server.\n  Added a section and a README badge.\n\nVerified the release workflow can read this: ran release.yml's awk\nextraction against the new heading, which pulls 183 lines and stops\nbefore the 0.1.15 section.",
          "timestamp": "2026-09-18T18:04:19+03:00",
          "tree_id": "368c3bba13dfd607ea21ccf392676441a4a3fc49",
          "url": "https://github.com/Stoica-Mihai/recast/commit/a8fbfcb1f3d73de3ad87fbdc9d7d5ec336cc02e3"
        },
        "date": 1789744223368,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2444,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 634255,
            "range": "± 12698",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1607860,
            "range": "± 86628",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2615949,
            "range": "± 118447",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7025879,
            "range": "± 172128",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3140486,
            "range": "± 12081",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3328639,
            "range": "± 129129",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4626600,
            "range": "± 130877",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10412175,
            "range": "± 118973",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "9450bef6d34d6c59e114a64364a1f569bfeceb41",
          "message": "ci: stop criterion corrupting its own bencher output\n\nThe bench job has failed since the 0.2.0 dependency bump, at the\n\"Store / compare against baseline\" step:\n\n  ##[error]No benchmark result was found in .../bench-output.txt\n\nNot a performance regression -- the benchmarks ran and printed numbers.\nThe parser needs each record on one line:\n\n  test NAME ... bench:  N ns/iter (+/- M)\n\nWhen target/criterion holds a base/ directory whose sample.json is\nmissing, criterion writes an error to STDOUT mid-record, splitting it:\n\n  test pattern_compile_simple ... Criterion.rs ERROR: error: Failed to access file \".../base/sample.json\"\n  bench:        1190 ns/iter (+/- 4)\n\nReproduced locally by deleting exactly that file: stdout corrupted,\nstderr empty. Removing base/ entirely is handled fine; it is the\npartial directory that breaks it.\n\nThat state arrives via rust-cache, which keys on Cargo.lock. Bumping a\ndependency invalidates the key and restores a mismatched target/. And\nit cannot heal: CACHE_ON_FAILURE is false, so a failed job saves no\ncache and the next run misses again -- which is why it failed twice in\na row rather than once.\n\nWiping target/criterion first costs nothing, since the dashboard's\nhistory lives in gh-pages rather than there. A clean run was verified\nto emit the one-line form.\n\nThe added grep turns the next occurrence into \"bench-output.txt has no\nparseable bencher lines\" at the step that produced it, instead of an\nopaque parser error one step later. Checked both ways against real\noutput: 0 matches on the corrupted capture, 1 on the clean one.",
          "timestamp": "2026-09-18T19:32:09+03:00",
          "tree_id": "9996e2a1b53f1c8b93e2294372c0200ce7f0a401",
          "url": "https://github.com/Stoica-Mihai/recast/commit/9450bef6d34d6c59e114a64364a1f569bfeceb41"
        },
        "date": 1789749319609,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2459,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 635971,
            "range": "± 3101",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1759377,
            "range": "± 122663",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 3047213,
            "range": "± 132582",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7445141,
            "range": "± 300845",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3282605,
            "range": "± 152400",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3658576,
            "range": "± 242029",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5207243,
            "range": "± 191958",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10519084,
            "range": "± 176462",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "2771ea89f9ebfed8091d95e6e10b87c0f381060f",
          "message": "chore(board): accept the unknown group refusal",
          "timestamp": "2026-12-26T13:28:46+02:00",
          "tree_id": "0710200a9d1024bb9e35e581f422ce814ad33641",
          "url": "https://github.com/Stoica-Mihai/recast/commit/2771ea89f9ebfed8091d95e6e10b87c0f381060f"
        },
        "date": 1798284720846,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2012,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 601844,
            "range": "± 4418",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1625361,
            "range": "± 117300",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2813247,
            "range": "± 133449",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7103244,
            "range": "± 184099",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3259769,
            "range": "± 29076",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3541126,
            "range": "± 190787",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5009921,
            "range": "± 153709",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10413675,
            "range": "± 276066",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "491c2db9d81437824f06287ab8d0a7aec8fefc86",
          "message": "chore(board): record the review of the full check command",
          "timestamp": "2026-12-26T13:37:20+02:00",
          "tree_id": "de6aaa9aeef461936fef98f39ae94d903cbf78ab",
          "url": "https://github.com/Stoica-Mihai/recast/commit/491c2db9d81437824f06287ab8d0a7aec8fefc86"
        },
        "date": 1798285231492,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2046,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 604378,
            "range": "± 5045",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1816938,
            "range": "± 197758",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2918471,
            "range": "± 125678",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7553320,
            "range": "± 569103",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3295965,
            "range": "± 14471",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3469688,
            "range": "± 168537",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5070793,
            "range": "± 167247",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10530598,
            "range": "± 202529",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "5327e4e915c4577f6250ea9685a735e7ae5d828c",
          "message": "chore(board): accept the overlapping paths fix",
          "timestamp": "2026-12-26T13:52:32+02:00",
          "tree_id": "674630f927f3f10b176d4b5bc2028fef86ecbb58",
          "url": "https://github.com/Stoica-Mihai/recast/commit/5327e4e915c4577f6250ea9685a735e7ae5d828c"
        },
        "date": 1798286105087,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2086,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 607708,
            "range": "± 16535",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1668617,
            "range": "± 161435",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2960851,
            "range": "± 138596",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7519364,
            "range": "± 232221",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3268442,
            "range": "± 32840",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3609049,
            "range": "± 206860",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5113989,
            "range": "± 149479",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10799135,
            "range": "± 216055",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "4bc86676021bead603d95af992cc9177edd9a80b",
          "message": "chore(board): accept the three answer tasks",
          "timestamp": "2026-12-26T14:21:55+02:00",
          "tree_id": "8ffec486aebe190eeb61c9c073f84c6abe1dcb36",
          "url": "https://github.com/Stoica-Mihai/recast/commit/4bc86676021bead603d95af992cc9177edd9a80b"
        },
        "date": 1798287877796,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1428,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 482323,
            "range": "± 1552",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1903782,
            "range": "± 148869",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2454409,
            "range": "± 118345",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5045715,
            "range": "± 156648",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2446048,
            "range": "± 10910",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2977292,
            "range": "± 125398",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3662649,
            "range": "± 114317",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7211994,
            "range": "± 223183",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "406627602039a85139cdd90b5f265ed9d3bec2e6",
          "message": "chore(board): file the glob and NUL byte faults",
          "timestamp": "2026-12-26T16:00:43+02:00",
          "tree_id": "7df10088542693b7d75d8576f752e34bf5c45657",
          "url": "https://github.com/Stoica-Mihai/recast/commit/406627602039a85139cdd90b5f265ed9d3bec2e6"
        },
        "date": 1798294903414,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1297,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 449221,
            "range": "± 1097",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1825490,
            "range": "± 132926",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2535318,
            "range": "± 122492",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 4370982,
            "range": "± 84211",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2257351,
            "range": "± 11969",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3372183,
            "range": "± 189578",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4091640,
            "range": "± 193100",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 6754191,
            "range": "± 134777",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "c0e48eb49b0582fb0632d10c801569e419ac27f1",
          "message": "chore(board): accept filters, rollback, errors and links",
          "timestamp": "2026-12-26T17:23:33+02:00",
          "tree_id": "8b1c11dc137bb21528967ac8ea12000bcb972477",
          "url": "https://github.com/Stoica-Mihai/recast/commit/c0e48eb49b0582fb0632d10c801569e419ac27f1"
        },
        "date": 1798298786534,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1998,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 604775,
            "range": "± 4355",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1744221,
            "range": "± 158455",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2799549,
            "range": "± 117094",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7329648,
            "range": "± 531671",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3248470,
            "range": "± 29510",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3581417,
            "range": "± 234027",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4997730,
            "range": "± 165831",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10684335,
            "range": "± 219418",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "2f9e518c6640d7026b3b0103b2f8c58239a255c3",
          "message": "chore(board): accept files with NUL bytes",
          "timestamp": "2026-12-26T17:35:09+02:00",
          "tree_id": "6dfc91dd93fd45d19c20045c60ce12b35211a431",
          "url": "https://github.com/Stoica-Mihai/recast/commit/2f9e518c6640d7026b3b0103b2f8c58239a255c3"
        },
        "date": 1798299470370,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1413,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 487586,
            "range": "± 34483",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1744072,
            "range": "± 95652",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2343524,
            "range": "± 88925",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5089428,
            "range": "± 200743",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2448423,
            "range": "± 9553",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2931330,
            "range": "± 192955",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3745389,
            "range": "± 144876",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7722009,
            "range": "± 251261",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "8cc79dab6868c92fbe8e828c74f70191191bbdff",
          "message": "chore(board): record the owner's answers on crash recovery",
          "timestamp": "2026-12-26T17:37:38+02:00",
          "tree_id": "4bef501ae665f16e0ffd6985f982810013582613",
          "url": "https://github.com/Stoica-Mihai/recast/commit/8cc79dab6868c92fbe8e828c74f70191191bbdff"
        },
        "date": 1798299616226,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1867,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 639219,
            "range": "± 4425",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1804316,
            "range": "± 120491",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2340447,
            "range": "± 76808",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 6077454,
            "range": "± 120443",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3197462,
            "range": "± 17268",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3852658,
            "range": "± 136567",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4528084,
            "range": "± 69044",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9753903,
            "range": "± 198014",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "02d475ce1969bee0a495a279bad7c2dacb150b24",
          "message": "chore(board): accept the feature sets, file the lost doc comments",
          "timestamp": "2026-12-26T17:50:31+02:00",
          "tree_id": "465a68cbb9da71368a09575cfe3eab8babf6f74c",
          "url": "https://github.com/Stoica-Mihai/recast/commit/02d475ce1969bee0a495a279bad7c2dacb150b24"
        },
        "date": 1798300379790,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1603,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 499166,
            "range": "± 12085",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1441423,
            "range": "± 52346",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2302347,
            "range": "± 81416",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5714138,
            "range": "± 168502",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2483943,
            "range": "± 8252",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2934889,
            "range": "± 106980",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4011127,
            "range": "± 126269",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8430956,
            "range": "± 240957",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "3542f79b3b7cfaedfcd8496dd513c700bc4c6210",
          "message": "chore(board): accept the end of recovery and two small fixes",
          "timestamp": "2026-12-26T20:13:53+02:00",
          "tree_id": "4b2c9151ba2870b16ebcaaadf86ec666a3776863",
          "url": "https://github.com/Stoica-Mihai/recast/commit/3542f79b3b7cfaedfcd8496dd513c700bc4c6210"
        },
        "date": 1798308985984,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1622,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 501453,
            "range": "± 3163",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1518003,
            "range": "± 70908",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2403621,
            "range": "± 98350",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5665361,
            "range": "± 129449",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2506266,
            "range": "± 16101",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2907476,
            "range": "± 96433",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3955042,
            "range": "± 170466",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8669960,
            "range": "± 241935",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "7e5043429ebc5f5dd6b9a5f733b9bdd6aef32cac",
          "message": "chore(board): settle the size and the limit of lookaround",
          "timestamp": "2026-12-26T20:20:02+02:00",
          "tree_id": "e7621a207867def4c3618fc4dacadb88bd62d666",
          "url": "https://github.com/Stoica-Mihai/recast/commit/7e5043429ebc5f5dd6b9a5f733b9bdd6aef32cac"
        },
        "date": 1798309338419,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1269,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 451277,
            "range": "± 5042",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1698557,
            "range": "± 130572",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2502231,
            "range": "± 143540",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 4259955,
            "range": "± 97844",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2271007,
            "range": "± 5533",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2991246,
            "range": "± 145544",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3878515,
            "range": "± 158580",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 6599621,
            "range": "± 130380",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "d6bd026511680f4a213b0b54463b7f055018da8e",
          "message": "chore(board): accept lookaround",
          "timestamp": "2026-12-26T20:32:14+02:00",
          "tree_id": "6887c57b2a14a1c914423da0c3807c3d4da21708",
          "url": "https://github.com/Stoica-Mihai/recast/commit/d6bd026511680f4a213b0b54463b7f055018da8e"
        },
        "date": 1798310087061,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1735,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 502327,
            "range": "± 24202",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1491865,
            "range": "± 122851",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2451052,
            "range": "± 107285",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5826386,
            "range": "± 221233",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2512973,
            "range": "± 81298",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2937051,
            "range": "± 89189",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3997953,
            "range": "± 144985",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8529863,
            "range": "± 269000",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "68c9416680e2d428cbe053f68d68fe84a41e34a9",
          "message": "chore(board): accept the examples and the pages",
          "timestamp": "2026-12-26T20:39:04+02:00",
          "tree_id": "76ee299d4cb7a59354a54c1aecbb04e71487e505",
          "url": "https://github.com/Stoica-Mihai/recast/commit/68c9416680e2d428cbe053f68d68fe84a41e34a9"
        },
        "date": 1798310488792,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1731,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 499151,
            "range": "± 11032",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1495813,
            "range": "± 68488",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2236355,
            "range": "± 81169",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5784893,
            "range": "± 212491",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2505331,
            "range": "± 22169",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2878944,
            "range": "± 81860",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3884204,
            "range": "± 142579",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8466533,
            "range": "± 239861",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "9380408b6f3658078bb3e1fd23cb35892e021e2c",
          "message": "chore(board): settle the shorter descriptions and the third outcome",
          "timestamp": "2026-12-26T20:41:07+02:00",
          "tree_id": "e39c2fe33d7b1d1bc96268fc6ea56d4bb2deaf34",
          "url": "https://github.com/Stoica-Mihai/recast/commit/9380408b6f3658078bb3e1fd23cb35892e021e2c"
        },
        "date": 1798310620224,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2193,
            "range": "± 86",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 602567,
            "range": "± 3811",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1544909,
            "range": "± 70984",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2803694,
            "range": "± 97449",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7373113,
            "range": "± 638030",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3257826,
            "range": "± 16143",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3414851,
            "range": "± 113963",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5001320,
            "range": "± 145189",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10903818,
            "range": "± 262102",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "2b044ff07d979ccab052741c0710756e8c0b3f9c",
          "message": "chore(board): accept the short descriptions, file two quiet failures",
          "timestamp": "2026-12-26T20:53:53+02:00",
          "tree_id": "09e3abe953e980ea302b033eb596473091d29b9d",
          "url": "https://github.com/Stoica-Mihai/recast/commit/2b044ff07d979ccab052741c0710756e8c0b3f9c"
        },
        "date": 1798311377358,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1288,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 395371,
            "range": "± 31228",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1571027,
            "range": "± 108780",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 1884833,
            "range": "± 48583",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 4542804,
            "range": "± 109477",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 1960465,
            "range": "± 21102",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2620448,
            "range": "± 82822",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3200711,
            "range": "± 60523",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 6634453,
            "range": "± 153472",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "314f7c667cc2d7ca506c4fbde6c63cc2ae996a1d",
          "message": "chore(board): accept the refusal of wrong MCP calls",
          "timestamp": "2026-12-26T21:00:58+02:00",
          "tree_id": "0c4ee0f75fcbdb1dbdfe314fd7ae0d763fce9d00",
          "url": "https://github.com/Stoica-Mihai/recast/commit/314f7c667cc2d7ca506c4fbde6c63cc2ae996a1d"
        },
        "date": 1798311815436,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2288,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 605741,
            "range": "± 23955",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1782024,
            "range": "± 171365",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2839380,
            "range": "± 139076",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7317571,
            "range": "± 218473",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3298624,
            "range": "± 100176",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3634998,
            "range": "± 343457",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5133312,
            "range": "± 195078",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10933002,
            "range": "± 285131",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "7519103af974188d57db4516760d61dda5eb96b1",
          "message": "chore(board): plan several edits in one call\n\nThe owner asked for it on 2026-12-26, for plain text and regex edits.",
          "timestamp": "2026-12-26T21:08:04+02:00",
          "tree_id": "ca069d4859fa79d6b805f2075627976a5392ca03",
          "url": "https://github.com/Stoica-Mihai/recast/commit/7519103af974188d57db4516760d61dda5eb96b1"
        },
        "date": 1798312248327,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1482,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 484141,
            "range": "± 7824",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 2072747,
            "range": "± 116074",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2668193,
            "range": "± 102520",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5314099,
            "range": "± 135643",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2441290,
            "range": "± 7374",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3039434,
            "range": "± 113374",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3807470,
            "range": "± 136777",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7746218,
            "range": "± 201396",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "ad7a49f98ba9f918280fdebd21c488c86cde9d32",
          "message": "chore(board): accept several edits in one call",
          "timestamp": "2026-12-26T21:26:59+02:00",
          "tree_id": "0e668493e2522cf195daa59a339f84f28164aa29",
          "url": "https://github.com/Stoica-Mihai/recast/commit/ad7a49f98ba9f918280fdebd21c488c86cde9d32"
        },
        "date": 1798313373114,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2136,
            "range": "± 121",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 601867,
            "range": "± 2613",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1574594,
            "range": "± 137023",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2797226,
            "range": "± 117248",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7281311,
            "range": "± 199596",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3296496,
            "range": "± 37352",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3395330,
            "range": "± 98052",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5120261,
            "range": "± 266714",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10846055,
            "range": "± 283768",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "de6b7a2f0f1f7c36c7cba19c7b1a22f5104198e7",
          "message": "chore: release 0.3.0",
          "timestamp": "2026-12-26T21:33:08+02:00",
          "tree_id": "d17893699f260328ca5cbed1a30098f9c2c12200",
          "url": "https://github.com/Stoica-Mihai/recast/commit/de6b7a2f0f1f7c36c7cba19c7b1a22f5104198e7"
        },
        "date": 1798314020148,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2188,
            "range": "± 69",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 599056,
            "range": "± 3576",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1625575,
            "range": "± 181183",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2809727,
            "range": "± 125467",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7168368,
            "range": "± 218848",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3275790,
            "range": "± 37744",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3446407,
            "range": "± 181267",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5001141,
            "range": "± 181817",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10708368,
            "range": "± 262789",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "172b419f0ce3c820ee10384e9b1344b11664331d",
          "message": "chore(board): plan to skip just check on code that passed",
          "timestamp": "2026-12-26T21:40:25+02:00",
          "tree_id": "28ebe7dfacff802a0b92fcd72ca97e7370c51164",
          "url": "https://github.com/Stoica-Mihai/recast/commit/172b419f0ce3c820ee10384e9b1344b11664331d"
        },
        "date": 1798314175427,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1218,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 378632,
            "range": "± 7491",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1586791,
            "range": "± 143047",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 1833397,
            "range": "± 58312",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 4433897,
            "range": "± 105226",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 1907055,
            "range": "± 59739",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2609987,
            "range": "± 201628",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3133547,
            "range": "± 68063",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 6444570,
            "range": "± 286962",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "c3f5c16c75eecce93cdbec25a66788fd9a4ce030",
          "message": "chore(board): accept the skip of just check",
          "timestamp": "2026-12-26T21:46:49+02:00",
          "tree_id": "adfa454cbbb92449fb83f7c20440338dcdad3e32",
          "url": "https://github.com/Stoica-Mihai/recast/commit/c3f5c16c75eecce93cdbec25a66788fd9a4ce030"
        },
        "date": 1798314562802,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1975,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 637280,
            "range": "± 7026",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 2021287,
            "range": "± 162043",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2255213,
            "range": "± 45568",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5905132,
            "range": "± 81105",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3229978,
            "range": "± 21038",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3838019,
            "range": "± 155305",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4471574,
            "range": "± 57479",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9687489,
            "range": "± 356424",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "27cc2a32d7af4ef4a2fdf462f5a0603146f10345",
          "message": "docs: say in AGENTS.md that just check skips code that passed",
          "timestamp": "2026-12-26T21:50:19+02:00",
          "tree_id": "82338f7c4448ca4c0d2944f7e0e2b36f06a14756",
          "url": "https://github.com/Stoica-Mihai/recast/commit/27cc2a32d7af4ef4a2fdf462f5a0603146f10345"
        },
        "date": 1798314766171,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1680,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 503906,
            "range": "± 2630",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1483148,
            "range": "± 118867",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2280958,
            "range": "± 108633",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5777134,
            "range": "± 198026",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2500699,
            "range": "± 10744",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2988950,
            "range": "± 146373",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4139771,
            "range": "± 195361",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8806879,
            "range": "± 256401",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "8e254bafa218e89c9c480de8aaf4d08cc725bdf4",
          "message": "chore(board): note that the fuzz lock file is committed",
          "timestamp": "2026-12-26T21:51:10+02:00",
          "tree_id": "7abc3eb8ac886d021752761468a36e027eabec9f",
          "url": "https://github.com/Stoica-Mihai/recast/commit/8e254bafa218e89c9c480de8aaf4d08cc725bdf4"
        },
        "date": 1798314814321,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1700,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 504237,
            "range": "± 3283",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1497737,
            "range": "± 83171",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2350652,
            "range": "± 146627",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5643429,
            "range": "± 163140",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2498933,
            "range": "± 57525",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2899243,
            "range": "± 95970",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3967427,
            "range": "± 184186",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8557432,
            "range": "± 242253",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "ba412cc7e26cc6b48967cebb533e5178920c4905",
          "message": "docs: remove the plans of finished features\n\nThe syntax guard and the search mode are built, and docs/src describes them. The plans stay in the history.",
          "timestamp": "2026-12-26T21:52:48+02:00",
          "tree_id": "9d0a61880cbf9319866f418bc66a3c61c7d29361",
          "url": "https://github.com/Stoica-Mihai/recast/commit/ba412cc7e26cc6b48967cebb533e5178920c4905"
        },
        "date": 1798314917078,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1301,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 401158,
            "range": "± 10008",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1652099,
            "range": "± 132812",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 1911174,
            "range": "± 40466",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 4653136,
            "range": "± 110963",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2051957,
            "range": "± 75323",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2773444,
            "range": "± 128283",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3246025,
            "range": "± 44864",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 6700302,
            "range": "± 164829",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "ab8980122c98bbc9f5e754c90a0aeeaaeab51f95",
          "message": "ci: drop macOS\n\nThe owner decided it on 2026-12-26. macOS was in the first release matrix without a stated reason, and jobs for it were cancelled several times because no hosted runner was free.",
          "timestamp": "2026-12-26T22:01:44+02:00",
          "tree_id": "fa0d56956cf83a6f2b97fe9ae6006d7081534807",
          "url": "https://github.com/Stoica-Mihai/recast/commit/ab8980122c98bbc9f5e754c90a0aeeaaeab51f95"
        },
        "date": 1798315453447,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1693,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 535772,
            "range": "± 2907",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1981261,
            "range": "± 132700",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2029860,
            "range": "± 29894",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5163546,
            "range": "± 194648",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2706921,
            "range": "± 92831",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3508553,
            "range": "± 136414",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3997342,
            "range": "± 96936",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8269304,
            "range": "± 153516",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "834371ce9ad576d71b373729c317a0c5486c8668",
          "message": "chore(board): put the audit and fuzz jobs last",
          "timestamp": "2026-12-26T22:12:04+02:00",
          "tree_id": "bb49992d6ae14c7cf08743dedab24723e8900400",
          "url": "https://github.com/Stoica-Mihai/recast/commit/834371ce9ad576d71b373729c317a0c5486c8668"
        },
        "date": 1798316075389,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2028,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 596001,
            "range": "± 2555",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1955750,
            "range": "± 156783",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2352140,
            "range": "± 51406",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 6389543,
            "range": "± 84883",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3209506,
            "range": "± 18864",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3599128,
            "range": "± 183409",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4474700,
            "range": "± 77565",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 10257558,
            "range": "± 422856",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "dc83cdd1a5c9c905f3744f3afeb77cd66a97d170",
          "message": "chore(board): accept rmcp 3.17 and --root, record two decisions",
          "timestamp": "2026-12-26T22:37:31+02:00",
          "tree_id": "758c88e929401ac3d7735e07d3432de0dff69345",
          "url": "https://github.com/Stoica-Mihai/recast/commit/dc83cdd1a5c9c905f3744f3afeb77cd66a97d170"
        },
        "date": 1798317609730,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1447,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 485026,
            "range": "± 3809",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1954052,
            "range": "± 138840",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2522070,
            "range": "± 141449",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5142921,
            "range": "± 182930",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2449412,
            "range": "± 8568",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2933542,
            "range": "± 159311",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3739769,
            "range": "± 116852",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7514517,
            "range": "± 269199",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "8b99870562db62e44bb4f97c81b8df1a44cdd87f",
          "message": "chore(board): accept five tasks, file hidden files with --type",
          "timestamp": "2026-12-26T22:56:11+02:00",
          "tree_id": "91b436e57ff24ae24345d8b47e42d42bd33a916e",
          "url": "https://github.com/Stoica-Mihai/recast/commit/8b99870562db62e44bb4f97c81b8df1a44cdd87f"
        },
        "date": 1798318715161,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1708,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 498906,
            "range": "± 5645",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1551017,
            "range": "± 79200",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2340595,
            "range": "± 102042",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5808091,
            "range": "± 205609",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2506364,
            "range": "± 15096",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3056526,
            "range": "± 121095",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4345053,
            "range": "± 178668",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9852639,
            "range": "± 223035",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "1e47b2b0c2e2b9a5c7402a4cc33870b3709aa460",
          "message": "chore(board): accept hidden files left out with --type",
          "timestamp": "2026-12-26T22:59:52+02:00",
          "tree_id": "9b549937f658db89d8d39005806aa26161f2d391",
          "url": "https://github.com/Stoica-Mihai/recast/commit/1e47b2b0c2e2b9a5c7402a4cc33870b3709aa460"
        },
        "date": 1798318947883,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2316,
            "range": "± 102",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 598898,
            "range": "± 6287",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1660364,
            "range": "± 152764",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2682394,
            "range": "± 96348",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7100856,
            "range": "± 181841",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3268382,
            "range": "± 23837",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3529486,
            "range": "± 202416",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5251149,
            "range": "± 156734",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 12518688,
            "range": "± 296334",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "0703eed47a40173dd0abeca1e20f5e801008b357",
          "message": "docs: drop the finished exceptions from AGENTS.md",
          "timestamp": "2026-12-27T10:59:00+02:00",
          "tree_id": "54e986ee2c8c0a00799cc64478fba6d825a0c3fe",
          "url": "https://github.com/Stoica-Mihai/recast/commit/0703eed47a40173dd0abeca1e20f5e801008b357"
        },
        "date": 1798362104076,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1687,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 494813,
            "range": "± 2554",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1469984,
            "range": "± 70363",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2338052,
            "range": "± 112830",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5833891,
            "range": "± 179838",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2494627,
            "range": "± 68037",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2960404,
            "range": "± 110272",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4243597,
            "range": "± 151836",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9853837,
            "range": "± 231748",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "194b92d1153f11058ce8502d72888fe3f2a37540",
          "message": "chore(board): record the trial of recast against plain tools",
          "timestamp": "2026-12-27T11:00:54+02:00",
          "tree_id": "ee74d6593d3899a117c169723992b21d697843f7",
          "url": "https://github.com/Stoica-Mihai/recast/commit/194b92d1153f11058ce8502d72888fe3f2a37540"
        },
        "date": 1798362215041,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1529,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 485131,
            "range": "± 5886",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 2016725,
            "range": "± 174287",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2527707,
            "range": "± 133337",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5197260,
            "range": "± 179783",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2450546,
            "range": "± 7433",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2897379,
            "range": "± 87788",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3894607,
            "range": "± 110917",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8770449,
            "range": "± 280284",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "4e765824d7c346dcf1aa0eb6960520bed77221db",
          "message": "chore(board): plan to leave approved diffs out of an apply",
          "timestamp": "2026-12-27T11:02:10+02:00",
          "tree_id": "2461ae62565eac67b7172289a11fcd0cb563927d",
          "url": "https://github.com/Stoica-Mihai/recast/commit/4e765824d7c346dcf1aa0eb6960520bed77221db"
        },
        "date": 1798362282117,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 2223,
            "range": "± 96",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 602963,
            "range": "± 7909",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1631114,
            "range": "± 89481",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2757333,
            "range": "± 115757",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 7158138,
            "range": "± 220068",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 3341668,
            "range": "± 58077",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 3801994,
            "range": "± 292568",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 5368204,
            "range": "± 188796",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 12713892,
            "range": "± 314481",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "e7fdc1e60fc0e40c852ee62e7f2bf5e213fd1218",
          "message": "chore(board): accept approved diffs left out of an apply",
          "timestamp": "2026-12-27T11:11:32+02:00",
          "tree_id": "a55c4802557f316c9446d2d7d97b71a003992d70",
          "url": "https://github.com/Stoica-Mihai/recast/commit/e7fdc1e60fc0e40c852ee62e7f2bf5e213fd1218"
        },
        "date": 1798362843938,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1514,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 484386,
            "range": "± 10752",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1810539,
            "range": "± 103524",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2376326,
            "range": "± 117229",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5342162,
            "range": "± 109095",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2429218,
            "range": "± 7940",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2990303,
            "range": "± 99551",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4218609,
            "range": "± 161520",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 8870879,
            "range": "± 238762",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "cc691460ea411c2d18bb77f2f318e42a85a7b540",
          "message": "chore(board): record the comparison that retires recast",
          "timestamp": "2026-12-27T11:17:27+02:00",
          "tree_id": "838d1371b5e7f6415eeef6c32c2d851cb0522196",
          "url": "https://github.com/Stoica-Mihai/recast/commit/cc691460ea411c2d18bb77f2f318e42a85a7b540"
        },
        "date": 1798363198311,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1217,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 364849,
            "range": "± 17098",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1492420,
            "range": "± 134652",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 1842101,
            "range": "± 41308",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 4324133,
            "range": "± 119303",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 1888933,
            "range": "± 76521",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2493855,
            "range": "± 120717",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 3309210,
            "range": "± 59224",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 7339543,
            "range": "± 301051",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "committer": {
            "email": "Stoica-Mihai@users.noreply.github.com",
            "name": "MCS",
            "username": "Stoica-Mihai"
          },
          "distinct": true,
          "id": "cf642ff60fbb63773e6bbe0314dc5fd73cdf770b",
          "message": "chore(board): cancel the open tasks of a retired project",
          "timestamp": "2026-12-27T11:25:07+02:00",
          "tree_id": "b6ced24fbc940866bf9372663260282287452584",
          "url": "https://github.com/Stoica-Mihai/recast/commit/cf642ff60fbb63773e6bbe0314dc5fd73cdf770b"
        },
        "date": 1798363653375,
        "tool": "cargo",
        "benches": [
          {
            "name": "pattern_compile_simple",
            "value": 1689,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "pattern_compile_complex",
            "value": 499011,
            "range": "± 2380",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/10_files",
            "value": 1518502,
            "range": "± 86580",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/100_files",
            "value": 2343357,
            "range": "± 111433",
            "unit": "ns/iter"
          },
          {
            "name": "plan_rewrite/500_files",
            "value": 5553697,
            "range": "± 127003",
            "unit": "ns/iter"
          },
          {
            "name": "structural_rewrite_rename_one_identifier",
            "value": 2496105,
            "range": "± 19653",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/10_files",
            "value": 2942646,
            "range": "± 97053",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/100_files",
            "value": 4152756,
            "range": "± 163775",
            "unit": "ns/iter"
          },
          {
            "name": "plan_structural_rewrite/500_files",
            "value": 9687734,
            "range": "± 175295",
            "unit": "ns/iter"
          }
        ]
      }
    ]
  }
}