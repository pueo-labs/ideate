//! Local, read-only MCP transport. Only validated arguments reach the in-process CLI.
use serde_json::{Value, json};
use std::io::{BufRead, Read, Write};

const MAX_LINE: u64 = 65_536;
const MAX_PAYLOAD: usize = 2 * 1024 * 1024;
const MODERN: &str = "2026-07-28";
const LEGACY: &str = "2025-11-25";
const VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const CAPS: &str = "io.modelcontextprotocol/clientCapabilities";
const HINT: &str = "Ideate deals cards for games, apps, tools, services and devices. A card is raw material: a kind of project and two concepts that do not belong together. Start with ideate_roll. Use ideate_brief to develop a concept where every ingredient contributes to one coherent experience. Stop at the idea. Do not implement it. The same seed always gives the same cards, so pass the same seed, index and filters to ideate_brief to get one back. Nothing here writes, spends or goes online.";
const START_OPTIONS: &[&str] = &["name", "language", "platform", "stack", "constraint"];

const TOOLS: &[(&str, &str, &[&str])] = &[
    (
        "roll",
        "Generate a batch of ideas offline.",
        &[
            "seed",
            "pair",
            "index",
            "kind",
            "count",
            "platform",
            "language",
            "tone",
            "era",
            "family",
            "topic",
            "runs",
            "scope",
            "die",
            "prefer",
            "favorites",
            "exclude",
            "stack",
            "start",
            "capability",
        ],
    ),
    (
        "hunt",
        "Search a bounded set of candidate ideas.",
        &[
            "seed",
            "kind",
            "index",
            "platform",
            "language",
            "tone",
            "era",
            "family",
            "topic",
            "runs",
            "scope",
            "die",
            "prefer",
            "favorites",
            "exclude",
            "stack",
            "start",
            "capability",
            "max_attempts",
        ],
    ),
    (
        "routes",
        "List available implementation routes, or pass priority (e.g. auto or minimal-setup,offline) for offline evidence and trade-off decision support.",
        &[
            "kind",
            "platform",
            "language",
            "stack",
            "capability",
            "era",
            "family",
            "runs",
            "priority",
        ],
    ),
    (
        "brief",
        "Draft a local brief. Set lab to auto for offline hypotheses or supply two comma-separated concept IDs for a custom pair.",
        &[
            "lab",
            "pair",
            "seed",
            "index",
            "kind",
            "platform",
            "language",
            "tone",
            "era",
            "family",
            "topic",
            "runs",
            "scope",
            "die",
            "prefer",
            "favorites",
            "exclude",
            "stack",
            "start",
            "capability",
        ],
    ),
];

fn range(field: &str) -> Option<(u64, u64)> {
    match field {
        "seed" => Some((0, u64::MAX)),
        "count" => Some((1, 100)),
        "index" => Some((0, u64::MAX)),
        "max_attempts" => Some((1, 1_000_000)),
        _ => None,
    }
}

fn tools() -> Value {
    let mut tools = Vec::new();
    for &(name, description, fields) in TOOLS {
        let mut properties = json!({});
        for &field in fields {
            properties[field] = if let Some((min, max)) = range(field) {
                json!({"type":"integer","minimum":min,"maximum":max})
            } else if field == "start" {
                json!({"type":"string","enum":START_OPTIONS})
            } else if field == "runs" {
                json!({"type":"string","enum":["local","cloud"]})
            } else if field == "topic" {
                let topics: Vec<_> = crate::engine::topics().into_iter().collect();
                json!({"type":"string","enum":topics,"description":"What it is for"})
            } else {
                json!({"type":"string","maxLength":128,"pattern":"^[a-z0-9][a-z0-9-]*(,[a-z0-9][a-z0-9-]*)*$"})
            };
        }
        tools.push(json!({
            "name":format!("ideate_{name}"),"description":description,
            "inputSchema":{"type":"object","properties":properties,"additionalProperties":false},
            "outputSchema":{"type":"object","properties":{"data":{"type":["object","array"]}},
                "required":["data"],"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"openWorldHint":false}
        }));
    }
    json!({"tools":tools})
}

fn arguments(params: &Value) -> Result<Vec<String>, &'static str> {
    let name = params["name"]
        .as_str()
        .and_then(|x| x.strip_prefix("ideate_"))
        .ok_or("Missing tool name or unknown tool")?;
    let &(_, _, allowed) = TOOLS.iter().find(|t| t.0 == name).ok_or("Unknown tool")?;
    let mut args = vec![name.to_owned(), "--format".into(), "json".into()];
    let Some(fields) = params.get("arguments") else {
        return Ok(args);
    };
    for (key, value) in fields.as_object().ok_or("Expected an arguments object")? {
        if !allowed.contains(&key.as_str()) {
            return Err("Unexpected argument");
        }
        let text = if let Some((min, max)) = range(key) {
            value
                .as_u64()
                .filter(|n| (min..=max).contains(n))
                .ok_or("Expected an integer in the advertised range")?
                .to_string()
        } else {
            let list = value.as_str().ok_or("Expected a selector string")?;
            if key == "start" && !START_OPTIONS.contains(&list) {
                return Err("Expected name, language, platform, stack or constraint");
            }
            if list.len() > 128
                || list.split(',').any(|s| {
                    s.is_empty()
                        || s.starts_with('-')
                        || !s
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                })
            {
                return Err("Expected lowercase identifiers separated by commas");
            }
            list.to_owned()
        };
        args.extend([format!("--{}", key.replace('_', "-")), text]);
    }
    Ok(args)
}

