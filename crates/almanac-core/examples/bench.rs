//! Deterministic microbenchmark harness for almanac-core.
//!
//! Measures RFC 8785 JCS canonicalization, SHA-256 digesting,
//! catalog validation, ES256 detached JWS trust verification,
//! and three-way drift checks (clean and drifted) with zero
//! network or filesystem dependencies.

use std::collections::BTreeMap;
use std::time::Instant;

use almanac_core::baseline::{
    ArtifactBaseline, AuthBaseline, Baseline, EntryProvenance, McpBaseline, ToolBaseline,
    TrustManifestBaseline,
};
use almanac_core::catalog::{Catalog, Entry, Host};
use almanac_core::drift::{self, CheckInputs};
use almanac_core::hash;
use almanac_core::jcs;
use almanac_core::snapshot::{AuthSurface, CredentialOutcome, SurfaceSnapshot, ToolSurface};
use almanac_core::trust::{self, TrustKey};
use almanac_core::validate;
use serde_json::json;

fn run_bench_loop<F: FnMut()>(name: &str, iters: u64, mut f: F) {
    for _ in 0..500 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed = start.elapsed();
    let secs = elapsed.as_secs_f64();
    let ns_per_op = (elapsed.as_nanos() as f64) / (iters as f64);
    let ops_per_sec = (iters as f64) / secs;
    println!("{name}: {iters} iters in {secs:.3}s ({ns_per_op:.0} ns/op, {ops_per_sec:.0} ops/s)");
}

