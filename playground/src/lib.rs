//! WebAssembly browser bindings for the Almanac Drift Lab.
//!
//! Compiles `almanac-core` cleanly to `wasm32-unknown-unknown` with zero
//! network calls and zero server dependencies.

use std::collections::BTreeMap;

use almanac_core::Severity;
use almanac_core::baseline::{
    ArtifactBaseline, AuthBaseline, Baseline, EntryProvenance, McpBaseline, SkillBaseline,
    ToolBaseline, TrustManifestBaseline,
};
use almanac_core::catalog::{Catalog, Entry, Host};
use almanac_core::drift::{self, CardView, CheckInputs, Report};
use almanac_core::hash;
use almanac_core::jcs;
use almanac_core::snapshot::{
    AuthSurface, CredentialOutcome, MetadataRecord, ProtectedMetadata, SurfaceSnapshot, ToolSurface,
};
use almanac_core::trust::{self, TrustKey};
use almanac_core::validate;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

#[derive(Default, Deserialize)]
struct LabOverrides {
    #[serde(default)]
    skill_hashes: BTreeMap<String, String>,
    #[serde(default)]
    artifact_digests: BTreeMap<String, Option<String>>,
    #[serde(default)]
    present_skill_ids: Option<Vec<String>>,
    #[serde(default)]
    card_view: Option<LabCardView>,
}

#[derive(Deserialize)]
struct LabCardView {
    server_name: String,
    server_version: String,
    #[serde(default)]
    tools: Vec<String>,
    #[serde(default)]
    tools_enumerated: bool,
}

#[derive(Serialize)]
struct LabPreset {
    id: &'static str,
    label: &'static str,
    summary: &'static str,
    mode_hint: &'static str,
    fail_at: &'static str,
    today: &'static str,
    now_unix: i64,
    ard_json: String,
    legacy_json: String,
    baseline_json: String,
    live_snapshot_json: String,
    overrides_json: String,
    jwks_json: String,
}

fn parse_severity(s: &str) -> Result<Severity, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "" | "major" => Ok(Severity::Major),
        "critical" => Ok(Severity::Critical),
        "minor" => Ok(Severity::Minor),
        other => Err(format!("unknown fail_at severity {other}")),
    }
}

fn err_json(msg: &str) -> String {
    json!({
        "ok": false,
        "exit_code": 2,
        "error": msg
    })
    .to_string()
}

/// Validate an ARD catalog (and optional legacy twin + JWKS) in browser memory.
#[wasm_bindgen]
pub fn validate_json(
    ard_json: &str,
    legacy_json: &str,
    jwks_json: &str,
    today: &str,
    now_unix: i64,
) -> String {
    let published: Catalog = match serde_json::from_str(ard_json) {
        Ok(c) => c,
        Err(e) => return err_json(&format!("ard.json parse error: {e}")),
    };
    let legacy: Option<Catalog> = if legacy_json.trim().is_empty() {
        None
    } else {
        match serde_json::from_str(legacy_json) {
            Ok(c) => Some(c),
            Err(e) => return err_json(&format!("ai-catalog.json parse error: {e}")),
        }
    };
    let keys: Vec<TrustKey> = if jwks_json.trim().is_empty() {
        Vec::new()
    } else {
        match serde_json::from_str::<Value>(jwks_json) {
            Ok(doc) => trust::trust_keys_from_jwks(&doc),
            Err(e) => return err_json(&format!("jwks parse error: {e}")),
        }
    };
    let effective_today = if today.trim().is_empty() {
        "2026-12-09"
    } else {
        today.trim()
    };
    let findings = validate::validate_catalog_with_keys(
        &published,
        legacy.as_ref(),
        effective_today,
        now_unix,
        &keys,
        None,
    );
    let report = Report::new(findings, Severity::Major);
    let exit_code = drift::exit_code(&report.findings, Severity::Major);
    json!({
        "ok": true,
        "mode": "validate",
        "exit_code": exit_code,
        "counts": report.counts,
        "fail_at": report.fail_at,
        "findings": report.findings,
    })
    .to_string()
}

