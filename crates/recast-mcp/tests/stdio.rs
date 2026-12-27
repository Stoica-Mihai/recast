//! Transport-level tests: spawn the real `recast-mcp` binary and speak
//! JSON-RPC over its stdio, the way an MCP client does.
//!
//! The in-process tests in `server_tests.rs` call the handler methods
//! directly. That is faster and covers the engine, but it serializes
//! nothing - so it is structurally blind to a tool that never got
//! registered, an argument schema that does not match the documented
//! one, and an error payload that is correct as a Rust value but wrong
//! on the wire. Every test here is one of those cases.
//!
//! No JSON-RPC client crate: `CARGO_BIN_EXE_recast-mcp` is the binary
//! Cargo just built, and the protocol is newline-delimited JSON.

#![expect(clippy::unwrap_used, reason = "a failed unwrap is a failed test")]

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

/// Generous: CI machines are slow, and a wrong answer fails on content
/// rather than on the clock.
const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

struct Server {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
}

impl Server {
    fn start() -> Self {
        Self::start_in(".".as_ref())
    }

    fn start_in(dir: &std::path::Path) -> Self {
        Self::start_with_roots(dir, &[])
    }

    /// A server in `dir` that may only go into `roots`.
    fn start_with_roots(dir: &std::path::Path, roots: &[&str]) -> Self {
        let mut server = Self::spawn(dir, roots);
        let init = server.initialize("2025-03-26");
        let expected = json!({"name": "recast-mcp", "version": env!("CARGO_PKG_VERSION")});
        assert_eq!(init["serverInfo"], expected, "{init}");
        let instructions = init["instructions"].as_str().unwrap_or_default();
        assert!(instructions.contains("recast_preview"), "no instructions: {init}");
        server
    }

    /// A server that has not been spoken to.
    fn spawn(dir: &std::path::Path, roots: &[&str]) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_recast-mcp"))
            .args(roots.iter().flat_map(|root| ["--root", root]))
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn {}: {e}", env!("CARGO_BIN_EXE_recast-mcp")));

        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        // Reader thread + recv_timeout, so a server that never answers
        // fails the test instead of hanging CI forever.
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });

        Server { child, stdin, lines, next_id: 0 }
    }

    /// Ask for a version of the protocol, and return what the server says.
    fn initialize(&mut self, version: &str) -> Value {
        let init = self.request(
            "initialize",
            json!({
                "protocolVersion": version,
                "capabilities": {},
                "clientInfo": {"name": "stdio-test", "version": "0"}
            }),
        );
        self.notify("notifications/initialized", json!({}));
        init.get("result").unwrap_or_else(|| panic!("initialize failed: {init}")).clone()
    }

    fn send(&mut self, msg: &Value) {
        writeln!(self.stdin, "{msg}").unwrap();
        self.stdin.flush().unwrap();
    }

    fn notify(&mut self, method: &str, params: Value) {
        let msg = json!({"jsonrpc": "2.0", "method": method, "params": params});
        self.send(&msg);
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let line = self
                .lines
                .recv_timeout(REPLY_TIMEOUT)
                .unwrap_or_else(|e| panic!("no reply to {method} within {REPLY_TIMEOUT:?}: {e}"));
            let msg: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if msg.get("id").and_then(Value::as_u64) == Some(id) {
                return msg;
            }
        }
    }

    fn call_tool(&mut self, name: &str, arguments: Value) -> Value {
        self.request("tools/call", json!({"name": name, "arguments": arguments}))
    }
}

impl Drop for Server {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "a panic here would hide the one of the test, and the server may have ended"
    )]
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn tool_names(server: &mut Server) -> Vec<String> {
    let reply = server.request("tools/list", json!({}));
    let mut names: Vec<String> = reply["result"]["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("no tools array in {reply}"))
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    names
}

fn schema_for(server: &mut Server, tool: &str) -> Value {
    let reply = server.request("tools/list", json!({}));
    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == tool)
        .unwrap_or_else(|| panic!("{tool} not advertised"))["inputSchema"]
        .clone()
}

/// Text blocks of a successful `tools/call`.
fn contents(reply: &Value) -> Vec<String> {
    reply["result"]["content"]
        .as_array()
        .unwrap_or_else(|| panic!("no content in {reply}"))
        .iter()
        .filter_map(|c| c["text"].as_str().map(str::to_owned))
        .collect()
}

/// The type, the text after it, and the remedies of an error. Claude Code shows
/// an agent only the message, so that has to start with the type.
fn error_of(reply: &Value) -> (String, String, Vec<String>) {
    let err = reply.get("error").unwrap_or_else(|| panic!("expected an error, got {reply}"));
    let error_type = err["data"]["kind"].as_str().unwrap_or_default().to_owned();
    let message = err["message"].as_str().unwrap_or_default();
    let message = message
        .strip_prefix(&format!("recast: {error_type}: "))
        .unwrap_or_else(|| panic!("the message does not start with its type: {reply}"))
        .to_owned();
    let remedies = err["data"]["remedies"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .unwrap_or_default();
    (error_type, message, remedies)
}

#[test]
fn a_client_gets_the_protocol_version_it_asks_for_or_the_newest_with_a_handshake() {
    for (asked, answered) in [
        ("2024-11-05", "2024-11-05"),
        ("2025-03-26", "2025-03-26"),
        ("2025-06-18", "2025-06-18"),
        ("2025-11-25", "2025-11-25"),
        ("1999-01-01", "2025-11-25"),
    ] {
        let init = Server::spawn(".".as_ref(), &[]).initialize(asked);
        assert_eq!(init["protocolVersion"], answered, "asked for {asked}: {init}");
    }
}

/// Version 2026-07-28 has no handshake: every request says who sends it.
#[test]
fn a_client_without_a_handshake_can_call_a_tool() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "foo\n").unwrap();
    let mut server = Server::spawn(dir.path(), &[]);
    let meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "stdio-test", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    let arguments = json!({"pattern": "foo", "replacement": "bar"});
    let call = json!({"name": "recast_apply", "arguments": arguments, "_meta": meta});
    let reply = server.request("tools/call", call);
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "bar\n");
}

#[test]
fn handshake_succeeds_and_every_tool_is_advertised() {
    let mut server = Server::start();
    assert_eq!(
        tool_names(&mut server),
        [
            "recast_apply",
            "recast_batch",
            "recast_preview",
            "recast_rename",
            "recast_search",
            "recast_structural",
        ]
    );
}

/// No tool said whether it writes, so a client had to treat a preview like
/// an apply. A tool that writes only with `apply` set can still write.
#[test]
fn every_mcp_tool_says_whether_it_can_write() {
    let mut server = Server::start();
    let reply = server.request("tools/list", json!({}));
    let tools = reply["result"]["tools"].as_array().unwrap();
    assert!(!tools.is_empty(), "{reply}");
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        let expected = if ["recast_preview", "recast_search"].contains(&name) {
            json!({"readOnlyHint": true})
        } else {
            json!({"readOnlyHint": false, "destructiveHint": true})
        };
        assert_eq!(tool["annotations"], expected, "{name}");
    }
}

/// The docs promise these argument names. In-process tests construct the
/// args struct directly and so cannot catch a schema that disagrees.
#[test]
fn the_advertised_schema_matches_the_documented_arguments() {
    let mut server = Server::start();

    let rewrite = schema_for(&mut server, "recast_apply");
    for arg in
        ["pattern", "replacement", "word", "literal", "at_least", "allow_non_convergent", "expect"]
    {
        assert!(rewrite["properties"].get(arg).is_some(), "recast_apply lost `{arg}`: {rewrite}");
    }
    assert!(
        rewrite["properties"].get("force").is_none(),
        "recast_apply must not offer a lock override: {rewrite}"
    );

    let rename = schema_for(&mut server, "recast_rename");
    assert!(rename["properties"].get("renames").is_some(), "recast_rename lost `renames`");
    assert_eq!(rename["required"], json!(["renames"]), "renames must be required: {rename}");
}

/// A client pays for this text in every session, or each time it loads a
/// tool. It once took 32,063 bytes.
#[test]
fn the_tool_list_takes_at_most_13400_bytes() {
    let reply = Server::start().request("tools/list", json!({}));
    let size = reply["result"]["tools"].to_string().len();
    assert!((1..=13_400).contains(&size), "the tool list takes {size} bytes");
}

/// The instructions sent an agent to fields of the error that it never saw.
#[test]
fn the_instructions_name_only_what_a_message_shows_and_take_at_most_2048_bytes() {
    let init = Server::spawn(".".as_ref(), &[]).initialize("2025-11-25");
    let instructions = init["instructions"].as_str().unwrap();
    assert!(instructions.contains("starts with its type"), "{instructions}");
    for field in ["kind", "remedies", "near_misses", "not_restored", "not_removed", "`backup`"] {
        assert!(!instructions.contains(field), "the instructions name {field}");
    }
    let size = instructions.len();
    assert!(size <= 2048, "the instructions take {size} bytes");
}

