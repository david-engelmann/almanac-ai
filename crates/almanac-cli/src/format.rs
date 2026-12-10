//! Output formatters for `almanac check` and `almanac validate`.
//!
//! `json` is the default and preserves the exact deterministic report
//! shape. `text` prints a compact human-readable report, `github`
//! emits GitHub Actions workflow annotations (and appends a Markdown
//! summary when `GITHUB_STEP_SUMMARY` is set), and `sarif` emits
//! SARIF 2.1.0 JSON for GitHub Code Scanning.

use std::collections::BTreeMap;
use std::io::Write;

use serde::Serialize;

use almanac_core::Severity;
use almanac_core::drift::{self, Finding, Report};

/// Supported output formats for `check` and `validate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    #[default]
    Json,
    Text,
    Sarif,
    Github,
}

impl OutputFormat {
    /// Parse a `--format` flag value.
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "json" => Ok(Self::Json),
            "text" => Ok(Self::Text),
            "sarif" => Ok(Self::Sarif),
            "github" => Ok(Self::Github),
            other => Err(format!(
                "unknown output format {other} (expected json, text, sarif, or github)"
            )),
        }
    }
}

/// The printed JSON report, matching the standing `almanac` contract.
#[derive(Serialize)]
pub struct PrintedReport<'a> {
    pub mode: &'a str,
    #[serde(flatten)]
    pub report: &'a Report,
}

/// Format a report in the requested output format.
pub fn format_report(mode: &str, report: &Report, format: OutputFormat) -> String {
    match format {
        OutputFormat::Json => {
            let printed = PrintedReport { mode, report };
            serde_json::to_string_pretty(&printed).expect("the report always serializes")
        }
        OutputFormat::Text => format_text(mode, report),
        OutputFormat::Github => format_github(mode, report),
        OutputFormat::Sarif => format_sarif(mode, report),
    }
}

fn severity_label(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical => "CRITICAL",
        Severity::Major => "MAJOR",
        Severity::Minor => "MINOR",
    }
}

fn count(report: &Report, key: &str) -> usize {
    report.counts.get(key).copied().unwrap_or(0)
}

fn format_text(mode: &str, report: &Report) -> String {
    let code = drift::exit_code(&report.findings, report.fail_at);
    let status = if code == 0 { "PASS" } else { "FAIL" };
    let critical = count(report, "CRITICAL");
    let major = count(report, "MAJOR");
    let minor = count(report, "MINOR");
    let total = report.findings.len();

    let mut out = String::new();
    out.push_str(&format!(
        "almanac {mode}: {status} (exit {code}, fail-at {}, {total} findings: {critical} CRITICAL, {major} MAJOR, {minor} MINOR)\n",
        severity_label(report.fail_at)
    ));
    if report.findings.is_empty() {
        out.push_str("  no drift findings\n");
    } else {
        for f in &report.findings {
            let sev = severity_label(f.severity);
            match &f.entry {
                Some(entry) => {
                    out.push_str(&format!("  [{sev}] {} ({entry}): {}\n", f.kind, f.detail));
                }
                None => {
                    out.push_str(&format!("  [{sev}] {}: {}\n", f.kind, f.detail));
                }
            }
        }
    }
    out.trim_end_matches('\n').to_string()
}

fn escape_github_property(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
        .replace(':', "%3A")
        .replace(',', "%2C")
}

fn escape_github_data(value: &str) -> String {
    value
        .replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

fn format_github(mode: &str, report: &Report) -> String {
    let mut lines = Vec::new();
    for f in &report.findings {
        let level = match f.severity {
            Severity::Critical | Severity::Major => "error",
            Severity::Minor => "warning",
        };
        let title = escape_github_property(&format!("[{}] {}", severity_label(f.severity), f.kind));
        let msg = match &f.entry {
            Some(entry) => format!("{} ({entry})", f.detail),
            None => f.detail.clone(),
        };
        lines.push(format!(
            "::{level} file=.well-known/ard.json,title={title}::{}",
            escape_github_data(&msg)
        ));
    }
    lines.push(format_text(mode, report));
    lines.join("\n")
}

/// Render a Markdown summary table suitable for `$GITHUB_STEP_SUMMARY`.
pub fn step_summary_markdown(mode: &str, report: &Report) -> String {
    let code = drift::exit_code(&report.findings, report.fail_at);
    let badge = if code == 0 { "PASS" } else { "FAIL" };
    let critical = count(report, "CRITICAL");
    let major = count(report, "MAJOR");
    let minor = count(report, "MINOR");

    let mut out = String::new();
    out.push_str(&format!("### Almanac Drift Gate ({badge})\n\n"));
    out.push_str(&format!(
        "| Mode | Fail-at | Exit | CRITICAL | MAJOR | MINOR |\n| --- | --- | --- | --- | --- | --- |\n| `{mode}` | `{}` | `{code}` | `{critical}` | `{major}` | `{minor}` |\n\n",
        severity_label(report.fail_at)
    ));
    if report.findings.is_empty() {
        out.push_str("No drift findings reported.\n");
    } else {
        out.push_str("| Severity | Kind | Entry | Detail |\n| --- | --- | --- | --- |\n");
        for f in &report.findings {
            let sev = severity_label(f.severity);
            let entry = f
                .entry
                .as_deref()
                .map(|e| format!("`{}`", e.replace('|', "\\|")))
                .unwrap_or_else(|| "-".to_string());
            let detail = f.detail.replace('|', "\\|").replace('\n', " ");
            out.push_str(&format!(
                "| `{sev}` | `{}` | {entry} | {detail} |\n",
                f.kind
            ));
        }
    }
    out
}

/// Append a Markdown summary to `GITHUB_STEP_SUMMARY` when running in GitHub Actions.
pub fn write_github_step_summary(mode: &str, report: &Report) {
    let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") else {
        return;
    };
    let path = path.trim();
    if path.is_empty() {
        return;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{}", step_summary_markdown(mode, report));
    }
}