fn main() {
    let digest = format!("sha256:{}", "a".repeat(64));
    let signature = "eyJhbGciOiJFUzI1NiIsImtpZCI6ImRpZDp3ZWI6ZXhhbXBsZS5jb20ja2V5LTEifQ.._JNWqS8t8CWplUrJOvIPW_UiNQ_6pwTC8NTbZyEJEHivmugANeHTwTDP3UYw7SU6Yirz5DknxMsRln6MIdFdXw";
    let jwk = json!({
        "kty": "EC",
        "crv": "P-256",
        "kid": "did:web:example.com#key-1",
        "x": "KFvtK60fJVnMb4stS4hJSzf4U37o4zyW2oy0fuOL_Ow",
        "y": "C43rXNNfvh4McIabWEirso0xH2eDtSDCVfupwMHs7mE"
    });
    let keys: Vec<TrustKey> = trust::trust_keys_from_jwks(&jwk);

    let manifest_without_sig = json!({
        "identity": "did:web:example.com",
        "issuedAt": "2026-11-20T00:00:00Z",
        "expiresAt": "2027-06-01",
        "subject": {
            "identifier": "urn:air:example.com:mcp:demo",
            "type": "application/mcp-server-card+json",
            "digest": digest
        }
    });
    let canonical_manifest = jcs::canonicalize(&manifest_without_sig).expect("canonicalize");

    let mut manifest_with_sig = manifest_without_sig.clone();
    manifest_with_sig["signature"] = json!(signature);

    let card_url = "https://example.com/.well-known/mcp/server-card.json".to_string();
    let card_hex = "a".repeat(64);
    let entry = Entry {
        identifier: "urn:air:example.com:mcp:demo".into(),
        display_name: "Demo MCP".into(),
        media_type: "application/mcp-server-card+json".into(),
        url: Some(card_url.clone()),
        data: None,
        description: "Deterministic agent discovery fixture server.".into(),
        capabilities: vec!["render_scene".into(), "search_items".into()],
        representative_queries: vec![
            "render an agent scene".into(),
            "search catalog items".into(),
        ],
        tags: vec!["mcp".into()],
        version: Some("1.0.0".into()),
        digest: Some(format!("sha256:{card_hex}")),
        updated_at: None,
        trust_manifest: Some(manifest_with_sig),
        trust_manifests: vec![],
    };

    let catalog = Catalog {
        host: Host {
            display_name: "Example".into(),
            domain: "example.com".into(),
        },
        entries: vec![entry.clone()],
    };

    let input_schema_val = json!({"type":"object","properties":{"id":{"type":"string"}}});
    let schema_a = hash::sha256_json(&input_schema_val);
    let desc_a = hash::sha256_hex(b"Render a trace scene");
    let mut tools_base = BTreeMap::new();
    tools_base.insert(
        "render_scene".into(),
        ToolBaseline {
            schema_sha256: schema_a.clone(),
            output_schema_sha256: None,
            description_sha256: desc_a.clone(),
        },
    );
    tools_base.insert(
        "search_items".into(),
        ToolBaseline {
            schema_sha256: schema_a.clone(),
            output_schema_sha256: None,
            description_sha256: desc_a.clone(),
        },
    );

    let baseline = Baseline {
        spec_version: "0.91".into(),
        mcp: Some(McpBaseline {
            entry_id: entry.identifier.clone(),
            server_name: "demo".into(),
            server_version: "1.0.0".into(),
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
        skills: vec![],
        artifacts: vec![ArtifactBaseline {
            entry_id: entry.identifier.clone(),
            url: card_url.clone(),
            sha256: card_hex.clone(),
        }],
        openapi: vec![],
        a2a: vec![],
        provenance: vec![EntryProvenance {
            entry_id: entry.identifier.clone(),
            produced_by: "live-probe".into(),
            overruled: vec![],
        }],
        trust_manifests: vec![TrustManifestBaseline {
            entry_id: entry.identifier.clone(),
            manifest_sha256: trust::trust_manifest_hashes(&entry),
        }],
    };

    let clean_snapshot = SurfaceSnapshot {
        transport: "streamable-http".into(),
        server_name: "demo".into(),
        server_version: "1.0.0".into(),
        protocol_version: "2026-07-28".into(),
        stateless_shape: true,
        capabilities: None,
        capabilities_enumerated: true,
        tools: vec![
            ToolSurface {
                name: "render_scene".into(),
                description: "Render a trace scene".into(),
                input_schema: input_schema_val.clone(),
                output_schema: None,
            },
            ToolSurface {
                name: "search_items".into(),
                description: "Render a trace scene".into(),
                input_schema: input_schema_val,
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

    let mut drifted_snapshot = clean_snapshot.clone();
    drifted_snapshot.tools[0].name = "render_scenes".into();

    let artifact_digests = vec![(card_url, Some(card_hex))];
    let today = "2026-11-25";
    let now_unix = 1_795_564_800;

    run_bench_loop("jcs::canonicalize (trust envelope)", 50_000, || {
        let bytes = jcs::canonicalize(&manifest_without_sig).unwrap();
        std::hint::black_box(bytes);
    });

    run_bench_loop("hash::sha256_hex (canonical manifest)", 50_000, || {
        let hex = hash::sha256_hex(&canonical_manifest);
        std::hint::black_box(hex);
    });

    run_bench_loop("trust::verify_detached_jws (ES256 P-256)", 5_000, || {
        let verdict = trust::verify_detached_jws(signature, &canonical_manifest, &keys);
        std::hint::black_box(verdict);
    });

    run_bench_loop(
        "validate::validate_catalog_with_keys (dual-path + ES256)",
        5_000,
        || {
            let findings = validate::validate_catalog_with_keys(
                &catalog,
                Some(&catalog),
                today,
                now_unix,
                &keys,
                None,
            );
            std::hint::black_box(findings);
        },
    );

    let clean_inputs = CheckInputs {
        published: &catalog,
        legacy: Some(&catalog),
        legacy_only: false,
        baseline: &baseline,
        snapshot: Some(&clean_snapshot),
        skill_hashes: &[],
        artifact_digests: &artifact_digests,
        card_displays: &[],
        present_skill_ids: &[],
        card: None,
        agents_json_endpoints: None,
        agents_json_broken: false,
        catalog_endpoints: &[],
        openapi_views: &[],
        openapi_broken: &[],
        a2a_views: &[],
        a2a_broken: &[],
        suppressions: &[],
        today,
        now_unix,
        trust_keys: Some(&keys),
        pins: None,
        descriptors: &[],
        catalog_media_type: None,
        served_catalogs: &[],
    };

    run_bench_loop("drift::check (3-way live clean)", 5_000, || {
        let findings = drift::check(&clean_inputs);
        std::hint::black_box(findings);
    });

    let drifted_inputs = CheckInputs {
        snapshot: Some(&drifted_snapshot),
        ..clean_inputs
    };

    run_bench_loop("drift::check (3-way live tool rename)", 5_000, || {
        let findings = drift::check(&drifted_inputs);
        std::hint::black_box(findings);
    });
}