#[test]
fn a_schema_leaves_out_what_says_nothing_and_keeps_types_and_defaults() {
    let mut server = Server::start();
    let schema = schema_for(&mut server, "recast_apply");
    let argument = |name: &str| {
        let mut argument = schema["properties"][name].clone();
        argument.as_object_mut().unwrap().remove("description");
        argument
    };
    let edit = &schema["$defs"]["EditArgs"];
    assert_eq!(edit["required"], json!(["pattern", "replacement"]));
    assert_eq!(edit["properties"]["pattern"], json!({"type": "string"}));
    assert_eq!(edit["properties"]["at_least"], json!({"type": "integer", "default": 1}));
    assert_eq!(argument("word"), json!({"type": "boolean"}));
    assert_eq!(argument("expect"), json!({"type": ["string", "null"]}));
    assert_eq!(argument("globs"), json!({"type": "array", "items": {"type": "string"}}));
    assert_eq!(argument("at_least"), json!({"type": ["integer", "null"], "default": 1}));
    assert_eq!(argument("max_bytes"), json!({"type": "integer", "default": 10_485_760}));
    assert_eq!(argument("paths")["default"], json!(["."]));
    assert_eq!(schema.get("$schema"), None);

    let batch = schema_for(&mut server, "recast_batch").to_string();
    assert!(batch.contains(r#""required":["paths","rename"]"#), "{batch}");
}

/// An example of a tool description, with its spaces and line ends as one
/// space, and what it does to a file.
struct Example {
    tool: &'static str,
    arguments: &'static str,
    file: &'static str,
    before: &'static str,
    /// The text after an apply, or the places that a search finds.
    expected: &'static str,
}

const EXAMPLES: [Example; 8] = [
    Example {
        tool: "recast_preview",
        arguments: r#"{ "edits":[{"pattern":"width", "replacement":"height"}, {"pattern":"height", "replacement":"width"}] }"#,
        file: "src/a.rs",
        before: "fn area(width: u8, height: u8) {}\n",
        expected: "fn area(height: u8, width: u8) {}\n",
    },
    Example {
        tool: "recast_preview",
        arguments: r#"{ "pattern":"pane_title\\(([^(),]+)\\)", "replacement":"pane_title($1, slot)" }"#,
        file: "src/a.rs",
        before: "fn f() { pane_title(area); pane_title(area, slot); }\n",
        expected: "fn f() { pane_title(area, slot); pane_title(area, slot); }\n",
    },
    Example {
        tool: "recast_preview",
        arguments: r#"{ "pattern":"(\\d+\\.\\d+\\.)(\\d+)", "script_source":"captures[1] + (parse_int(captures[2]) + 1)", "allow_non_convergent":true }"#,
        file: "src/a.rs",
        before: "const A: &str = \"1.2.9\";\nconst B: &str = \"0.10.0\";\n",
        expected: "const A: &str = \"1.2.10\";\nconst B: &str = \"0.10.1\";\n",
    },
    Example {
        tool: "recast_structural",
        arguments: r##"{ "lang":"rust", "query":"(function_item name: (identifier) @root parameters: (parameters) @p (#eq? @p \"()\") (#not-match? @root \"_v2$\"))", "template":"${root}_v2" }"##,
        file: "src/a.rs",
        before: "fn a() {}\npub async fn b<T>() -> u8 { 1 }\nfn c(x: u8) {}\nfn d_v2() {}\n",
        expected: "fn a_v2() {}\npub async fn b_v2<T>() -> u8 { 1 }\nfn c(x: u8) {}\nfn d_v2() {}\n",
    },
    Example {
        tool: "recast_structural",
        arguments: r#"{ "lang":"rust", "ast_pattern":"fn old_test() { $$$BODY }", "template":"", "include_leading_attrs":true }"#,
        file: "src/a.rs",
        before: "/// Old.\n#[test]\nfn old_test() { check(1); }\n\nfn kept() {}\n",
        expected: "\n\nfn kept() {}\n",
    },
    Example {
        tool: "recast_rename",
        arguments: r#"{ "renames":{"Foo":"Bar", "Bar":"Baz"}, "paths":["src/"] }"#,
        file: "src/a.rs",
        before: "struct Foo(Bar);\n",
        expected: "struct Bar(Baz);\n",
    },
    Example {
        tool: "recast_batch",
        arguments: r#"{ "rewrites":[{"paths":["src/glob"], "rename":{"Outcome":"GlobOutcome"}}, {"paths":["src/editor"], "rename":{"Outcome":"ReadOutcome"}}] }"#,
        file: "src/editor/a.rs",
        before: "struct Outcome;\n",
        expected: "struct ReadOutcome;\n",
    },
    Example {
        tool: "recast_search",
        arguments: r#"{ "lang":"rust", "ast_pattern":"fn $NAME($$$ARGS) { $$$BODY }", "paths":["src/"] }"#,
        file: "src/a.rs",
        before: "fn a() {}\npub fn b(x: u8) -> u8 { x }\nstruct S;\nimpl S {\n    fn c(&self) {}\n}\n",
        expected: "1:1 2:1 5:5",
    },
];

/// Three examples were refused as written, and one took `pub` and the return
/// type off every function it renamed.
#[test]
fn every_example_in_a_tool_description_does_what_its_text_says() {
    let reply = Server::start().request("tools/list", json!({}));
    let tools = reply["result"]["tools"].as_array().unwrap().iter();
    let mut untested: HashMap<&str, String> = tools
        .map(|tool| {
            let words = tool["description"].as_str().unwrap().split_whitespace();
            (tool["name"].as_str().unwrap(), words.collect::<Vec<_>>().join(" "))
        })
        .collect();

    for Example { tool, arguments, file, before, expected } in EXAMPLES {
        let description = untested.get_mut(tool).unwrap();
        assert!(description.contains(arguments), "{tool} does not show {arguments}");
        *description = description.replacen(arguments, "", 1);

        let dir = TempDir::new().unwrap();
        for folder in ["src/glob", "src/editor"] {
            fs::create_dir_all(dir.path().join(folder)).unwrap();
        }
        fs::write(dir.path().join(file), before).unwrap();
        fs::write(dir.path().join("src/glob/other.rs"), "struct Outcome;\n").unwrap();
        let mut server = Server::start_in(dir.path());
        let mut call = |tool, arguments: &Value| {
            let reply = server.call_tool(tool, arguments.clone());
            assert!(reply.get("error").is_none(), "{arguments}: {reply}");
            serde_json::from_str::<Value>(&contents(&reply)[0]).unwrap()
        };

        let mut call_arguments: Value = serde_json::from_str(arguments).unwrap();
        let report = call(tool, &call_arguments);
        assert_eq!(fs::read_to_string(dir.path().join(file)).unwrap(), before, "{arguments}");
        if tool == "recast_search" {
            let found = report["files"][0]["matches"].as_array().unwrap().iter();
            let places: Vec<_> =
                found.map(|found| format!("{}:{}", found["line"], found["column"])).collect();
            assert_eq!(places.join(" "), expected, "{arguments}");
            continue;
        }
        call_arguments["expect"] = report["digest"].clone();
        if tool == "recast_preview" {
            call("recast_apply", &call_arguments);
        } else {
            call_arguments["apply"] = json!(true);
            call(tool, &call_arguments);
        }
        assert_eq!(fs::read_to_string(dir.path().join(file)).unwrap(), expected, "{arguments}");
    }
    for (tool, description) in untested {
        let more = ["{\"", "{ \""].iter().any(|start| description.contains(start));
        assert!(!more, "{tool} has an example that is not tested: {description}");
    }
}

#[test]
fn a_call_that_searched_no_file_says_so_over_the_wire() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.bin"), "a\0b").unwrap();
    let mut server = Server::start();
    for tool in ["recast_preview", "recast_apply"] {
        let args =
            json!({"pattern": "x", "replacement": "y", "paths": [dir.path()], "at_least": 0});
        let report = contents(&server.call_tool(tool, args)).concat();
        assert!(report.contains(r#""outcome":"nothing_searched""#), "{tool}: {report}");
    }
}

#[test]
fn a_newline_in_a_json_replacement_is_a_newline_in_the_file() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("a.txt");
    let mut server = Server::start();
    for (replacement, after) in [(r#""x\ny\tz""#, "x\ny\tz"), (r#""x\\ny""#, r"x\ny")] {
        fs::write(&target, "old").unwrap();
        let replacement: Value = serde_json::from_str(replacement).unwrap();
        let args = json!({"pattern": "old", "replacement": replacement, "paths": [dir.path()]});
        let reply = server.call_tool("recast_apply", args);
        assert!(reply.get("error").is_none(), "{reply}");
        assert_eq!(fs::read_to_string(&target).unwrap(), after);
    }
}

#[test]
fn an_error_carries_kind_and_remedies_over_the_wire() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "let x = Outcome;\n").unwrap();

    let mut server = Server::start();
    let reply = server.call_tool(
        "recast_apply",
        json!({
            "pattern": "Outcome",
            "replacement": "ReadOutcome",
            "paths": [dir.path()],
            "literal": true
        }),
    );

    let (error_type, message, remedies) = error_of(&reply);
    assert_eq!(error_type, "non_convergent_replacement", "{message}");
    assert_eq!(remedies, ["word", "allow_non_convergent"], "{message}");
    assert!(message.contains("set word or allow_non_convergent"), "{message}");
}

/// The regression this file exists for. `recast-core` is shared with the
/// CLI, and its `locked` message used to say "use --force to override" -
/// an argument this surface does not have. Nothing in-process saw it,
/// because the message is only assembled on the way out.
#[test]
fn a_held_lock_offers_no_remedy_and_names_no_cli_flag() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    let target = dir.path().join("a.txt");
    fs::write(&target, "old\n").unwrap();

    let lock_path =
        recast_core::workspace_lock_path(&recast_core::workspace_root(&[dir.path().to_path_buf()]));
    fs::create_dir_all(lock_path.parent().unwrap()).unwrap();
    let held =
        fs::OpenOptions::new().write(true).create(true).truncate(false).open(&lock_path).unwrap();
    fs2::FileExt::try_lock_exclusive(&held).unwrap();

    let mut server = Server::start();
    let reply = server.call_tool(
        "recast_apply",
        json!({"pattern": "old", "replacement": "new", "paths": [dir.path()]}),
    );

    let (error_type, message, remedies) = error_of(&reply);
    assert_eq!(error_type, "locked", "{message}");
    assert!(remedies.is_empty(), "a live holder cannot be argued past: {remedies:?}");
    assert!(!message.contains("--"), "CLI flag leaked to the MCP surface: {message}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "old\n", "wrote despite the lock");
}

#[test]
fn an_apply_writes_through_the_transport() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("a.txt");
    fs::write(&target, "old line\n").unwrap();

    let mut server = Server::start();
    let reply = server.call_tool(
        "recast_apply",
        json!({"pattern": "old", "replacement": "new", "paths": [dir.path()]}),
    );

    assert!(reply.get("error").is_none(), "{reply}");
    assert!(contents(&reply).iter().any(|c| c.contains(r#""files_written":1"#)), "{reply}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "new line\n");
}

#[test]
fn a_literal_replacement_keeps_its_dollar_signs_through_the_transport() {
    let mut server = Server::start();
    for replacement in ["$100", "$HOME/bin", "${panel.id}-icon", "$$"] {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("a.txt");
        fs::write(&target, "a cost b\n").unwrap();

        let reply = server.call_tool(
            "recast_apply",
            json!({
                "pattern": "cost",
                "replacement": replacement,
                "paths": [dir.path()],
                "literal": true,
            }),
        );

        assert!(reply.get("error").is_none(), "{reply}");
        assert_eq!(fs::read_to_string(&target).unwrap(), format!("a {replacement} b\n"));
    }
}

#[test]
fn lookaround_works_in_a_preview_an_apply_and_a_search_over_the_wire() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("a.txt");
    fs::write(&target, "Outcome ReadOutcome\n").unwrap();
    let args = |pattern: &str| json!({"pattern": pattern, "replacement": "ReadOutcome", "paths": [dir.path()]});

    let mut server = Server::start();
    let mut search = args("(?<!Read)Outcome");
    search.as_object_mut().unwrap().remove("replacement");
    for (tool, args) in [
        ("recast_preview", args("(?<!Read)Outcome")),
        ("recast_search", search),
        ("recast_apply", args("(?<!Read)Outcome")),
    ] {
        let reply = server.call_tool(tool, args);
        assert!(reply.get("error").is_none(), "{tool}: {reply}");
        assert!(contents(&reply).concat().contains(r#""total_matches":1"#), "{tool}: {reply}");
    }
    assert_eq!(fs::read_to_string(&target).unwrap(), "ReadOutcome ReadOutcome\n");

    let large = "a".repeat(1_100_000);
    fs::write(&target, &large).unwrap();
    let (error_type, message, remedies) =
        error_of(&server.call_tool("recast_apply", args("(?<!q).+(?=zzz)")));
    assert_eq!(error_type, "pattern_too_complex", "{message}");
    assert!(message.contains("a.txt; make the pattern simpler"), "{message}");
    assert!(remedies.is_empty(), "{remedies:?}");
    assert!(fs::read_to_string(&target).unwrap() == large, "the file was changed");
}

#[test]
fn a_reference_to_a_missing_group_is_refused_over_the_wire() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "x_old\n").unwrap();
    fs::write(dir.path().join("b.txt"), "y_old\n").unwrap();

    let mut server = Server::start();
    for tool in ["recast_preview", "recast_apply"] {
        let reply = server.call_tool(
            tool,
            json!({"pattern": r"(\w)_old", "replacement": "$1_new", "paths": [dir.path()]}),
        );
        let (error_type, message, remedies) = error_of(&reply);
        assert_eq!(error_type, "unknown_group", "{tool}: {message}");
        assert!(message.contains("`$1_new`") && message.contains("`${1}_new`"), "{message}");
        assert!(remedies.is_empty(), "{tool}: {remedies:?}");
    }
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "x_old\n");
    assert_eq!(fs::read_to_string(dir.path().join("b.txt")).unwrap(), "y_old\n");

    let reply = server.call_tool(
        "recast_apply",
        json!({"pattern": r"(\w)_old", "replacement": "${1}_new", "paths": [dir.path()]}),
    );
    assert!(reply.get("error").is_none(), "{reply}");
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "x_new\n");
    assert_eq!(fs::read_to_string(dir.path().join("b.txt")).unwrap(), "y_new\n");
}

