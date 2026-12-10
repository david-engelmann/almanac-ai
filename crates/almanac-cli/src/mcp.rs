//! Read-only JSON-RPC 2.0 Model Context Protocol (MCP) stdio server
//! for `almanac mcp` and client configuration generator for `almanac mcp-config`.
//!
//! Reads one JSON-RPC message per line from stdin (bounded at 1 MiB) and
//! writes compact JSON responses on stdout. All five exposed tools are
//! strictly read-only (`readOnlyHint: true`, `openWorldHint: false`) and
//! perform zero filesystem writes and zero network requests.

use std::collections::BTreeMap;
use std::io::{BufRead, Read, Write};
use std::path::Path;

use almanac_core::Severity;
use almanac_core::catalog::Catalog;
use almanac_core::drift::{self, Report};
use almanac_core::trust::{self, TrustKey};
use almanac_core::validate;
use serde_json::{Value, json};

use crate::site;

/// Maximum bytes accepted for one JSON-RPC input line (1 MiB).
pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

const SUPPORTED_VERSIONS: [&str; 4] = ["2026-07-28", "2025-11-25", "2025-06-18", "2024-11-05"];
const DEFAULT_PROTOCOL_VERSION: &str = "2025-11-25";

/// Print ready-to-paste MCP client configuration for supported AI hosts.
pub fn mcp_config(client: &str) -> Result<String, String> {
    match client {
        "claude-code" | "claude" => Ok(serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "almanac": {
                    "command": "almanac",
                    "args": ["mcp"]
                }
            }
        }))
        .expect("json")),
        "cursor" => Ok(serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "almanac": {
                    "command": "almanac",
                    "args": ["mcp"]
                }
            }
        }))
        .expect("json")),
        "codex" => Ok(concat!(
            "[mcp_servers.almanac]\n",
            "command = \"almanac\"\n",
            "args = [\"mcp\"]\n",
        )
        .to_string()),
        "gemini" => Ok(serde_json::to_string_pretty(&json!({
            "mcpServers": {
                "almanac": {
                    "command": "almanac",
                    "args": ["mcp"]
                }
            }
        }))
        .expect("json")),
        other => Err(format!(
            "unknown MCP client {other} (expected claude-code, codex, cursor, or gemini)"
        )),
    }
}

fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message
        }
    })
}

fn ok_response(id: Value, result: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    })
}

fn valid_id(id: &Value) -> bool {
    match id {
        Value::String(_) => true,
        Value::Number(n) => n.as_i64().is_some() || n.as_u64().is_some() || n.as_f64().is_some(),
        _ => false,
    }
}

fn tool_result(structured: Value, is_error: bool) -> Value {
    let text = serde_json::to_string(&structured).unwrap_or_default();
    json!({
        "content": [{
            "type": "text",
            "text": text
        }],
        "structuredContent": structured,
        "isError": is_error
    })
}

fn tool_error(message: &str) -> Value {
    json!({
        "content": [{
            "type": "text",
            "text": message
        }],
        "isError": true
    })
}