fn call(params: &Value) -> Result<Value, &'static str> {
    let args = arguments(params)?;
    Ok(tool_result(crate::dispatch(&args)))
}

fn tool_result(response: Result<String, String>) -> Value {
    let error = |message: &str| json!({"isError":true,"content":[{"type":"text","text":message}]});
    let text = match response {
        Err(message) => return error(&message),
        Ok(text) if text.len() > MAX_PAYLOAD => {
            return error("Result too large. Narrow the search.");
        }
        Ok(text) => text,
    };
    match serde_json::from_str::<Value>(&text) {
        Ok(payload) if payload.is_object() || payload.is_array() => {
            // Legacy clients expect an object even when the CLI returns an array.
            let content = json!({"data":payload});
            json!({"structuredContent":content,"content":[{"type":"text","text":content.to_string()}]})
        }
        _ => error("CLI did not return a JSON object or array"),
    }
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}

fn handle(request: Value, initialized: &mut bool) -> Option<Value> {
    let id = &request["id"];
    let method = request["method"].as_str();
    if request["jsonrpc"] != "2.0" || method.is_none() {
        return Some(error(&Value::Null, -32600, "Invalid request"));
    }
    request.get("id")?; // Notifications never dispatch CLI commands.
    if !(id.is_string() || id.is_i64() || id.is_u64()) {
        return Some(error(&Value::Null, -32600, "Invalid request ID"));
    }
    let method = method?;
    let params = &request["params"];
    if request.get("params").is_some() && !params.is_object() {
        return Some(error(id, -32602, "Expected an object"));
    }
    let info = json!({"name":"ideate","version":env!("CARGO_PKG_VERSION")});
    let meta = &params["_meta"];
    let modern = meta.get(VERSION).is_some() || method == "server/discover";
    if modern {
        let Some(version) = meta[VERSION].as_str() else {
            return Some(error(id, -32602, "Missing protocol version"));
        };
        if version != MODERN {
            let mut response = error(id, -32022, "Unsupported protocol version");
            response["error"]["data"] = json!({"requested":version,"supported":[MODERN]});
            return Some(response);
        }
        if !meta[CAPS].is_object() {
            return Some(error(id, -32602, "Missing client capabilities"));
        }
    } else if !*initialized && !matches!(method, "initialize" | "ping") {
        return Some(error(
            id,
            -32602,
            "Supply MCP request metadata or initialize a legacy client",
        ));
    }
    let mut result = match method {
        "initialize" if !modern => {
            if !params["protocolVersion"].is_string() {
                return Some(error(id, -32602, "Expected protocolVersion"));
            }
            *initialized = true;
            json!({"protocolVersion":LEGACY,"serverInfo":info,"capabilities":{"tools":{}},"instructions":HINT})
        }
        "server/discover" => {
            json!({"supportedVersions":[MODERN],"capabilities":{"tools":{}},"instructions":HINT})
        }
        "ping" => json!({}),
        "tools/list" => tools(),
        "tools/call" => match call(params) {
            Ok(value) => value,
            Err(message) => return Some(error(id, -32602, message)),
        },
        _ => return Some(error(id, -32601, "Method not found")),
    };
    if modern {
        if matches!(method, "server/discover" | "tools/list") {
            // Required since 2026-07-28. Nothing here is personal, and it only changes with a
            // new version of Ideate.
            result["ttlMs"] = json!(300_000);
            result["cacheScope"] = json!("public");
        }
        result["resultType"] = json!("complete");
        result["_meta"] = json!({"io.modelcontextprotocol/serverInfo":info});
    }
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}