#[test]
fn dependent_renames_stay_apart_through_the_transport() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("c.rs");
    fs::write(&target, "use Foo;\nuse Bar;\n").unwrap();

    let mut server = Server::start();
    let reply = server.call_tool(
        "recast_rename",
        json!({"renames": {"Foo": "Bar", "Bar": "Baz"}, "paths": [dir.path()], "apply": true}),
    );

    assert!(reply.get("error").is_none(), "{reply}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "use Bar;\nuse Baz;\n");
    assert!(
        contents(&reply).iter().any(|c| c.contains("correct exactly once")),
        "the once-only note never reached the wire: {reply}"
    );
}

#[test]
fn overlapping_paths_count_a_file_once_through_the_transport() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    let target = dir.path().join("src/a.txt");
    fs::write(&target, "Foo\n").unwrap();

    let mut server = Server::start();
    let reply = server.call_tool(
        "recast_rename",
        json!({
            "renames": {"Foo": "Bar"},
            "paths": [dir.path(), dir.path().join("./src"), dir.path().join("src/../src")],
            "apply": true,
        }),
    );

    let body = contents(&reply).into_iter().next().unwrap_or_default();
    assert!(body.contains(r#""files_scanned":1,"total_matches":1"#), "{reply}");
    assert!(body.contains(r#""files_written":1"#), "{reply}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "Bar\n");
}

#[test]
fn overlapping_batch_scopes_that_disagree_are_refused_over_the_wire() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("src")).unwrap();
    let target = dir.path().join("src/a.txt");
    fs::write(&target, "Foo\n").unwrap();
    let rewrites = |second: &str| {
        json!({
            "rewrites": [
                {"paths": [dir.path().join("src")], "rename": {"Foo": "One"}},
                {"paths": [dir.path().join("src/../src")], "rename": {"Foo": second}},
            ],
            "apply": true,
        })
    };

    let mut server = Server::start();
    let (error_type, message, remedies) =
        error_of(&server.call_tool("recast_batch", rewrites("Two")));
    assert_eq!(error_type, "batch_conflict", "{message}");
    assert!(message.contains("under rule 1") && message.contains("under rule 2"), "{message}");
    assert!(remedies.is_empty(), "{remedies:?}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "Foo\n");

    let reply = server.call_tool("recast_batch", rewrites("One"));
    let body = contents(&reply).into_iter().next().unwrap_or_default();
    assert!(body.contains(r#""files_scanned":1,"total_matches":1"#), "{reply}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "One\n");
}

/// The digest only works if it survives serialisation intact - an
/// in-process test reads a Rust value, a client reads this string.
#[test]
fn a_preview_digest_round_trips_over_the_wire() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("a.txt");
    fs::write(&target, "old line\n").unwrap();
    fs::write(dir.path().join("b.txt"), "nothing here\n").unwrap();

    let mut server = Server::start();
    let preview = server.call_tool(
        "recast_preview",
        json!({"pattern": "old", "replacement": "new", "paths": [dir.path()]}),
    );
    let body = contents(&preview).into_iter().next().unwrap_or_default();
    let parsed: Value = serde_json::from_str(&body).unwrap();
    let digest = parsed["digest"].as_str().unwrap_or_default().to_owned();
    assert_eq!(digest.len(), 64, "preview digest not full-length on the wire: {body}");

    // Same tree: the approval holds.
    let ok = server.call_tool(
        "recast_apply",
        json!({"pattern": "old", "replacement": "new", "paths": [dir.path()], "expect": digest}),
    );
    assert!(ok.get("error").is_none(), "{ok}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "new line\n");
}

#[test]
fn a_stale_approval_is_refused_over_the_wire() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("a.txt");
    fs::write(&target, "old line\n").unwrap();
    fs::write(dir.path().join("b.txt"), "nothing here\n").unwrap();

    let mut server = Server::start();
    let preview = server.call_tool(
        "recast_preview",
        json!({"pattern": "old", "replacement": "new", "paths": [dir.path()]}),
    );
    let body = contents(&preview).into_iter().next().unwrap_or_default();
    let digest = serde_json::from_str::<Value>(&body).unwrap()["digest"]
        .as_str()
        .unwrap_or_default()
        .to_owned();

    // A file that matched nothing in the reviewed diff gains a match.
    fs::write(dir.path().join("b.txt"), "old news\n").unwrap();

    let reply = server.call_tool(
        "recast_apply",
        json!({"pattern": "old", "replacement": "new", "paths": [dir.path()], "expect": digest}),
    );
    let (error_type, message, _) = error_of(&reply);
    assert_eq!(error_type, "plan_digest_mismatch", "{message}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "old line\n");
}

/// Every tool that can write, as (dry-run tool, writing tool). Regex is
/// the odd one: `recast_apply` has no `apply` argument and always
/// writes, so its dry run is a different tool.
const WRITE_MODES: [(&str, &str); 4] = [
    ("recast_preview", "recast_apply"),
    ("recast_rename", "recast_rename"),
    ("recast_structural", "recast_structural"),
    ("recast_batch", "recast_batch"),
];

/// The smallest rewrite each write mode can express over `dir`, so the
/// approval tests below differ only in what they do to the tree.
fn write_mode_args(tool: &str, dir: &std::path::Path) -> Value {
    match tool {
        "recast_rename" => json!({"renames": {"Widget": "SmallWidget"}, "paths": [dir]}),
        "recast_structural" => json!({
            "lang": "rust",
            "ast_pattern": "fn f() {}",
            "template": "fn renamed() {}",
            "paths": [dir],
        }),
        "recast_batch" => {
            json!({"rewrites": [{"paths": [dir], "rename": {"Widget": "SmallWidget"}}]})
        }
        _ => json!({"pattern": "Widget", "replacement": "Gadget", "paths": [dir]}),
    }
}

/// Make a call of `tool` write, where that takes an argument.
fn set_apply(tool: &str, args: &mut Value) {
    if !matches!(tool, "recast_search" | "recast_preview" | "recast_apply") {
        args["apply"] = json!(true);
    }
}

const WRITE_MODE_SOURCE: &str = "fn f() {}\nfn g() { let a = Widget; }\n";

/// The removed and the added line that [`write_mode_args`] leads to.
fn write_mode_diff(tool: &str) -> &'static str {
    match tool {
        "recast_structural" => "-fn f() {}\n+fn renamed() {}\n",
        "recast_rename" | "recast_batch" => {
            "-fn g() { let a = Widget; }\n+fn g() { let a = SmallWidget; }\n"
        }
        _ => "-fn g() { let a = Widget; }\n+fn g() { let a = Gadget; }\n",
    }
}

/// recast_preview promised diffs and returned none, and every apply
/// answered with a bare file count.
#[test]
fn every_mcp_write_mode_answers_with_the_diff_of_each_file() {
    for (dry_run, writer) in WRITE_MODES {
        let dir = TempDir::new().unwrap();
        for name in ["a.rs", "b.rs"] {
            fs::write(dir.path().join(name), WRITE_MODE_SOURCE).unwrap();
        }
        let mut server = Server::start();
        let mut report = |tool: &str, args: &Value| -> Value {
            let reply = server.call_tool(tool, args.clone());
            assert!(reply.get("error").is_none(), "{tool}: {reply}");
            serde_json::from_str(&contents(&reply)[0]).unwrap()
        };

        let mut args = write_mode_args(writer, dir.path());
        let whole = report(dry_run, &args);
        args["max_diff_bytes"] = json!(0);
        let cut = report(dry_run, &args);
        args = write_mode_args(writer, dir.path());
        set_apply(writer, &mut args);
        let applied = report(writer, &args);

        for answer in [&whole, &applied] {
            assert_eq!(answer["diffs_truncated"], false, "{writer}: {answer}");
            let changes = answer["changes"].as_array().unwrap();
            assert_eq!(changes.len(), 2, "{writer}: {answer}");
            for (change, name) in changes.iter().zip(["a.rs", "b.rs"]) {
                assert!(change["path"].as_str().unwrap().ends_with(name), "{writer}: {answer}");
                assert_eq!(change["matches"], 1, "{writer}: {answer}");
                let diff = change["diff"].as_str().unwrap();
                assert!(diff.contains(write_mode_diff(writer)), "{writer}: {diff}");
            }
        }
        assert_eq!(applied["kind"], "apply");
        assert_eq!(cut["diffs_truncated"], true, "{dry_run}: {cut}");
        assert_eq!(cut["changes"].as_array().unwrap().len(), 2, "{dry_run}: {cut}");
        assert_eq!(cut["changes"][0].get("diff"), None, "{dry_run}: {cut}");
    }
}

/// Every apply returned the diffs that its preview had returned before.
#[test]
fn every_mcp_write_mode_repeats_no_diff_of_an_approved_plan() {
    for (dry_run, writer) in WRITE_MODES {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("a.rs");
        let mut server = Server::start();
        let mut approved_apply = |max_diff_bytes: Value| -> Value {
            fs::write(&target, WRITE_MODE_SOURCE).unwrap();
            let preview = server.call_tool(dry_run, write_mode_args(dry_run, dir.path()));
            let preview: Value = serde_json::from_str(&contents(&preview)[0]).unwrap();
            assert!(preview["changes"][0]["diff"].is_string(), "{dry_run}: {preview}");

            let mut args = write_mode_args(writer, dir.path());
            set_apply(writer, &mut args);
            args["expect"] = preview["digest"].clone();
            args["max_diff_bytes"] = max_diff_bytes;
            let reply = server.call_tool(writer, args);
            assert!(reply.get("error").is_none(), "{writer}: {reply}");
            serde_json::from_str(&contents(&reply)[0]).unwrap()
        };

        let applied = approved_apply(Value::Null);
        assert_eq!(applied["changes"], json!([{"path": target, "matches": 1}]), "{writer}");
        assert_eq!(applied["diffs_truncated"], false, "{writer}: {applied}");

        let asked = approved_apply(json!(1000));
        let diff = asked["changes"][0]["diff"].as_str().unwrap_or_default();
        assert!(diff.contains(write_mode_diff(writer)), "{writer}: {asked}");
    }
}

#[test]
fn an_approved_apply_of_90_changed_lines_answers_in_under_4096_bytes() {
    let dir = TempDir::new().unwrap();
    for number in 0..9 {
        fs::write(dir.path().join(format!("{number}.txt")), "let a = Widget;\n".repeat(10))
            .unwrap();
    }
    let mut server = Server::start_in(dir.path());
    let mut args = json!({"pattern": "Widget", "replacement": "Gadget"});
    let preview = server.call_tool("recast_preview", args.clone());
    let preview = contents(&preview).remove(0);
    assert!(preview.len() > 4096, "the diffs are too small to show anything: {preview}");

    args["expect"] = serde_json::from_str::<Value>(&preview).unwrap()["digest"].clone();
    let apply = contents(&server.call_tool("recast_apply", args)).remove(0);
    let report: Value = serde_json::from_str(&apply).unwrap();
    assert_eq!((&report["total_matches"], &report["files_written"]), (&json!(90), &json!(9)));
    assert!(apply.len() < 4096, "{} bytes: {apply}", apply.len());
}

/// Every write mode honours an approval, not just regex. Each case
/// previews, disturbs a file that was scanned but never matched, then
/// applies the now-stale digest and must refuse without writing.
#[test]
fn every_mcp_write_mode_refuses_a_stale_approval() {
    let original = WRITE_MODE_SOURCE;
    for (dry_run, writer) in WRITE_MODES {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("a.rs");
        fs::write(&target, original).unwrap();
        let bystander = dir.path().join("b.rs");
        fs::write(&bystander, "fn untouched() {}\n").unwrap();

        let mut server = Server::start();
        let preview = server.call_tool(dry_run, write_mode_args(dry_run, dir.path()));
        assert!(preview.get("error").is_none(), "{dry_run} preview failed: {preview}");
        let body = contents(&preview).into_iter().next().unwrap_or_default();
        let digest = serde_json::from_str::<Value>(&body).unwrap()["digest"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        assert_eq!(digest.len(), 64, "{dry_run} returned no usable digest: {body}");
        assert_eq!(fs::read_to_string(&target).unwrap(), original, "{dry_run} wrote");

        fs::write(&bystander, "fn untouched() { moved(); }\n").unwrap();

        let mut args = write_mode_args(writer, dir.path());
        set_apply(writer, &mut args);
        args["expect"] = json!(digest);
        let reply = server.call_tool(writer, args);
        let (error_type, message, _) = error_of(&reply);
        assert_eq!(error_type, "plan_digest_mismatch", "{writer}: {message}");
        assert_eq!(
            fs::read_to_string(&target).unwrap(),
            original,
            "{writer} wrote despite a stale approval"
        );
    }
}

/// The mirror of the test above: with the tree untouched, the same
/// approval must let each mode through, or "refuses" would be trivially
/// satisfied by a mode that refuses everything.
#[test]
fn every_mcp_write_mode_accepts_a_fresh_approval() {
    let original = WRITE_MODE_SOURCE;
    for (dry_run, writer) in WRITE_MODES {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("a.rs");
        fs::write(&target, original).unwrap();
        fs::write(dir.path().join("b.rs"), "fn untouched() {}\n").unwrap();

        let mut server = Server::start();
        let preview = server.call_tool(dry_run, write_mode_args(dry_run, dir.path()));
        let body = contents(&preview).into_iter().next().unwrap_or_default();
        let digest = serde_json::from_str::<Value>(&body).unwrap()["digest"]
            .as_str()
            .unwrap_or_default()
            .to_owned();

        let mut args = write_mode_args(writer, dir.path());
        set_apply(writer, &mut args);
        args["expect"] = json!(digest);
        let reply = server.call_tool(writer, args);
        assert!(reply.get("error").is_none(), "{writer} refused a fresh approval: {reply}");
        assert_ne!(fs::read_to_string(&target).unwrap(), original, "{writer} wrote nothing");
    }
}

/// A tool that lacks an argument ignores it in silence, so each one is
/// tried with both of these.
#[test]
fn every_mcp_tool_that_reads_files_lists_the_skipped_ones_and_can_be_strict() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), WRITE_MODE_SOURCE).unwrap();
    let latin = dir.path().join("latin.rs");
    fs::write(&latin, b"// caf\xe9 Widget\n").unwrap();
    let binary = dir.path().join("binary.rs");
    fs::write(&binary, b"\x89PNG\0\xff").unwrap();
    let search = ("recast_search", json!({"pattern": "Widget", "paths": [dir.path()]}));
    let calls = WRITE_MODES.map(|(tool, _)| (tool, write_mode_args(tool, dir.path())));

    let mut server = Server::start();
    for (tool, args) in calls.into_iter().chain([search]) {
        let with = |name: &str, value: Value| {
            let mut args = args.clone();
            args[name] = value;
            args
        };
        let reply = server.call_tool(tool, args.clone());
        let report: Value = serde_json::from_str(&contents(&reply)[0]).unwrap();
        let expected = json!({
            "other_encoding": 1,
            "unreadable": 0,
            "too_large": 0,
            "binary": 1,
            "files_truncated": false,
            "files": [{"path": latin, "reason": "other_encoding", "detail": "not UTF-8"}],
        });
        assert_eq!(report["skipped"], expected, "{tool}: {report}");

        let (error_type, message, remedies) =
            error_of(&server.call_tool(tool, with("strict", json!(true))));
        assert_eq!(
            (error_type.as_str(), remedies.len()),
            ("other_encoding", 0),
            "{tool}: {message}"
        );
        assert!(message.contains("latin.rs is not UTF-8"), "{tool}: {message}");

        let (error_type, message, remedies) =
            error_of(&server.call_tool(tool, with("max_scan", json!(2))));
        assert_eq!(error_type, "too_many_scanned", "{tool}: {message}");
        assert_eq!(remedies, ["max_scan"], "{tool}: {message}");
        assert!(message.contains("3 files"), "{tool}: {message}");
    }

    // A binary file is listed when it is itself the path.
    let search = ("recast_search", json!({"pattern": "Widget", "paths": [binary]}));
    let calls = WRITE_MODES.map(|(tool, _)| (tool, write_mode_args(tool, &binary)));
    for (tool, args) in calls.into_iter().chain([search]) {
        let reply = server.call_tool(tool, args);
        let error = &reply["error"];
        let file = &error["data"]["skipped"]["files"][0];
        assert_eq!((&file["path"], &file["reason"]), (&json!(binary), &json!("binary")), "{reply}");
        let note = "; 1 file(s) named as a path are binary and were not searched";
        assert!(error["message"].as_str().unwrap().contains(note), "{tool}: {reply}");
    }

    // Nothing to report but the error, so the list goes with that.
    fs::remove_file(dir.path().join("a.rs")).unwrap();
    let reply =
        server.call_tool("recast_search", json!({"pattern": "Widget", "paths": [dir.path()]}));
    let data = &reply["error"]["data"];
    assert_eq!(data["kind"], "too_few_matches", "{reply}");
    assert_eq!(data["skipped"]["files"][0]["path"], json!(latin), "{reply}");
}

/// The schema always said "paths or globs", and a glob failed with
/// "No such file or directory". An MCP caller has no shell to expand one.
#[test]
fn every_mcp_tool_that_reads_files_takes_a_glob_as_a_path() {
    let mut server = Server::start();
    for tool in WRITE_MODES.map(|(_, writer)| writer).into_iter().chain(["recast_search"]) {
        let dir = TempDir::new().unwrap();
        fs::create_dir_all(dir.path().join("src/deep")).unwrap();
        for name in ["src/a.rs", "src/deep/b.rs", "src/c.txt", "d.rs"] {
            fs::write(dir.path().join(name), WRITE_MODE_SOURCE).unwrap();
        }
        let with = |glob: &str| {
            let mut args = match tool {
                "recast_search" => json!({"pattern": "Widget", "paths": [dir.path().join(glob)]}),
                _ => write_mode_args(tool, &dir.path().join(glob)),
            };
            set_apply(tool, &mut args);
            args
        };
        let reply = server.call_tool(tool, with("src/**/*.rs"));
        let texts = contents(&reply);
        let report: Value = serde_json::from_str(&texts[0]).unwrap();
        assert_eq!(report["files_scanned"], 2, "{tool}: {report}");
        assert_eq!(report["total_matches"], 2, "{tool}: {report}");
        for name in ["src/a.rs", "src/deep/b.rs", "src/c.txt", "d.rs"] {
            let is_changed =
                fs::read_to_string(dir.path().join(name)).unwrap() != WRITE_MODE_SOURCE;
            let is_expected =
                tool != "recast_search" && name.starts_with("src/") && name != "src/c.txt";
            assert_eq!(is_changed, is_expected, "{tool}: {name}");
        }

        let (error_type, message, remedies) = error_of(&server.call_tool(tool, with("src/*.py")));
        assert_eq!(
            (error_type.as_str(), remedies.len()),
            ("no_file_matches", 0),
            "{tool}: {message}"
        );
        assert!(message.contains("src/*.py`"), "{tool}: {message}");
    }
}

/// A rewrite split hard links in silence, and put a file where a link was. A
/// tool that lacks the argument ignores it in silence, so each one is tried.
#[test]
fn every_mcp_write_mode_keeps_links_and_splits_hard_links_only_when_asked() {
    let mut server = Server::start();
    for (dry_run, writer) in WRITE_MODES {
        let dir = TempDir::new().unwrap();
        fs::create_dir(dir.path().join("src")).unwrap();
        let (file, other) = (dir.path().join("a.rs"), dir.path().join("b.rs"));
        fs::write(&file, WRITE_MODE_SOURCE).unwrap();
        fs::hard_link(&file, &other).unwrap();
        let link = dir.path().join("src/link.rs");
        std::os::unix::fs::symlink("../a.rs", &link).unwrap();

        // The link is found below a folder, so it has to be followed.
        let mut args = write_mode_args(writer, &dir.path().join("src"));
        args["follow_symlinks"] = json!(true);
        set_apply(writer, &mut args);
        for tool in [dry_run, writer] {
            let reply = server.call_tool(tool, args.clone());
            let (error_type, message, remedies) = error_of(&reply);
            assert_eq!(
                (error_type.as_str(), &*remedies),
                ("hard_linked", &["split_hard_links".into()][..])
            );
            assert!(message.contains("link.rs is one of 2 hard links"), "{tool}: {message}");
            assert_eq!(fs::read_to_string(&file).unwrap(), WRITE_MODE_SOURCE, "{tool}");
        }

        args["split_hard_links"] = json!(true);
        let reply = server.call_tool(writer, args);
        assert!(reply.get("error").is_none(), "{writer}: {reply}");
        assert!(link.is_symlink(), "{writer} replaced the link");
        assert_ne!(fs::read_to_string(&file).unwrap(), WRITE_MODE_SOURCE, "{writer}");
        assert_eq!(fs::read_to_string(&other).unwrap(), WRITE_MODE_SOURCE, "{writer}");
    }
}

/// An apply with `hidden` after a crash rewrote the text in the backups, so
/// the original text was gone. A followed link led there too.
#[test]
fn every_mcp_tool_that_reads_files_passes_over_the_leftovers_of_an_apply() {
    let mut server = Server::start();
    for tool in WRITE_MODES.map(|(_, writer)| writer).into_iter().chain(["recast_search"]) {
        let dir = TempDir::new().unwrap();
        let backup = dir.path().join(".a.rs.recast.bak.7");
        for path in [&dir.path().join("a.rs"), &backup] {
            fs::write(path, WRITE_MODE_SOURCE).unwrap();
        }
        std::os::unix::fs::symlink(&backup, dir.path().join("link.rs")).unwrap();
        let with = |path: &std::path::Path| {
            let mut args = match tool {
                "recast_search" => json!({"pattern": "Widget", "paths": [path]}),
                _ => write_mode_args(tool, path),
            };
            for option in ["hidden", "no_ignore", "follow_symlinks"] {
                args[option] = json!(true);
            }
            set_apply(tool, &mut args);
            args
        };
        let texts = contents(&server.call_tool(tool, with(dir.path())));
        let report: Value = serde_json::from_str(&texts[0]).unwrap();
        assert_eq!(report["files_scanned"], 1, "{tool}: {report}");

        let (error_type, message, remedies) = error_of(&server.call_tool(tool, with(&backup)));
        assert_eq!(
            (error_type.as_str(), remedies.len()),
            ("apply_leftover", 0),
            "{tool}: {message}"
        );
        let advice = format!("move it to {}", dir.path().join("a.rs").display());
        assert!(message.ends_with(&advice), "{tool}: {message}");
        assert_eq!(fs::read_to_string(&backup).unwrap(), WRITE_MODE_SOURCE, "{tool}");
    }
}

/// A glob started at the first path only, so an excluded file below another
/// path was changed.
#[test]
fn every_mcp_tool_that_reads_files_starts_a_glob_at_each_path() {
    let mut server = Server::start();
    for tool in WRITE_MODES.map(|(_, writer)| writer).into_iter().chain(["recast_search"]) {
        for order in [["a", "b"], ["b", "a"]] {
            let dir = TempDir::new().unwrap();
            for name in ["a", "b"] {
                fs::create_dir_all(dir.path().join(name).join("sub")).unwrap();
                fs::write(dir.path().join(name).join("f.rs"), WRITE_MODE_SOURCE).unwrap();
                fs::write(dir.path().join(name).join("sub/f.rs"), WRITE_MODE_SOURCE).unwrap();
            }
            let paths = json!(order.map(|name| dir.path().join(name)));
            let mut args = match tool {
                "recast_search" => json!({"pattern": "Widget"}),
                _ => write_mode_args(tool, dir.path()),
            };
            match tool {
                "recast_batch" => args["rewrites"][0]["paths"] = paths,
                _ => args["paths"] = paths,
            }
            args["globs"] = json!(["sub/*.rs"]);
            let mut scanned = |args: &Value| {
                let reply = server.call_tool(tool, args.clone());
                let report: Value = serde_json::from_str(&contents(&reply)[0]).unwrap();
                report["files_scanned"].clone()
            };
            // Only the search, because an apply would change these files.
            if tool == "recast_search" {
                assert_eq!(scanned(&args), 2, "{order:?}");
            }
            args["globs"] = json!(["!sub/*.rs"]);
            set_apply(tool, &mut args);
            assert_eq!(scanned(&args), 2, "{tool}: {order:?}");
            for name in ["a/f.rs", "b/f.rs", "a/sub/f.rs", "b/sub/f.rs"] {
                let text = fs::read_to_string(dir.path().join(name)).unwrap();
                let is_expected = tool != "recast_search" && !name.contains("sub");
                assert_eq!(text != WRITE_MODE_SOURCE, is_expected, "{tool} {order:?}: {name}");
            }
        }
    }
}

/// `remedies` held only `at_least`, so an agent accepted zero matches
/// instead of correcting its pattern.
#[test]
fn every_mcp_tool_that_reads_files_says_why_nothing_matched() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("out")).unwrap();
    fs::write(dir.path().join(".gitignore"), "out\n").unwrap();
    fs::write(dir.path().join(".hidden.rs"), WRITE_MODE_SOURCE).unwrap();
    fs::write(dir.path().join("out/a.rs"), WRITE_MODE_SOURCE).unwrap();
    let search = ("recast_search", json!({"pattern": "Widget", "paths": [dir.path()]}));
    let calls = WRITE_MODES.map(|(tool, _)| (tool, write_mode_args(tool, dir.path())));

    let mut server = Server::start();
    for (tool, args) in calls.into_iter().chain([search]) {
        let reply = server.call_tool(tool, args);
        let (error_type, message, remedies) = error_of(&reply);
        assert_eq!(error_type, "too_few_matches", "{tool}: {message}");
        assert_eq!(remedies, ["hidden", "no_ignore"], "{tool}: {message}");
        assert_eq!(
            reply["error"]["data"]["near_misses"],
            json!({"in_hidden_files": 1, "in_ignored_files": 1}),
            "{tool}: {reply}"
        );
        assert!(message.ends_with("; set hidden or no_ignore"), "{tool}: {message}");
    }

    fs::write(dir.path().join("b.rs"), "widget Widgets\n").unwrap();
    let mut args = write_mode_args("recast_preview", &dir.path().join("b.rs"));
    args["word"] = json!(true);
    let (_, message, remedies) = error_of(&server.call_tool("recast_preview", args));
    assert_eq!(remedies, ["ignore_case", "word=false"], "{message}");

    let args = json!({"pattern": "nowhere", "paths": [dir.path()]});
    let reply = server.call_tool("recast_search", args);
    assert_eq!(reply["error"]["data"], json!({"kind": "too_few_matches", "remedies": []}));
}