fn read_only_annotations(title: &str) -> Value {
    json!({
        "title": title,
        "readOnlyHint": true,
        "destructiveHint": false,
        "idempotentHint": true,
        "openWorldHint": false
    })
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "validate_catalog",
            "description": "Validate an ARD catalog (and optional legacy ai-catalog.json) beyond schema: URN anchoring, url/data exclusivity, entry completeness, representative query counts, SHA-256 digests, dual-path coherence, and ES256 trust manifests.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "catalog_json": { "type": "string", "description": "Raw JSON string of an ard.json catalog" },
                    "legacy_json": { "type": "string", "description": "Optional raw JSON string of ai-catalog.json for dual-path coherence" },
                    "jwks_json": { "type": "string", "description": "Optional JWKS or single JWK JSON string for ES256 signature verification" },
                    "site_path": { "type": "string", "description": "Path to a site directory containing .well-known/ard.json" },
                    "file_path": { "type": "string", "description": "Path to a single catalog JSON file" },
                    "today": { "type": "string", "description": "Optional ISO date YYYY-MM-DD for expiry checks" },
                    "now_unix": { "type": "integer", "description": "Optional UNIX timestamp in seconds" }
                },
                "additionalProperties": false
            },
            "annotations": read_only_annotations("Validate ARD catalog")
        },
        {
            "name": "check_drift",
            "description": "Run an offline repo-mode three-way drift check comparing published catalog, baseline.json, and site artifacts without network access.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "site_path": { "type": "string", "description": "Path to the site directory holding .well-known/ and baseline.json" },
                    "fail_at": { "type": "string", "enum": ["critical", "major", "minor"], "description": "Minimum finding severity that exits 1 (defaults to major)" }
                },
                "required": ["site_path"],
                "additionalProperties": false
            },
            "annotations": read_only_annotations("Check repo drift")
        },
        {
            "name": "inspect_catalog",
            "description": "Summarize an ARD catalog or site directory: publisher host, announced entries (MCP, OpenAPI, A2A, skills), digest status, query counts, trust manifests, and dual-path coverage.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "catalog_json": { "type": "string", "description": "Raw JSON string of an ard.json catalog" },
                    "site_path": { "type": "string", "description": "Path to a site directory containing .well-known/ard.json" }
                },
                "additionalProperties": false
            },
            "annotations": read_only_annotations("Inspect catalog summary")
        },
        {
            "name": "explain_finding",
            "description": "Explain a specific almanac finding kind (severity, emitting module, root cause, and remediation) or list all known finding kinds when kind is omitted.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "description": "Finding kind identifier (for example announced-tool-missing)" }
                },
                "additionalProperties": false
            },
            "annotations": read_only_annotations("Explain finding kind")
        },
        {
            "name": "diff_paths",
            "description": "Compare /.well-known/ard.json and /.well-known/ai-catalog.json entries for dual-path drift, missing entries, or mismatched digests/capabilities.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "site_path": { "type": "string", "description": "Path to a site directory holding .well-known/ard.json and .well-known/ai-catalog.json" },
                    "ard_json": { "type": "string", "description": "Raw JSON string of ard.json" },
                    "ai_catalog_json": { "type": "string", "description": "Raw JSON string of ai-catalog.json" }
                },
                "additionalProperties": false
            },
            "annotations": read_only_annotations("Diff dual-path catalogs")
        }
    ])
}

fn parse_catalog_str(raw: &str, label: &str) -> Result<Catalog, String> {
    serde_json::from_str::<Catalog>(raw).map_err(|e| format!("{label} does not parse: {e}"))
}

fn resolve_single_catalog(args: &Value) -> Result<(Catalog, bool), String> {
    if let Some(raw) = args.get("catalog_json").and_then(|v| v.as_str()) {
        return Ok((parse_catalog_str(raw, "catalog_json")?, false));
    }
    if let Some(file_path) = args.get("file_path").and_then(|v| v.as_str()) {
        return Ok((site::read_catalog_file(Path::new(file_path))?, false));
    }
    if let Some(site_path) = args.get("site_path").and_then(|v| v.as_str()) {
        let dir = Path::new(site_path);
        let ard = site::read_catalog_file(&dir.join(".well-known/ard.json"))?;
        let legacy_present = dir.join(".well-known/ai-catalog.json").exists();
        return Ok((ard, legacy_present));
    }
    Err("provide catalog_json, file_path, or site_path".into())
}