/// Run the full three-way drift gate (Published P x Baseline B x Live Surface L) in browser memory.
#[allow(clippy::too_many_arguments)]
#[wasm_bindgen]
pub fn check_drift_lab(
    ard_json: &str,
    legacy_json: &str,
    baseline_json: &str,
    live_snapshot_json: &str,
    overrides_json: &str,
    fail_at_str: &str,
    jwks_json: &str,
    today: &str,
    now_unix: i64,
) -> String {
    let fail_at = match parse_severity(fail_at_str) {
        Ok(s) => s,
        Err(e) => return err_json(&e),
    };
    let published: Catalog = match serde_json::from_str(ard_json) {
        Ok(c) => c,
        Err(e) => return err_json(&format!("ard.json parse error: {e}")),
    };
    let legacy_parsed: Option<Catalog> = if legacy_json.trim().is_empty() {
        None
    } else {
        match serde_json::from_str(legacy_json) {
            Ok(c) => Some(c),
            Err(e) => return err_json(&format!("ai-catalog.json parse error: {e}")),
        }
    };
    let baseline: Baseline = match serde_json::from_str(baseline_json) {
        Ok(b) => b,
        Err(e) => return err_json(&format!("baseline.json parse error: {e}")),
    };
    let snapshot: Option<SurfaceSnapshot> = if live_snapshot_json.trim().is_empty() {
        None
    } else {
        match serde_json::from_str(live_snapshot_json) {
            Ok(s) => Some(s),
            Err(e) => return err_json(&format!("live snapshot parse error: {e}")),
        }
    };
    let overrides: LabOverrides = if overrides_json.trim().is_empty() {
        LabOverrides::default()
    } else {
        match serde_json::from_str(overrides_json) {
            Ok(o) => o,
            Err(e) => return err_json(&format!("overrides parse error: {e}")),
        }
    };
    let held_keys: Vec<TrustKey>;
    let trust_keys: Option<&[TrustKey]> = if jwks_json.trim().is_empty() {
        None
    } else {
        match serde_json::from_str::<Value>(jwks_json) {
            Ok(doc) => {
                held_keys = trust::trust_keys_from_jwks(&doc);
                Some(&held_keys)
            }
            Err(e) => return err_json(&format!("jwks parse error: {e}")),
        }
    };

    let skill_hashes: Vec<(String, String)> = baseline
        .skills
        .iter()
        .map(|s| {
            let current = overrides
                .skill_hashes
                .get(&s.entry_id)
                .cloned()
                .unwrap_or_else(|| s.sha256.clone());
            (s.entry_id.clone(), current)
        })
        .collect();

    let artifact_digests: Vec<(String, Option<String>)> = baseline
        .artifacts
        .iter()
        .map(|a| {
            let current = overrides
                .artifact_digests
                .get(&a.url)
                .cloned()
                .unwrap_or_else(|| Some(a.sha256.clone()));
            (a.url.clone(), current)
        })
        .collect();

    let present_skill_ids: Vec<String> = overrides
        .present_skill_ids
        .unwrap_or_else(|| baseline.skills.iter().map(|s| s.entry_id.clone()).collect());

    let card_view: Option<CardView> = overrides.card_view.map(|c| CardView {
        server_name: c.server_name,
        server_version: c.server_version,
        tools: c.tools,
        tools_enumerated: c.tools_enumerated,
    });

    let effective_today = if today.trim().is_empty() {
        "2026-12-09"
    } else {
        today.trim()
    };

    let mode = match &snapshot {
        None => "repo",
        Some(snap) => match &snap.auth {
            AuthSurface::Protected(_) if snap.walked_live() => "live",
            AuthSurface::Protected(_) => "declared-evidence-only",
            AuthSurface::Open => "live",
        },
    };

    let findings = drift::check(&CheckInputs {
        published: &published,
        legacy: legacy_parsed.as_ref(),
        legacy_only: false,
        baseline: &baseline,
        snapshot: snapshot.as_ref(),
        skill_hashes: &skill_hashes,
        artifact_digests: &artifact_digests,
        card_displays: &[],
        present_skill_ids: &present_skill_ids,
        card: card_view.as_ref(),
        agents_json_endpoints: None,
        agents_json_broken: false,
        catalog_endpoints: &[],
        openapi_views: &[],
        openapi_broken: &[],
        a2a_views: &[],
        a2a_broken: &[],
        suppressions: &[],
        today: effective_today,
        now_unix,
        trust_keys,
        pins: None,
        descriptors: &[],
        catalog_media_type: None,
        served_catalogs: &[],
    });

    let report = Report::new(findings, fail_at);
    let exit_code = drift::exit_code(&report.findings, fail_at);
    json!({
        "ok": true,
        "mode": mode,
        "exit_code": exit_code,
        "counts": report.counts,
        "fail_at": report.fail_at,
        "findings": report.findings,
    })
    .to_string()
}