#[test]
fn a_diverging_rename_map_is_refused_over_the_wire() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "Foo\n").unwrap();

    let mut server = Server::start();
    let reply = server
        .call_tool("recast_rename", json!({"renames": {"Foo": "Foo Bar"}, "paths": [dir.path()]}));

    let (error_type, message, _) = error_of(&reply);
    assert_eq!(error_type, "rename_map_diverges", "{message}");

    let rule = |rename: Value| json!({"paths": [dir.path()], "rename": rename});
    let rules = [rule(json!({"Foo": "Qux"})), rule(json!({"Foo": "Foo Bar"}))];
    let reply = server.call_tool("recast_batch", json!({"rewrites": rules}));
    let (error_type, message, _) = error_of(&reply);
    assert_eq!(error_type, "rename_map_diverges", "{message}");
    assert!(message.starts_with("rule 2: "), "{message}");
}

#[test]
fn a_rule_or_a_name_that_matched_nothing_is_named_over_the_wire() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.txt"), "Foo\n").unwrap();
    let mut server = Server::start();

    let rule = |name: &str| json!({"paths": [dir.path()], "rename": {name: "Qux"}});
    let reply = server.call_tool("recast_batch", json!({"rewrites": [rule("Foo"), rule("Bra")]}));
    let (error_type, message, _) = error_of(&reply);
    assert_eq!(error_type, "too_few_matches", "{message}");
    assert!(message.starts_with("rule 2: match-count guard violated"), "{message}");

    let args = json!({"renames": {"Foo": "Qux", "Bra": "Two"}, "paths": [dir.path()]});
    let reply = server.call_tool("recast_rename", args);
    let report: Value = serde_json::from_str(&contents(&reply)[0]).unwrap();
    assert_eq!(report["unmatched_names"], json!(["Bra"]), "{report}");
}