fn tool_validate_catalog(args: &Value) -> Value {
    let today = args
        .get("today")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(site::today_utc_string);
    let now_unix = args
        .get("now_unix")
        .and_then(|v| v.as_i64())
        .unwrap_or_else(site::now_unix_seconds);

    let keys: Vec<TrustKey> = match args.get("jwks_json").and_then(|v| v.as_str()) {
        Some(raw) => match serde_json::from_str::<Value>(raw) {
            Ok(doc) => trust::trust_keys_from_jwks(&doc),
            Err(e) => return tool_error(&format!("jwks_json does not parse: {e}")),
        },
        None => Vec::new(),
    };

    let (published, legacy): (Catalog, Option<Catalog>) =
        if let Some(raw) = args.get("catalog_json").and_then(|v| v.as_str()) {
            let published = match parse_catalog_str(raw, "catalog_json") {
                Ok(c) => c,
                Err(e) => return tool_error(&e),
            };
            let legacy = match args.get("legacy_json").and_then(|v| v.as_str()) {
                Some(lraw) => match parse_catalog_str(lraw, "legacy_json") {
                    Ok(c) => Some(c),
                    Err(e) => return tool_error(&e),
                },
                None => None,
            };
            (published, legacy)
        } else if let Some(file_path) = args.get("file_path").and_then(|v| v.as_str()) {
            match site::read_catalog_file(Path::new(file_path)) {
                Ok(c) => (c, None),
                Err(e) => return tool_error(&e),
            }
        } else if let Some(site_path) = args.get("site_path").and_then(|v| v.as_str()) {
            let dir = Path::new(site_path);
            let published = match site::read_catalog_file(&dir.join(".well-known/ard.json")) {
                Ok(c) => c,
                Err(e) => return tool_error(&e),
            };
            let legacy_path = dir.join(".well-known/ai-catalog.json");
            let legacy = if legacy_path.exists() {
                match site::read_catalog_file(&legacy_path) {
                    Ok(c) => Some(c),
                    Err(e) => return tool_error(&e),
                }
            } else {
                None
            };
            (published, legacy)
        } else {
            return tool_error("provide catalog_json, file_path, or site_path");
        };

    let findings = validate::validate_catalog_with_keys(
        &published,
        legacy.as_ref(),
        &today,
        now_unix,
        &keys,
        None,
    );
    let report = Report::new(findings, Severity::Major);
    let exit_code = drift::exit_code(&report.findings, Severity::Major);
    tool_result(
        json!({
            "mode": "validate",
            "exit_code": exit_code,
            "counts": report.counts,
            "fail_at": report.fail_at,
            "findings": report.findings,
        }),
        false,
    )
}

fn tool_check_drift(args: &Value) -> Value {
    let Some(site_path) = args.get("site_path").and_then(|v| v.as_str()) else {
        return tool_error("site_path is required");
    };
    let fail_at = match args.get("fail_at").and_then(|v| v.as_str()) {
        None | Some("major") => Severity::Major,
        Some("critical") => Severity::Critical,
        Some("minor") => Severity::Minor,
        Some(other) => return tool_error(&format!("unknown fail_at severity {other}")),
    };
    match site::check_repo_offline(Path::new(site_path), fail_at) {
        Ok(report) => {
            let exit_code = drift::exit_code(&report.findings, fail_at);
            tool_result(
                json!({
                    "mode": "repo",
                    "exit_code": exit_code,
                    "counts": report.counts,
                    "fail_at": report.fail_at,
                    "findings": report.findings,
                }),
                false,
            )
        }
        Err(e) => tool_error(&e),
    }
}

fn tool_inspect_catalog(args: &Value) -> Value {
    let (catalog, legacy_present) = match resolve_single_catalog(args) {
        Ok(res) => res,
        Err(e) => return tool_error(&e),
    };
    let entries: Vec<Value> = catalog
        .entries
        .iter()
        .map(|e| {
            json!({
                "identifier": e.identifier,
                "displayName": e.display_name,
                "type": e.media_type,
                "url": e.url,
                "has_data": e.data.is_some(),
                "digest": e.digest,
                "version": e.version,
                "capabilities_count": e.capabilities.len(),
                "representative_queries_count": e.representative_queries.len(),
                "has_trust_manifest": e.trust_manifest.is_some(),
                "third_party_manifests_count": e.trust_manifests.len(),
            })
        })
        .collect();
    tool_result(
        json!({
            "host": catalog.host,
            "legacy_present": legacy_present,
            "entry_count": entries.len(),
            "entries": entries,
        }),
        false,
    )
}