pub fn serve(mut input: impl BufRead, mut output: impl Write) -> Result<(), String> {
    let mut initialized = false;
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = input
            .by_ref()
            .take(MAX_LINE + 1)
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        if read == 0 {
            return Ok(());
        }
        let reply = if read as u64 > MAX_LINE {
            if !line.ends_with(b"\n") {
                input.skip_until(b'\n').map_err(|e| e.to_string())?;
            }
            Some(error(&Value::Null, -32600, "Message too large"))
        } else {
            match serde_json::from_slice(&line) {
                Ok(request) => handle(request, &mut initialized),
                Err(_) => Some(error(&Value::Null, -32700, "Parse error")),
            }
        };
        if let Some(value) = reply {
            serde_json::to_writer(&mut output, &value).map_err(|e| e.to_string())?;
            output
                .write_all(b"\n")
                .and_then(|_| output.flush())
                .map_err(|e| e.to_string())?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(data: &str) -> Vec<Value> {
        let mut out = Vec::new();
        serve(data.as_bytes(), &mut out).unwrap();
        String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|s| serde_json::from_str(s).unwrap())
            .collect()
    }

    #[test]
    fn lab_replays_in_read_only_brief() {
        for pair in ["auto", "surfing,vampires", "peanut-butter,ants"] {
            let request = json!({"name":"ideate_brief","arguments":{"seed":332,"kind":"game","family":"grid","platform":"c64","lab":pair}});
            let reply = call(&request).unwrap();
            let output = crate::dispatch(
                &[
                    "brief",
                    "--kind",
                    "game",
                    "--family",
                    "grid",
                    "--platform",
                    "c64",
                    "--seed",
                    "332",
                    "--lab",
                    pair,
                    "--format",
                    "json",
                ]
                .map(String::from),
            )
            .unwrap();
            assert_eq!(
                reply["structuredContent"]["data"],
                serde_json::from_str::<Value>(&output).unwrap()
            );
        }
        assert!(arguments(&json!({"name":"ideate_roll","arguments":{"lab":"auto"}})).is_err());
    }

    #[test]
    fn execution_errors_are_tool_results() {
        for invalid in [
            Ok("ABC".into()),
            Ok("null".into()),
            Err("No matches".into()),
            Ok("x".repeat(MAX_PAYLOAD + 1)),
        ] {
            assert_eq!(tool_result(invalid)["isError"], true);
        }
        let success = tool_result(Ok(r#"{"seed":23}"#.into()));
        let decoded: Value =
            serde_json::from_str(success["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(success["structuredContent"], decoded);
    }

    #[test]
    fn malformed_requests_do_not_run_tools() {
        for (params, code) in [
            (json!({"id":false,"method":"ping"}), -32600),
            (json!({"id":1,"method":"ping","params":[]}), -32602),
            (json!({"id":2,"method":"tools/list"}), -32602),
            (json!({"id":3,"method":"initialize"}), -32602),
            (json!({"id":4,"method":"server/discover"}), -32602),
            (
                json!({"id":5,"method":"tools/call","params":{"_meta":{(VERSION):MODERN,(CAPS):{}},"name":"ideate_publish"}}),
                -32602,
            ),
        ] {
            let mut request = params;
            request["jsonrpc"] = json!("2.0");
            assert_eq!(handle(request, &mut false).unwrap()["error"]["code"], code);
        }
    }

    #[test]
    fn modern_requests_are_independent() {
        let mut request = json!({"jsonrpc":"2.0","method":"server/discover","id":"d","params":{"_meta":{(VERSION):MODERN,(CAPS):{}}}});
        let result = handle(request.clone(), &mut false).unwrap();
        assert_eq!(result["result"]["supportedVersions"][0], MODERN);
        assert_eq!(result["result"]["resultType"], "complete");
        // Codex 0.179 refuses to connect when any field the schema requires is missing.
        let mut list = request.clone();
        list["method"] = json!("tools/list");
        let list = handle(list, &mut false).unwrap();
        for reply in [&result, &list] {
            assert!(reply["result"]["ttlMs"].is_u64());
            assert_eq!(reply["result"]["cacheScope"], "public");
            assert_eq!(reply["result"]["resultType"], "complete");
        }
        request["params"]["_meta"][VERSION] = json!("1900-01-01");
        assert_eq!(
            handle(request.clone(), &mut false).unwrap()["error"]["code"],
            -32022
        );
        request["params"]["_meta"] = json!({(VERSION):MODERN});
        assert_eq!(
            handle(request, &mut false).unwrap()["error"]["code"],
            -32602
        );
    }

    #[test]
    fn legacy_session_and_json_parity() {
        let replies = run(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","clientInfo":{"name":"test","version":"1"},"capabilities":{}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"ideate_roll","arguments":{"seed":23,"kind":"game","count":3}}}
{"jsonrpc":"2.0","id":4,"method":"delete"}
"#,
        );
        assert_eq!(replies.len(), 4);
        assert_eq!(replies[0]["result"]["protocolVersion"], LEGACY);
        assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(), 4);
        let expected = crate::dispatch(
            &[
                "roll", "--format", "json", "--seed", "23", "--kind", "game", "--count", "3",
            ]
            .map(String::from),
        )
        .unwrap();
        let payload: Value = serde_json::from_str(&expected).unwrap();
        assert_eq!(replies[2]["result"]["structuredContent"]["data"], payload);
        assert_eq!(replies[3]["error"]["code"], -32601);
    }

    #[test]
    fn hunt_bounds_and_selectors_match_schema() {
        let tools = tools();
        let schema = &tools["tools"][1]["inputSchema"]["properties"];
        assert_eq!(schema["max_attempts"]["maximum"], 1_000_000);
        for n in [0, 1_000_001] {
            assert!(
                arguments(&json!({"name":"ideate_hunt","arguments":{"max_attempts":n}})).is_err()
            );
        }
        for name in [
            "ideate_roll",
            "ideate_hunt",
            "ideate_brief",
            "ideate_routes",
        ] {
            let mut filters = json!({"stack":"apple-spritekit","capability":"sprites,particles"});
            if name != "ideate_routes" {
                filters["start"] = json!("constraint");
                filters["tone"] = json!("wild");
            } else {
                for invalid in [json!({"start":"prototype"}), json!({"tone":"wild"})] {
                    assert!(arguments(&json!({"name":name,"arguments":invalid})).is_err());
                }
            }
            if name == "ideate_hunt" {
                filters["max_attempts"] = json!(1_000_000);
            }
            let args = arguments(&json!({"name":name,"arguments":filters})).unwrap();
            for (key, val) in filters.as_object().unwrap() {
                let flag = format!("--{}", key.replace('_', "-"));
                let text = val
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| val.to_string());
                assert!(
                    args.windows(2)
                        .any(|pair| pair[0] == flag && pair[1] == text)
                );
                assert!(schema.get(key).is_some());
            }
        }
    }

    #[test]
    fn strict_tool_arguments() {
        for invalid in [
            json!({"count":0}),
            json!({"seed":-1}),
            json!({"format":"text"}),
            json!({"platform":"--output"}),
            json!({"language":"rust;echo"}),
            json!({"index":-1}),
            json!({"start":230}),
            json!({"start":"prototype"}),
            json!([]),
        ] {
            assert!(arguments(&json!({"name":"ideate_roll","arguments":invalid})).is_err());
        }
        assert!(arguments(&json!({"name":"ideate_review"})).is_err());
        for (name, args, flag) in [
            ("ideate_hunt", json!({"max_attempts":300}), "--max-attempts"),
            ("ideate_brief", json!({"index":0}), "--index"),
            (
                "ideate_roll",
                json!({"platform":"ios,android","language":"rust"}),
                "--language",
            ),
            ("ideate_routes", json!({}), "--format"),
        ] {
            assert!(
                arguments(&json!({"name":name,"arguments":args}))
                    .unwrap()
                    .iter()
                    .any(|s| s == flag)
            );
        }
    }

    #[test]
    fn bad_frames_do_not_break_next_message() {
        let input = format!(
            "{}\n{{\n[]\n{{\"jsonrpc\":\"2.0\",\"method\":\"ping\",\"id\":42}}\n",
            "x".repeat(MAX_LINE as usize + 8)
        );
        let replies = run(&input);
        assert_eq!(replies[0]["error"]["code"], -32600);
        assert_eq!(replies[1]["error"]["code"], -32700);
        assert_eq!(replies[2]["error"]["code"], -32600);
        assert_eq!(replies[3]["id"], 42);
    }
}