/// The text of the only file of a call that must read `before` after a
/// preview, and what an apply with the digest of that preview makes of it.
fn apply_edits(before: &str, edits: &Value) -> String {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("a.txt");
    fs::write(&file, before).unwrap();
    let mut server = Server::start();
    let mut args = json!({"edits": edits, "paths": [dir.path()]});
    let preview = server.call_tool("recast_preview", args.clone());
    assert_eq!(fs::read_to_string(&file).unwrap(), before, "{preview}");
    let report: Value = serde_json::from_str(&contents(&preview)[0]).unwrap();
    args["expect"] = report["digest"].clone();
    contents(&server.call_tool("recast_apply", args));
    fs::read_to_string(&file).unwrap()
}

/// The type and the message of the error for an apply of `edits` beside
/// `more`, which must write nothing.
fn refuse_edits(before: &str, edits: Value, more: Value) -> (String, String) {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("a.txt");
    fs::write(&file, before).unwrap();
    let mut args = json!({"edits": edits, "paths": [dir.path()]});
    args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    let reply = Server::start().call_tool("recast_apply", args);
    assert_eq!(fs::read_to_string(&file).unwrap(), before, "{reply}");
    let (error_type, message, _) = error_of(&reply);
    (error_type, message)
}

#[test]
fn several_edits_read_the_original_text_each_with_its_own_options() {
    let swap =
        [json!({"pattern": "a", "replacement": "b"}), json!({"pattern": "b", "replacement": "a"})];
    assert_eq!(apply_edits("a b a\n", &json!(swap)), "b a b\n");
    let swapped_order = [&swap[1], &swap[0]];
    assert_eq!(apply_edits("a b a\n", &json!(swapped_order)), "b a b\n");

    let edits = json!([
        {"pattern": "f(x)", "replacement": "$1", "literal": true},
        {"pattern": "id", "replacement": "key", "word": true},
        {"pattern": "todo", "replacement": "", "ignore_case": true},
        {"pattern": "v(\\d)", "replacement": "v${1}0", "allow_non_convergent": true},
        {"pattern": "absent", "replacement": "x", "at_least": 0},
    ]);
    assert_eq!(apply_edits("f(x) id idle TODO v1\n", &edits), "$1 key idle  v10\n");
}