fn finding_catalog() -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    vec![
        (
            "announced-tool-missing",
            "CRITICAL",
            "drift.rs",
            "Catalog announces an MCP tool that the live server no longer serves.",
        ),
        (
            "unannounced-tool-served",
            "CRITICAL",
            "drift.rs",
            "Live MCP server serves a tool that the catalog never announced.",
        ),
        (
            "tool-schema-changed",
            "MAJOR",
            "drift.rs",
            "MCP tool inputSchema hash diverged from baseline.",
        ),
        (
            "tool-output-schema-changed",
            "MAJOR",
            "drift.rs",
            "MCP tool outputSchema hash diverged from baseline.",
        ),
        (
            "tool-description-changed",
            "MINOR",
            "drift.rs",
            "MCP tool description changed since baseline.",
        ),
        (
            "digest-mismatch",
            "CRITICAL",
            "drift.rs",
            "Referenced artifact bytes no longer match the catalog entry SHA-256 digest.",
        ),
        (
            "path-divergence",
            "CRITICAL / MAJOR",
            "drift.rs, validate.rs",
            "/.well-known/ard.json and /.well-known/ai-catalog.json entries differ or the legacy twin is missing.",
        ),
        (
            "legacy-only-catalog",
            "MAJOR",
            "drift.rs",
            "Site serves only /.well-known/ai-catalog.json with no /.well-known/ard.json.",
        ),
        (
            "urn-not-anchored",
            "CRITICAL",
            "drift.rs, validate.rs",
            "Entry URN publisher segment does not match the catalog host domain.",
        ),
        (
            "entry-shape",
            "CRITICAL",
            "drift.rs, validate.rs",
            "Catalog entry carries both url and data, or neither.",
        ),
        (
            "skill-content-changed",
            "MAJOR",
            "drift.rs",
            "SKILL.md content hash changed since baseline without regeneration.",
        ),
        (
            "authentication-changed",
            "MAJOR",
            "drift.rs",
            "MCP auth posture or OAuth RFC 9728/8414 metadata diverged from baseline.",
        ),
        (
            "server-unreachable",
            "CRITICAL",
            "drift.rs",
            "Announced MCP server failed its entry handshake or discover call.",
        ),
        (
            "trust-manifest-signature-invalid",
            "CRITICAL",
            "validate.rs",
            "Detached ES256 JWS signature on trust manifest failed verification.",
        ),
        (
            "trust-manifest-expired",
            "MAJOR",
            "validate.rs",
            "Trust manifest expiresAt timestamp has passed.",
        ),
        (
            "agents-json-mismatch",
            "MINOR",
            "drift.rs",
            "Site /agents.json MCP endpoints disagree with catalog entries.",
        ),
    ]
}

fn tool_explain_finding(args: &Value) -> Value {
    let entries = finding_catalog();
    if let Some(kind) = args.get("kind").and_then(|v| v.as_str()) {
        if let Some((k, sev, module, summary)) = entries.iter().find(|(k, _, _, _)| *k == kind) {
            return tool_result(
                json!({
                    "kind": k,
                    "severity": sev,
                    "module": module,
                    "summary": summary,
                    "reference": "docs/FINDINGS.md"
                }),
                false,
            );
        }
        return tool_result(
            json!({
                "kind": kind,
                "known_in_summary": false,
                "note": "Check docs/FINDINGS.md for the complete 63-kind reference table."
            }),
            false,
        );
    }
    let list: Vec<Value> = entries
        .into_iter()
        .map(|(k, sev, module, summary)| {
            json!({
                "kind": k,
                "severity": sev,
                "module": module,
                "summary": summary,
            })
        })
        .collect();
    tool_result(
        json!({
            "findings": list,
            "reference": "docs/FINDINGS.md"
        }),
        false,
    )
}