/// Canonicalize a JSON value using RFC 8785 (JCS) and compute its SHA-256 digest.
#[wasm_bindgen]
pub fn canonicalize_jcs(input_json: &str) -> String {
    let val: Value = match serde_json::from_str(input_json) {
        Ok(v) => v,
        Err(e) => return err_json(&format!("JSON parse error: {e}")),
    };
    let canonical_bytes = match jcs::canonicalize(&val) {
        Ok(b) => b,
        Err(e) => return err_json(&format!("JCS error: {e}")),
    };
    let canonical = String::from_utf8(canonical_bytes).unwrap_or_default();
    let sha256 = hash::sha256_str(&canonical);
    json!({
        "ok": true,
        "canonical": canonical,
        "sha256": sha256,
        "digest": format!("sha256:{sha256}"),
    })
    .to_string()
}

fn pretty_json<T: Serialize>(v: &T) -> String {
    serde_json::to_string_pretty(v).expect("serialize preset")
}

fn build_presets() -> Vec<LabPreset> {
    let input_schema = json!({
        "type": "object",
        "properties": { "scene_id": { "type": "string" } },
        "required": ["scene_id"]
    });
    let schema_hex = hash::sha256_json(&input_schema);
    let desc_hex = hash::sha256_hex(b"Render an interactive trace scene");
    let card_url = "https://example.com/.well-known/mcp/server-card.json".to_string();
    let card_hex = hash::sha256_hex(br#"{"name":"com.example/telorama","version":"1.0.1"}"#);
    let skill_url = "https://example.com/skills/trace-audit/SKILL.md".to_string();
    let skill_hex =
        hash::sha256_hex(b"---\nname: trace-audit\ndescription: Audit OTLP trace scenes.\n---\n");

    let mcp_entry = Entry {
        identifier: "urn:air:example.com:mcp:telorama".into(),
        display_name: "Telorama MCP".into(),
        media_type: "application/mcp-server-card+json".into(),
        url: Some(card_url.clone()),
        data: None,
        description: "Deterministic OTLP and AI agent session visualizer.".into(),
        capabilities: vec!["render_scene".into(), "inspect_traces".into()],
        representative_queries: vec![
            "render an OpenTelemetry trace waterfall".into(),
            "inspect Claude Code token burn".into(),
        ],
        tags: vec!["mcp".into(), "observability".into()],
        version: Some("1.0.1".into()),
        digest: Some(format!("sha256:{card_hex}")),
        updated_at: None,
        trust_manifest: None,
        trust_manifests: vec![],
    };

    let skill_entry = Entry {
        identifier: "urn:air:example.com:skill:trace-audit".into(),
        display_name: "trace-audit".into(),
        media_type: "text/markdown".into(),
        url: Some(skill_url.clone()),
        data: None,
        description: "Audit OTLP trace scenes for error and latency spikes.".into(),
        capabilities: vec![],
        representative_queries: vec![
            "audit a trace for errors".into(),
            "rank latency bottlenecks".into(),
        ],
        tags: vec!["skill".into()],
        version: None,
        digest: Some(format!("sha256:{skill_hex}")),
        updated_at: None,
        trust_manifest: None,
        trust_manifests: vec![],
    };

    let clean_catalog = Catalog {
        host: Host {
            display_name: "Example".into(),
            domain: "example.com".into(),
        },
        entries: vec![mcp_entry.clone(), skill_entry.clone()],
    };

    let mut tools_base = BTreeMap::new();
    for t in ["render_scene", "inspect_traces"] {
        tools_base.insert(
            t.into(),
            ToolBaseline {
                schema_sha256: schema_hex.clone(),
                output_schema_sha256: None,
                description_sha256: desc_hex.clone(),
            },
        );
    }

    let clean_baseline = Baseline {
        spec_version: "0.91".into(),
        mcp: Some(McpBaseline {
            entry_id: mcp_entry.identifier.clone(),
            server_name: "telorama".into(),
            server_version: "1.0.1".into(),
            protocol_version: "2026-07-28".into(),
            tools: tools_base,
            resources: vec![],
            prompts: vec![],
            prompt_contracts: BTreeMap::new(),
            resource_contracts: BTreeMap::new(),
            resource_templates: vec![],
            template_contracts: BTreeMap::new(),
            capabilities_sha256: None,
            capabilities_enumerated: true,
            card_display: None,
            auth: AuthBaseline::Open,
        }),
        skills: vec![SkillBaseline {
            entry_id: skill_entry.identifier.clone(),
            sha256: skill_hex.clone(),
        }],
        artifacts: vec![
            ArtifactBaseline {
                entry_id: mcp_entry.identifier.clone(),
                url: card_url.clone(),
                sha256: card_hex.clone(),
            },
            ArtifactBaseline {
                entry_id: skill_entry.identifier.clone(),
                url: skill_url.clone(),
                sha256: skill_hex.clone(),
            },
        ],
        openapi: vec![],
        a2a: vec![],
        provenance: vec![
            EntryProvenance {
                entry_id: mcp_entry.identifier.clone(),
                produced_by: "live-probe".into(),
                overruled: vec![],
            },
            EntryProvenance {
                entry_id: skill_entry.identifier.clone(),
                produced_by: "skill-file".into(),
                overruled: vec![],
            },
        ],
        trust_manifests: vec![],
    };

    let clean_snap = SurfaceSnapshot {
        transport: "streamable-http".into(),
        server_name: "telorama".into(),
        server_version: "1.0.1".into(),
        protocol_version: "2026-07-28".into(),
        stateless_shape: true,
        capabilities: None,
        capabilities_enumerated: true,
        tools: vec![
            ToolSurface {
                name: "render_scene".into(),
                description: "Render an interactive trace scene".into(),
                input_schema: input_schema.clone(),
                output_schema: None,
            },
            ToolSurface {
                name: "inspect_traces".into(),
                description: "Render an interactive trace scene".into(),
                input_schema: input_schema.clone(),
                output_schema: None,
            },
        ],
        resources: vec![],
        resource_surfaces: vec![],
        resource_templates: vec![],
        template_surfaces: vec![],
        resource_contents: BTreeMap::new(),
        prompts: vec![],
        prompt_surfaces: vec![],
        auth: AuthSurface::Open,
        credential: CredentialOutcome::NotPresented,
        failure: None,
    };

    // Preset 2: Tool rename in source
    let mut renamed_snap = clean_snap.clone();
    renamed_snap.tools[0].name = "render_scenes".into();

    // Preset 3: Dual-path split + unanchored URN on ard.json
    let mut split_ard = clean_catalog.clone();
    split_ard.entries[0].identifier = "urn:air:other.invalid:mcp:telorama".into();

    // Preset 4: Edited SKILL.md + changed tool input schema
    let mut schema_snap = clean_snap.clone();
    schema_snap.tools[0].input_schema = json!({
        "type": "object",
        "properties": { "scene_id": { "type": "string" }, "theme": { "type": "string" } },
        "required": ["scene_id", "theme"]
    });
    let edited_skill_hex = hash::sha256_hex(b"edited skill body");
    let skill_edit_overrides = json!({
        "skill_hashes": {
            "urn:air:example.com:skill:trace-audit": edited_skill_hex
        },
        "artifact_digests": {
            skill_url.clone(): edited_skill_hex
        }
    });

    // Preset 5: OAuth 401 protected surface with removed scope
    let old_meta = MetadataRecord {
        url: "https://auth.example.com/.well-known/oauth-authorization-server".into(),
        sha256: "1".repeat(64),
        issuer: Some("https://auth.example.com".into()),
        authorization_endpoint: Some("https://auth.example.com/authorize".into()),
        token_endpoint: Some("https://auth.example.com/token".into()),
        jwks_uri: Some("https://auth.example.com/.well-known/jwks.json".into()),
        scopes_supported: vec!["catalog:read".into(), "mcp:tools".into()],
        resource: None,
    };
    let mut new_meta = old_meta.clone();
    new_meta.sha256 = "2".repeat(64);
    new_meta.scopes_supported = vec!["catalog:read".into()];
    let mut oauth_baseline = clean_baseline.clone();
    if let Some(mcp) = &mut oauth_baseline.mcp {
        mcp.capabilities_enumerated = false;
        mcp.tools.clear();
        mcp.auth = AuthBaseline::Protected(Box::new(ProtectedMetadata {
            resource_metadata: None,
            authorization_servers: vec![old_meta],
        }));
    }
    let oauth_snap = SurfaceSnapshot {
        transport: "streamable-http".into(),
        server_name: "telorama".into(),
        server_version: "1.0.1".into(),
        protocol_version: "2026-07-28".into(),
        stateless_shape: true,
        capabilities: None,
        capabilities_enumerated: false,
        tools: vec![],
        resources: vec![],
        resource_surfaces: vec![],
        resource_templates: vec![],
        template_surfaces: vec![],
        resource_contents: BTreeMap::new(),
        prompts: vec![],
        prompt_surfaces: vec![],
        auth: AuthSurface::Protected(Box::new(ProtectedMetadata {
            resource_metadata: None,
            authorization_servers: vec![new_meta],
        })),
        credential: CredentialOutcome::NotPresented,
        failure: None,
    };
    let oauth_overrides = json!({
        "card_view": {
            "server_name": "telorama",
            "server_version": "1.0.1",
            "tools": [],
            "tools_enumerated": false
        }
    });

    // Preset 6: ES256 signed trust manifest (tampered digest + expired)
    let fixture_jwk = json!({
        "kty": "EC",
        "crv": "P-256",
        "kid": "did:web:example.com#key-1",
        "x": "KFvtK60fJVnMb4stS4hJSzf4U37o4zyW2oy0fuOL_Ow",
        "y": "C43rXNNfvh4McIabWEirso0xH2eDtSDCVfupwMHs7mE"
    });
    let fixture_sig = "eyJhbGciOiJFUzI1NiIsImtpZCI6ImRpZDp3ZWI6ZXhhbXBsZS5jb20ja2V5LTEifQ.._JNWqS8t8CWplUrJOvIPW_UiNQ_6pwTC8NTbZyEJEHivmugANeHTwTDP3UYw7SU6Yirz5DknxMsRln6MIdFdXw";
    let mut signed_entry = mcp_entry.clone();
    signed_entry.digest = Some(format!("sha256:{}", "a".repeat(64)));
    signed_entry.trust_manifest = Some(json!({
        "identity": "did:web:example.com",
        "issuedAt": "2026-11-20T00:00:00Z",
        "expiresAt": "2026-12-01",
        "subject": {
            "identifier": "urn:air:example.com:mcp:telorama",
            "type": "application/mcp-server-card+json",
            "digest": format!("sha256:{}", "b".repeat(64))
        },
        "signature": fixture_sig
    }));
    let trust_catalog = Catalog {
        host: clean_catalog.host.clone(),
        entries: vec![signed_entry.clone()],
    };
    let trust_baseline = Baseline {
        spec_version: "0.91".into(),
        mcp: Some(McpBaseline {
            entry_id: signed_entry.identifier.clone(),
            server_name: "telorama".into(),
            server_version: "1.0.1".into(),
            protocol_version: "2026-07-28".into(),
            tools: clean_baseline.mcp.as_ref().unwrap().tools.clone(),
            resources: vec![],
            prompts: vec![],
            prompt_contracts: BTreeMap::new(),
            resource_contracts: BTreeMap::new(),
            resource_templates: vec![],
            template_contracts: BTreeMap::new(),
            capabilities_sha256: None,
            capabilities_enumerated: true,
            card_display: None,
            auth: AuthBaseline::Open,
        }),
        skills: vec![],
        artifacts: vec![ArtifactBaseline {
            entry_id: signed_entry.identifier.clone(),
            url: card_url,
            sha256: "a".repeat(64),
        }],
        openapi: vec![],
        a2a: vec![],
        provenance: vec![],
        trust_manifests: vec![TrustManifestBaseline {
            entry_id: signed_entry.identifier.clone(),
            manifest_sha256: trust::trust_manifest_hashes(&signed_entry),
        }],
    };

    vec![
        LabPreset {
            id: "clean-dual-path",
            label: "1. Clean Dual-Path",
            summary: "Published ard.json, ai-catalog.json, baseline, and live MCP server agree (exit 0).",
            mode_hint: "live",
            fail_at: "major",
            today: "2026-12-09",
            now_unix: 1_796_774_400,
            ard_json: pretty_json(&clean_catalog),
            legacy_json: pretty_json(&clean_catalog),
            baseline_json: pretty_json(&clean_baseline),
            live_snapshot_json: pretty_json(&clean_snap),
            overrides_json: "{}".into(),
            jwks_json: "".into(),
        },
        LabPreset {
            id: "renamed-tool",
            label: "2. Renamed Tool",
            summary: "Source renamed render_scene -> render_scenes without regenerating the catalog (2 CRITICAL, exit 1).",
            mode_hint: "live",
            fail_at: "major",
            today: "2026-12-09",
            now_unix: 1_796_774_400,
            ard_json: pretty_json(&clean_catalog),
            legacy_json: pretty_json(&clean_catalog),
            baseline_json: pretty_json(&clean_baseline),
            live_snapshot_json: pretty_json(&renamed_snap),
            overrides_json: "{}".into(),
            jwks_json: "".into(),
        },
        LabPreset {
            id: "dual-path-split",
            label: "3. Dual-Path Split + URN",
            summary: "ard.json diverges from ai-catalog.json and hijacks the URN publisher domain (CRITICAL, exit 1).",
            mode_hint: "live",
            fail_at: "major",
            today: "2026-12-09",
            now_unix: 1_796_774_400,
            ard_json: pretty_json(&split_ard),
            legacy_json: pretty_json(&clean_catalog),
            baseline_json: pretty_json(&clean_baseline),
            live_snapshot_json: pretty_json(&clean_snap),
            overrides_json: "{}".into(),
            jwks_json: "".into(),
        },
        LabPreset {
            id: "skill-edit-schema",
            label: "4. Skill + Schema Drift",
            summary: "SKILL.md edited on disk (CRITICAL digest mismatch + MAJOR content drift) and tool gained a required parameter.",
            mode_hint: "live",
            fail_at: "major",
            today: "2026-12-09",
            now_unix: 1_796_774_400,
            ard_json: pretty_json(&clean_catalog),
            legacy_json: pretty_json(&clean_catalog),
            baseline_json: pretty_json(&clean_baseline),
            live_snapshot_json: pretty_json(&schema_snap),
            overrides_json: pretty_json(&skill_edit_overrides),
            jwks_json: "".into(),
        },
        LabPreset {
            id: "oauth-protected",
            label: "5. OAuth 401 Metadata",
            summary: "Protected surface degrades honestly to declared-evidence-only and catches dropped mcp:tools OAuth scope.",
            mode_hint: "declared-evidence-only",
            fail_at: "major",
            today: "2026-12-09",
            now_unix: 1_796_774_400,
            ard_json: pretty_json(&clean_catalog),
            legacy_json: pretty_json(&clean_catalog),
            baseline_json: pretty_json(&oauth_baseline),
            live_snapshot_json: pretty_json(&oauth_snap),
            overrides_json: pretty_json(&oauth_overrides),
            jwks_json: "".into(),
        },
        LabPreset {
            id: "tampered-trust",
            label: "6. ES256 Trust Manifest",
            summary: "Tampered subject digest and expired trust envelope verified in WASM with P-256 JWK.",
            mode_hint: "live",
            fail_at: "major",
            today: "2026-12-09",
            now_unix: 1_796_774_400,
            ard_json: pretty_json(&trust_catalog),
            legacy_json: pretty_json(&trust_catalog),
            baseline_json: pretty_json(&trust_baseline),
            live_snapshot_json: pretty_json(&clean_snap),
            overrides_json: "{}".into(),
            jwks_json: pretty_json(&fixture_jwk),
        },
    ]
}

/// Return all six interactive scenarios as a JSON array.
#[wasm_bindgen]
pub fn presets_json() -> String {
    serde_json::to_string(&build_presets()).expect("presets serialize")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_presets_produce_expected_outcomes() {
        let presets = build_presets();
        assert_eq!(presets.len(), 6);

        let run = |p: &LabPreset| -> Value {
            let raw = check_drift_lab(
                &p.ard_json,
                &p.legacy_json,
                &p.baseline_json,
                &p.live_snapshot_json,
                &p.overrides_json,
                p.fail_at,
                &p.jwks_json,
                p.today,
                p.now_unix,
            );
            serde_json::from_str(&raw).expect("valid lab output")
        };

        let r0 = run(&presets[0]);
        assert_eq!(r0["exit_code"], 0);
        assert_eq!(r0["mode"], "live");

        let r1 = run(&presets[1]);
        assert_eq!(r1["exit_code"], 1);
        assert_eq!(r1["counts"]["CRITICAL"], 2);

        let r2 = run(&presets[2]);
        assert_eq!(r2["exit_code"], 1);
        assert!(r2["counts"]["CRITICAL"].as_u64().unwrap() >= 2);

        let r3 = run(&presets[3]);
        assert_eq!(r3["exit_code"], 1);
        assert!(r3["counts"]["CRITICAL"].as_u64().unwrap() >= 1);
        assert!(r3["counts"]["MAJOR"].as_u64().unwrap() >= 2);

        let r4 = run(&presets[4]);
        assert_eq!(r4["exit_code"], 1);
        assert_eq!(r4["mode"], "declared-evidence-only");
        assert_eq!(r4["counts"]["MAJOR"], 1);

        let r5 = run(&presets[5]);
        assert_eq!(r5["exit_code"], 1);
        let findings = r5["findings"].as_array().unwrap();
        assert!(
            findings
                .iter()
                .any(|f| f["kind"] == "trust-manifest-signature-invalid")
        );
        assert!(
            findings
                .iter()
                .any(|f| f["kind"] == "trust-manifest-expired")
        );
    }

    #[test]
    fn canonicalize_jcs_matches_rfc_sorted_output() {
        let out: Value =
            serde_json::from_str(&canonicalize_jcs(r#"{"b":1,"a":2}"#)).expect("valid jcs");
        assert_eq!(out["ok"], true);
        assert_eq!(out["canonical"], r#"{"a":2,"b":1}"#);
    }
}