#[test]
fn edits_that_overlap_are_refused_and_edits_that_touch_are_made() {
    let edits = |first: &str, second: &str| {
        json!([
            {"pattern": first, "replacement": "X"},
            {"pattern": "absent", "replacement": "", "at_least": 0},
            {"pattern": second, "replacement": "Y"},
        ])
    };
    assert_eq!(apply_edits("a-b\n", &edits("a-", "b")), "XY\n");

    let (error_type, message) = refuse_edits("a-b-c\n", edits("a-b", "b-c"), json!({}));
    assert_eq!(error_type, "batch_conflict", "{message}");
    assert!(
        message.contains("/a.txt: `a-b-c` would become `X-c` under edit 1 and `a-Y` under edit 3")
    );
    // The same edit twice is a mistake in the list.
    let twice = json!({"pattern": "a", "replacement": "X"});
    let (error_type, message) = refuse_edits("a\n", json!([twice, twice]), json!({}));
    assert_eq!(error_type, "batch_conflict", "{message}");
}

#[test]
fn an_edit_that_cannot_be_made_is_named_with_its_reason() {
    let first = json!({"pattern": "old", "replacement": "new"});
    for (edit, expected_type, reason) in [
        (
            json!({"pattern": "Old", "replacement": "x"}),
            "too_few_matches",
            "found 0, required at least 1",
        ),
        (
            json!({"pattern": "text", "replacement": "x", "at_least": 2}),
            "too_few_matches",
            "found 1, required at least 2",
        ),
        (json!({"pattern": "text", "replacement": "texts"}), "non_convergent_replacement", "a.txt"),
        (json!({"pattern": "(", "replacement": "x"}), "invalid_regex", "unclosed group"),
    ] {
        // The exception of one edit is not one for the other.
        let mut lenient = first.clone();
        lenient["allow_non_convergent"] = json!(true);
        let (error_type, message) = refuse_edits("old text\n", json!([lenient, edit]), json!({}));
        assert_eq!(error_type, expected_type, "{message}");
        assert!(message.starts_with("edit 2: "), "{message}");
        assert!(message.contains(reason), "{message}");
    }
}