fn sarif_level(severity: Severity) -> &'static str {
    match severity {
        Severity::Critical | Severity::Major => "error",
        Severity::Minor => "warning",
    }
}

fn format_sarif(mode: &str, report: &Report) -> String {
    let mut rule_map: BTreeMap<&str, Severity> = BTreeMap::new();
    for f in &report.findings {
        rule_map
            .entry(f.kind.as_str())
            .and_modify(|existing| {
                if f.severity > *existing {
                    *existing = f.severity;
                }
            })
            .or_insert(f.severity);
    }

    let rules: Vec<serde_json::Value> = rule_map
        .into_iter()
        .map(|(kind, sev)| {
            serde_json::json!({
                "id": kind,
                "name": kind,
                "shortDescription": { "text": format!("almanac finding: {kind}") },
                "defaultConfiguration": { "level": sarif_level(sev) },
                "properties": {
                    "almanacSeverity": severity_label(sev),
                    "tags": ["agent-discovery", "ard", "mcp"]
                }
            })
        })
        .collect();

    let results: Vec<serde_json::Value> = report
        .findings
        .iter()
        .map(|f: &Finding| {
            let text = match &f.entry {
                Some(entry) => format!("[{entry}] {}", f.detail),
                None => f.detail.clone(),
            };
            serde_json::json!({
                "ruleId": f.kind,
                "level": sarif_level(f.severity),
                "message": { "text": text },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": ".well-known/ard.json" }
                    }
                }],
                "properties": {
                    "severity": severity_label(f.severity),
                    "entry": f.entry,
                    "mode": mode
                }
            })
        })
        .collect();

    let sarif = serde_json::json!({
        "$schema": "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/main/sarif-2.1/schema/sarif-schema-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "almanac",
                    "version": env!("CARGO_PKG_VERSION"),
                    "informationUri": "https://github.com/david-engelmann/almanac-ai",
                    "rules": rules
                }
            },
            "results": results
        }]
    });
    serde_json::to_string_pretty(&sarif).expect("SARIF always serializes")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_report() -> Report {
        Report::new(
            vec![
                Finding {
                    severity: Severity::Critical,
                    kind: "announced-tool-missing".into(),
                    entry: Some("urn:air:example.com:mcp:demo".into()),
                    detail: "catalog announces tool render_scene, live server does not serve it"
                        .into(),
                },
                Finding {
                    severity: Severity::Minor,
                    kind: "tool-description-changed".into(),
                    entry: Some("urn:air:example.com:mcp:demo".into()),
                    detail: "tool description changed".into(),
                },
            ],
            Severity::Major,
        )
    }

    #[test]
    fn text_and_sarif_formats_include_findings_and_levels() {
        let report = sample_report();
        let text = format_report("live", &report, OutputFormat::Text);
        assert!(text.contains(
            "almanac live: FAIL (exit 1, fail-at MAJOR, 2 findings: 1 CRITICAL, 0 MAJOR, 1 MINOR)"
        ));
        assert!(text.contains("[CRITICAL] announced-tool-missing"));

        let sarif_str = format_report("live", &report, OutputFormat::Sarif);
        let sarif: serde_json::Value = serde_json::from_str(&sarif_str).expect("valid sarif json");
        assert_eq!(sarif["version"], "2.1.0");
        assert_eq!(sarif["runs"][0]["results"][0]["level"], "error");
        assert_eq!(sarif["runs"][0]["results"][1]["level"], "warning");
    }

    #[test]
    fn github_format_emits_workflow_commands_and_summary() {
        let report = sample_report();
        let gh = format_report("repo", &report, OutputFormat::Github);
        assert!(gh.contains(
            "::error file=.well-known/ard.json,title=[CRITICAL] announced-tool-missing::"
        ));
        assert!(gh.contains(
            "::warning file=.well-known/ard.json,title=[MINOR] tool-description-changed::"
        ));

        let summary = step_summary_markdown("repo", &report);
        assert!(summary.contains("### Almanac Drift Gate (FAIL)"));
        assert!(summary.contains("`announced-tool-missing`"));
    }
}