fn tool_diff_paths(args: &Value) -> Value {
    let (ard, legacy): (Catalog, Catalog) =
        if let Some(site_path) = args.get("site_path").and_then(|v| v.as_str()) {
            let dir = Path::new(site_path);
            let ard = match site::read_catalog_file(&dir.join(".well-known/ard.json")) {
                Ok(c) => c,
                Err(e) => return tool_error(&e),
            };
            let legacy = match site::read_catalog_file(&dir.join(".well-known/ai-catalog.json")) {
                Ok(c) => c,
                Err(e) => return tool_error(&e),
            };
            (ard, legacy)
        } else if let (Some(a), Some(b)) = (
            args.get("ard_json").and_then(|v| v.as_str()),
            args.get("ai_catalog_json").and_then(|v| v.as_str()),
        ) {
            let ard = match parse_catalog_str(a, "ard_json") {
                Ok(c) => c,
                Err(e) => return tool_error(&e),
            };
            let legacy = match parse_catalog_str(b, "ai_catalog_json") {
                Ok(c) => c,
                Err(e) => return tool_error(&e),
            };
            (ard, legacy)
        } else {
            return tool_error("provide site_path or both ard_json and ai_catalog_json");
        };

    let ard_map: BTreeMap<&str, &almanac_core::catalog::Entry> = ard
        .entries
        .iter()
        .map(|e| (e.identifier.as_str(), e))
        .collect();
    let leg_map: BTreeMap<&str, &almanac_core::catalog::Entry> = legacy
        .entries
        .iter()
        .map(|e| (e.identifier.as_str(), e))
        .collect();

    let only_in_ard: Vec<&str> = ard_map
        .keys()
        .filter(|id| !leg_map.contains_key(*id))
        .copied()
        .collect();
    let only_in_legacy: Vec<&str> = leg_map
        .keys()
        .filter(|id| !ard_map.contains_key(*id))
        .copied()
        .collect();
    let differing_entries: Vec<&str> = ard_map
        .iter()
        .filter_map(|(id, entry)| {
            leg_map
                .get(id)
                .and_then(|other| if *entry != *other { Some(*id) } else { None })
        })
        .collect();
    let coherent = ard.entries == legacy.entries && ard.host == legacy.host;

    tool_result(
        json!({
            "coherent": coherent,
            "host_matches": ard.host == legacy.host,
            "ard_count": ard.entries.len(),
            "legacy_count": legacy.entries.len(),
            "only_in_ard": only_in_ard,
            "only_in_legacy": only_in_legacy,
            "differing_entries": differing_entries,
        }),
        false,
    )
}

fn dispatch_tool(name: &str, args: &Value) -> Value {
    match name {
        "validate_catalog" => tool_validate_catalog(args),
        "check_drift" => tool_check_drift(args),
        "inspect_catalog" => tool_inspect_catalog(args),
        "explain_finding" => tool_explain_finding(args),
        "diff_paths" => tool_diff_paths(args),
        other => tool_error(&format!("unknown tool {other}")),
    }
}

fn server_info() -> Value {
    json!({
        "name": "almanac",
        "version": env!("CARGO_PKG_VERSION")
    })
}