#[test]
fn edits_beside_an_argument_they_replace_and_wrong_edits_are_refused() {
    let edit = json!({"pattern": "old", "replacement": "new"});
    for (name, value) in [
        ("pattern", json!("old")),
        ("replacement", json!("new")),
        ("script_source", json!("whole")),
        ("script_path", json!("x.rhai")),
        ("literal", json!(true)),
        ("word", json!(true)),
        ("ignore_case", json!(true)),
        ("single_line", json!(true)),
        ("allow_non_convergent", json!(true)),
    ] {
        let (error_type, message) = refuse_edits("old\n", json!([edit]), json!({name: value}));
        assert_eq!(error_type, "invalid_arguments", "{message}");
        assert!(message.contains(&format!("`{name}`")), "{message}");
    }
    for (edits, named) in [
        (json!([]), "`edits` is empty"),
        (json!([{"pattern": "old"}]), "`replacement`"),
        (json!([{"pattern": "old", "replacement": "new", "wrod": true}]), "`wrod`"),
    ] {
        let (error_type, message) = refuse_edits("old\n", edits, json!({}));
        assert_eq!(error_type, "invalid_arguments", "{message}");
        assert!(message.contains(named), "{message}");
    }
}

/// Without a replacement, every match was deleted and the call succeeded.
#[test]
fn a_replacement_that_is_not_given_is_refused_and_an_empty_one_deletes() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("a.txt");
    fs::write(&file, "old line\n").unwrap();
    let call = |replacement: Option<Value>| {
        let mut args = json!({"pattern": "old ", "paths": [dir.path()]});
        if let Some(replacement) = replacement {
            args["replacement"] = replacement;
        }
        args
    };

    let mut server = Server::start();
    for tool in ["recast_preview", "recast_apply"] {
        for args in [call(None), call(Some(Value::Null))] {
            let reply = server.call_tool(tool, args);
            assert_eq!(fs::read_to_string(&file).unwrap(), "old line\n", "{tool}: {reply}");
            let (error_type, message, remedies) = error_of(&reply);
            assert_eq!(
                (error_type.as_str(), remedies.len()),
                ("invalid_arguments", 0),
                "{message}"
            );
            assert!(message.contains("`replacement` is missing"), "{tool}: {message}");
        }
        contents(&server.call_tool(tool, call(Some(json!("")))));
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), "line\n");
}

/// A misspelled `replacement` deleted every match, and a misspelled `paths`
/// searched the whole working folder. Neither said a word.
#[test]
fn every_mcp_tool_refuses_and_names_an_argument_it_does_not_have() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("a.rs");
    fs::write(&file, WRITE_MODE_SOURCE).unwrap();

    let mut server = Server::start_in(dir.path());
    for tool in tool_names(&mut server) {
        let valid = match tool.as_str() {
            "recast_search" => json!({"pattern": "Widget", "paths": [dir.path()]}),
            _ => write_mode_args(&tool, dir.path()),
        };
        let mut calls = vec![];
        for (right, wrong) in [("replacement", "replcement"), ("paths", "pahts")] {
            let mut args = valid.clone();
            let value = args.as_object_mut().unwrap().remove(right).unwrap_or(json!("x"));
            args[wrong] = value;
            calls.push((wrong, "`globs`", args));
        }
        if tool == "recast_batch" {
            let mut args = valid.clone();
            args["rewrites"][0]["pahts"] = json!(["src"]);
            calls.push(("pahts", "`rename`", args));
        }
        for (wrong, own, mut args) in calls {
            set_apply(&tool, &mut args);
            let reply = server.call_tool(&tool, args);
            assert_eq!(fs::read_to_string(&file).unwrap(), WRITE_MODE_SOURCE, "{tool}: {reply}");
            let (error_type, message, remedies) = error_of(&reply);
            assert_eq!(
                (error_type.as_str(), remedies.len()),
                ("invalid_arguments", 0),
                "{message}"
            );
            assert!(message.contains(&format!("`{wrong}`")), "{tool}: {message}");
            assert!(message.contains(own), "{tool} does not list its own: {message}");
        }
    }
}

/// These errors had a message and nothing for a program to read.
#[test]
fn every_call_with_arguments_that_do_not_fit_together_is_invalid_arguments() {
    let mut server = Server::start();
    let both = json!({"lang": "rust", "query": "(identifier) @a", "ast_pattern": "f()"});
    let with_template = |mut args: Value| {
        args["template"] = json!("");
        args
    };
    for (tool, args, named) in [
        ("recast_apply", json!({"replacement": "x"}), "`pattern`"),
        ("recast_apply", json!({"pattern": "x", "replacement": "y", "paths": "src"}), "\"src\""),
        (
            "recast_preview",
            json!({"pattern": "x", "script_source": "\"y\"", "script_path": "y.rhai"}),
            "`script_path`",
        ),
        ("recast_structural", with_template(both.clone()), "`ast_pattern`"),
        ("recast_structural", with_template(json!({"lang": "rust"})), "`ast_pattern`"),
        ("recast_search", both, "`ast_pattern`"),
        ("recast_search", json!({"lang": "rust"}), "`ast_pattern`"),
        ("recast_search", json!({}), "`pattern`"),
    ] {
        let reply = server.call_tool(tool, args);
        let data = json!({"kind": "invalid_arguments", "remedies": []});
        assert_eq!(reply["error"]["data"], data, "{tool}: {reply}");
        let (_, message, _) = error_of(&reply);
        assert!(message.contains(named), "{tool}: {message}");
    }
}

const TOOLS: [&str; 6] = [
    "recast_preview",
    "recast_apply",
    "recast_rename",
    "recast_batch",
    "recast_structural",
    "recast_search",
];

/// A call of `tool` that finds something in [`WRITE_MODE_SOURCE`] and writes
/// if the tool can.
fn call_args(tool: &str, path: &std::path::Path) -> Value {
    let mut args = match tool {
        "recast_search" => json!({"pattern": "Widget", "paths": [path]}),
        _ => write_mode_args(tool, path),
    };
    set_apply(tool, &mut args);
    args
}

/// `work` is allowed, `out` and `workshop` are not. `work/file` holds a link to
/// a file in `out`, and `work/folder` one to the folder.
fn folders_with_links_out() -> TempDir {
    let dir = TempDir::new().unwrap();
    for file in ["work/a.rs", "work/file/a.rs", "work/folder/a.rs", "out/b.rs", "workshop/c.rs"] {
        let file = dir.path().join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, WRITE_MODE_SOURCE).unwrap();
    }
    for (link, target) in [("file/link.rs", "../../out/b.rs"), ("folder/link", "../../out")] {
        std::os::unix::fs::symlink(target, dir.path().join("work").join(link)).unwrap();
    }
    dir
}

