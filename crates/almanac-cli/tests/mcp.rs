use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn almanac() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_almanac"))
}

fn fixture(name: &str) -> PathBuf {
    let mut path = almanac();
    path.pop();
    path.push("examples");
    path.push(name);
    path
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "almanac-mcp-{}-{label}-{nanos}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn generate_site(dir: &Path) -> PathBuf {
    let site = dir.join("site");
    let server = fixture("fixture_server");
    let out = Command::new(almanac())
        .args([
            "generate",
            "--site",
            site.to_str().unwrap(),
            "--domain",
            "example.com",
            "--name",
            "Example",
            "--command",
            server.to_str().unwrap(),
        ])
        .output()
        .expect("generate fixture");
    assert_eq!(
        out.status.code(),
        Some(0),
        "generate failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    site
}

fn send_mcp(requests: &[serde_json::Value]) -> Vec<serde_json::Value> {
    let mut child = Command::new(almanac())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn almanac mcp");

    {
        let stdin = child.stdin.as_mut().expect("stdin");
        for req in requests {
            writeln!(stdin, "{req}").expect("write jsonrpc");
        }
    }

    let out = child.wait_with_output().expect("wait almanac mcp");
    assert_eq!(
        out.status.code(),
        Some(0),
        "mcp stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str::<serde_json::Value>(l).expect("valid json response"))
        .collect()
}

#[test]
fn mcp_config_prints_for_all_clients() {
    for (client, needle) in [
        ("claude-code", "\"mcpServers\""),
        ("cursor", "\"mcpServers\""),
        ("gemini", "\"mcpServers\""),
        ("codex", "[mcp_servers.almanac]"),
    ] {
        let out = Command::new(almanac())
            .args(["mcp-config", client])
            .output()
            .expect("mcp-config");
        assert_eq!(out.status.code(), Some(0));
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains(needle), "missing {needle} for {client}");
    }
}

#[test]
fn mcp_server_lists_read_only_tools_and_executes_all_five() {
    let tmp = temp_dir("tools");
    let site = generate_site(&tmp);
    let site_str = site.to_str().unwrap();

    let responses = send_mcp(&[
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": "2025-11-25" }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "server/discover"
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/list"
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "validate_catalog",
                "arguments": { "site_path": site_str }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "check_drift",
                "arguments": { "site_path": site_str }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "inspect_catalog",
                "arguments": { "site_path": site_str }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": {
                "name": "explain_finding",
                "arguments": { "kind": "announced-tool-missing" }
            }
        }),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 8,
            "method": "tools/call",
            "params": {
                "name": "diff_paths",
                "arguments": { "site_path": site_str }
            }
        }),
    ]);

    // notification produces no response, so 8 responses expected
    assert_eq!(responses.len(), 8);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(responses[1]["result"]["protocolVersion"], "2026-07-28");

    let tools = responses[2]["result"]["tools"]
        .as_array()
        .expect("tools array");
    assert_eq!(tools.len(), 5);
    for tool in tools {
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        assert_eq!(tool["annotations"]["destructiveHint"], false);
        assert_eq!(tool["annotations"]["openWorldHint"], false);
    }

    assert_eq!(responses[3]["result"]["structuredContent"]["exit_code"], 0);
    assert_eq!(responses[4]["result"]["structuredContent"]["exit_code"], 0);
    assert_eq!(responses[4]["result"]["structuredContent"]["mode"], "repo");
    assert_eq!(
        responses[5]["result"]["structuredContent"]["entry_count"],
        1
    );
    assert_eq!(
        responses[6]["result"]["structuredContent"]["severity"],
        "CRITICAL"
    );
    assert_eq!(
        responses[7]["result"]["structuredContent"]["coherent"],
        true
    );

    let _ = std::fs::remove_dir_all(&tmp);
}