fn handle_request(req: &Value) -> Option<Value> {
    let Some(obj) = req.as_object() else {
        return Some(error_response(
            Value::Null,
            INVALID_REQUEST,
            "request must be a JSON object",
        ));
    };
    let id = obj.get("id").cloned();
    let is_notification = id.is_none();

    if obj.get("jsonrpc").and_then(|v| v.as_str()) != Some("2.0") {
        return if is_notification {
            None
        } else {
            Some(error_response(
                id.unwrap_or(Value::Null),
                INVALID_REQUEST,
                "jsonrpc must be \"2.0\"",
            ))
        };
    }

    let Some(method) = obj.get("method").and_then(|v| v.as_str()) else {
        return Some(error_response(
            id.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "missing method",
        ));
    };

    if method == "notifications/initialized" || method == "notifications/cancelled" {
        return None;
    }

    let id = id?;
    if !valid_id(&id) {
        return Some(error_response(Value::Null, INVALID_REQUEST, "invalid id"));
    }

    let params = obj.get("params");

    match method {
        "initialize" => {
            let requested = params
                .and_then(|p| p.get("protocolVersion"))
                .and_then(|v| v.as_str());
            let negotiated = requested
                .filter(|v| SUPPORTED_VERSIONS.contains(v))
                .unwrap_or(DEFAULT_PROTOCOL_VERSION);
            Some(ok_response(
                id,
                json!({
                    "protocolVersion": negotiated,
                    "capabilities": {
                        "tools": { "listChanged": false }
                    },
                    "serverInfo": server_info(),
                    "instructions": "almanac exposes five strictly read-only tools for validating ARD catalogs, running offline repo drift checks, inspecting catalog entries, explaining finding kinds, and diffing dual-path catalogs."
                }),
            ))
        }
        "server/discover" => Some(ok_response(
            id,
            json!({
                "protocolVersion": "2026-07-28",
                "capabilities": {
                    "tools": { "listChanged": false }
                },
                "serverInfo": server_info()
            }),
        )),
        "ping" => Some(ok_response(id, json!({}))),
        "tools/list" => Some(ok_response(
            id,
            json!({
                "tools": tool_definitions()
            }),
        )),
        "tools/call" => {
            let Some(p) = params.and_then(|v| v.as_object()) else {
                return Some(error_response(
                    id,
                    INVALID_PARAMS,
                    "params must be an object",
                ));
            };
            let Some(name) = p.get("name").and_then(|v| v.as_str()) else {
                return Some(error_response(id, INVALID_PARAMS, "missing tool name"));
            };
            let empty = json!({});
            let args = p.get("arguments").unwrap_or(&empty);
            Some(ok_response(id, dispatch_tool(name, args)))
        }
        other => Some(error_response(
            id,
            METHOD_NOT_FOUND,
            &format!("unknown method {other}"),
        )),
    }
}

/// Run the read-only JSON-RPC 2.0 MCP server over `reader` and `writer`.
pub fn serve<R: BufRead, W: Write>(mut reader: R, mut writer: W) -> Result<(), String> {
    let mut line_buf = Vec::new();
    loop {
        line_buf.clear();
        let bytes = (&mut reader)
            .take((MAX_MCP_LINE_BYTES + 1) as u64)
            .read_until(b'\n', &mut line_buf)
            .map_err(|e| format!("failed to read stdin: {e}"))?;
        if bytes == 0 {
            break;
        }
        if line_buf.len() > MAX_MCP_LINE_BYTES {
            let resp = error_response(
                Value::Null,
                INVALID_REQUEST,
                "request line exceeds 1 MiB limit",
            );
            writeln!(writer, "{resp}").map_err(|e| format!("stdout write failed: {e}"))?;
            writer
                .flush()
                .map_err(|e| format!("stdout flush failed: {e}"))?;
            // Drain remainder of oversized line
            if !line_buf.ends_with(b"\n") {
                let mut sink = Vec::new();
                let _ = reader.read_until(b'\n', &mut sink);
            }
            continue;
        }
        let line = String::from_utf8_lossy(&line_buf);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => handle_request(&req),
            Err(_) => Some(error_response(Value::Null, PARSE_ERROR, "parse error")),
        };
        if let Some(resp) = response {
            writeln!(writer, "{resp}").map_err(|e| format!("stdout write failed: {e}"))?;
            writer
                .flush()
                .map_err(|e| format!("stdout flush failed: {e}"))?;
        }
    }
    Ok(())
}