/// The server changed a file outside its folder when given an absolute path.
#[test]
fn every_mcp_tool_refuses_a_path_that_leads_out_of_its_roots() {
    for tool in TOOLS {
        let dir = folders_with_links_out();
        let work = fs::canonicalize(dir.path().join("work")).unwrap();
        let mut server = Server::start_with_roots(&work, &["."]);
        let absolute = dir.path().join("out/b.rs");
        for (path, follow_symlinks, named) in [
            (absolute.to_str().unwrap(), false, absolute.to_str().unwrap()),
            ("../out", false, "../out"),
            ("../workshop", false, "../workshop"),
            ("folder/../../out/b.rs", false, "folder/../../out/b.rs"),
            ("file/link.rs", false, "file/link.rs"),
            ("folder/link", false, "folder/link"),
            ("../out/*.rs", false, "../out"),
            ("folder/link/*.rs", false, "folder/link"),
            ("file", true, "file/link.rs"),
            ("folder", true, "folder/link"),
            ("fol*", true, "folder/link"),
        ] {
            let mut args = call_args(tool, path.as_ref());
            args["follow_symlinks"] = json!(follow_symlinks);
            let (error_type, message, remedies) = error_of(&server.call_tool(tool, args));
            let refusal = ("outside_allowed_roots", 0);
            assert_eq!((error_type.as_str(), remedies.len()), refusal, "{tool} {path}: {message}");
            assert!(message.contains(named), "{tool} {path}: {message}");
            let allowed = format!("the allowed folders: {}", work.display());
            assert!(message.ends_with(&allowed), "{tool} {path}: {message}");
        }
        for file in ["out/b.rs", "workshop/c.rs", "work/file/a.rs", "work/folder/a.rs"] {
            let text = fs::read_to_string(dir.path().join(file)).unwrap();
            assert_eq!(text, WRITE_MODE_SOURCE, "{tool} changed {file}");
        }

        // A link that is not followed is no problem, and neither is a `..`
        // that stays inside.
        for path in [".", "folder/../file", "f*/a.rs", work.to_str().unwrap()] {
            let mut args = call_args(tool, path.as_ref());
            args["at_least"] = json!(0);
            let reply = server.call_tool(tool, args);
            assert!(reply.get("error").is_none(), "{tool} {path}: {reply}");
        }
    }
}

#[test]
fn every_mcp_tool_refuses_its_default_path_in_a_folder_outside_its_roots() {
    let dir = folders_with_links_out();
    let mut server = Server::start_with_roots(&dir.path().join("out"), &["../work"]);
    for tool in TOOLS.into_iter().filter(|tool| *tool != "recast_batch") {
        for paths in [None, Some(json!([]))] {
            let mut args = call_args(tool, ".".as_ref());
            args.as_object_mut().unwrap().remove("paths");
            if let Some(paths) = paths {
                args["paths"] = paths;
            }
            let (error_type, message, _) = error_of(&server.call_tool(tool, args));
            assert_eq!(error_type, "outside_allowed_roots", "{tool}: {message}");
        }
    }
    let text = fs::read_to_string(dir.path().join("out/b.rs")).unwrap();
    assert_eq!(text, WRITE_MODE_SOURCE);
}

#[test]
fn a_batch_with_one_rule_outside_the_roots_writes_nothing() {
    let dir = folders_with_links_out();
    let mut server = Server::start_with_roots(&dir.path().join("work"), &["."]);
    let rule = |path: &str| json!({"paths": [path], "rename": {"Widget": "Gadget"}});
    let args = json!({"rewrites": [rule("a.rs"), rule("../out")], "apply": true});
    let (error_type, message, _) = error_of(&server.call_tool("recast_batch", args));
    assert_eq!(error_type, "outside_allowed_roots", "{message}");
    for file in ["work/a.rs", "out/b.rs"] {
        let text = fs::read_to_string(dir.path().join(file)).unwrap();
        assert_eq!(text, WRITE_MODE_SOURCE, "{file}");
    }
}

/// The script outside does not compile, so reading it would be another error.
#[test]
fn a_script_file_outside_the_roots_is_not_read() {
    let dir = folders_with_links_out();
    fs::write(dir.path().join("out/script.rhai"), "not a script (").unwrap();
    fs::write(dir.path().join("work/script.rhai"), "\"Gadget\"").unwrap();
    let mut server = Server::start_with_roots(&dir.path().join("work"), &["."]);
    for tool in ["recast_preview", "recast_apply"] {
        let args = |script| json!({"pattern": "Widget", "script_path": script, "paths": ["a.rs"]});
        for script in ["../out/script.rhai", "folder/link/script.rhai"] {
            let (error_type, message, _) = error_of(&server.call_tool(tool, args(script)));
            assert_eq!(error_type, "outside_allowed_roots", "{tool}: {message}");
            assert!(message.contains(script), "{tool}: {message}");
        }
        let reply = server.call_tool(tool, args("script.rhai"));
        assert!(reply.get("error").is_none(), "{tool}: {reply}");
    }
    assert!(fs::read_to_string(dir.path().join("work/a.rs")).unwrap().contains("Gadget"));
}

#[test]
fn a_link_from_one_root_to_another_is_followed() {
    let dir = folders_with_links_out();
    let mut server = Server::start_with_roots(&dir.path().join("work"), &[".", "../out"]);
    let args = json!({"pattern": "Widget", "paths": ["folder"], "follow_symlinks": true});
    let reply = server.call_tool("recast_search", args);
    let report: Value = serde_json::from_str(&contents(&reply)[0]).unwrap();
    assert_eq!(report["files_scanned"], 2, "{report}");
}

#[test]
fn types_leave_hidden_files_out_unless_they_are_asked_for() {
    let dir = TempDir::new().unwrap();
    for name in ["a.rs", ".h.rs"] {
        fs::write(dir.path().join(name), "foo\n").unwrap();
    }
    let mut server = Server::start_in(dir.path());
    let mut apply = |new: &str, hidden: bool| {
        let args = json!({
            "pattern": "foo|bar", "replacement": new, "types": ["rust"], "hidden": hidden,
        });
        let reply = server.call_tool("recast_apply", args);
        assert!(reply.get("error").is_none(), "{reply}");
        ["a.rs", ".h.rs"].map(|name| fs::read_to_string(dir.path().join(name)).unwrap())
    };
    assert_eq!(apply("one", false), ["one\n", "foo\n"]);
    fs::write(dir.path().join("a.rs"), "foo\n").unwrap();
    assert_eq!(apply("two", true), ["two\n", "two\n"]);
}

/// A structural rewrite was never checked for growth, and took every file.
#[test]
fn a_structural_call_refuses_growth_and_takes_the_files_of_its_language() {
    let dir = TempDir::new().unwrap();
    for name in ["a.rs", "b.txt"] {
        fs::write(dir.path().join(name), "fn a() {}\n").unwrap();
    }
    let text = |name: &str| fs::read_to_string(dir.path().join(name)).unwrap();
    let mut server = Server::start_in(dir.path());
    let mut args = json!({
        "lang": "rust", "ast_pattern": "fn $NAME() {}", "template": "fn ${NAME}_v2() {}",
        "apply": true,
    });
    let (error_type, message, remedies) =
        error_of(&server.call_tool("recast_structural", args.clone()));
    assert_eq!(error_type, "non_convergent_replacement", "{message}");
    assert_eq!(remedies, ["allow_non_convergent"]);
    assert_eq!(text("a.rs"), "fn a() {}\n");

    args["allow_non_convergent"] = json!(true);
    let reply = server.call_tool("recast_structural", args);
    assert!(reply.get("error").is_none(), "{reply}");
    assert_eq!((text("a.rs"), text("b.txt")), ("fn a_v2() {}\n".into(), "fn a() {}\n".into()));

    let mut files_searched = |types: Value| {
        let args = json!({"lang": "rust", "ast_pattern": "fn $NAME() {}", "types": types});
        let reply = server.call_tool("recast_search", args);
        let report: Value = serde_json::from_str(&contents(&reply)[0]).unwrap();
        report["files"][0]["path"].as_str().unwrap().to_owned()
    };
    assert_eq!(files_searched(json!([])), "./a.rs");
    assert_eq!(files_searched(json!(["txt"])), "./b.txt");
}

/// A server that ignored a wrong argument would run without the limit.
#[test]
fn a_server_with_a_wrong_argument_does_not_start() {
    let dir = folders_with_links_out();
    for (args, named) in [
        (["--root", "missing"], "missing: No such file or directory"),
        (["--root", "a.rs"], "a.rs: Not a directory"),
        (["--rot", "."], "'--rot'"),
    ] {
        let run = Command::new(env!("CARGO_BIN_EXE_recast-mcp"))
            .current_dir(dir.path().join("work"))
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let stderr = String::from_utf8(run.stderr).unwrap();
        assert!(!run.status.success(), "{args:?}: {stderr}");
        assert!(stderr.contains(named), "{args:?}: {stderr}");
        assert!(run.stdout.is_empty(), "{args:?}");
    }
}
