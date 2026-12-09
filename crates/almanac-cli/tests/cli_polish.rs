use std::path::{Path, PathBuf};
use std::process::Command;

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

fn run_with_env(args: &[&str], envs: &[(&str, &str)]) -> (i32, String, String) {
    let mut cmd = Command::new(almanac());
    cmd.args(args);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run almanac");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "almanac-cli-polish-{}-{label}-{nanos}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn build_fixture_site(dir: &Path) {
    let site = dir.join("site");
    let server = fixture("fixture_server");
    let server_str = server.to_str().unwrap();
    let site_str = site.to_str().unwrap();
    let (code, _, err) = run_with_env(
        &[
            "generate",
            "--site",
            site_str,
            "--domain",
            "example.com",
            "--name",
            "Example",
            "--command",
            server_str,
        ],
        &[],
    );
    assert_eq!(code, 0, "generate failed: {err}");
}

#[test]
fn version_and_completions_work() {
    for flag in ["--version", "-V"] {
        let (code, out, err) = run_with_env(&[flag], &[]);
        assert_eq!(code, 0, "{flag} failed: {err}");
        assert_eq!(out.trim(), format!("almanac {}", env!("CARGO_PKG_VERSION")));
    }

    for (shell, needle) in [
        ("bash", "complete -F _almanac almanac"),
        ("zsh", "#compdef almanac"),
        ("fish", "complete -c almanac"),
        ("powershell", "Register-ArgumentCompleter"),
    ] {
        let (code, out, err) = run_with_env(&["completions", shell], &[]);
        assert_eq!(code, 0, "completions {shell} failed: {err}");
        assert!(
            out.contains(needle),
            "missing {needle} in {shell} completions"
        );
    }

    let (code, _, err) = run_with_env(&["completions", "tcsh"], &[]);
    assert_eq!(code, 2);
    assert!(err.contains("unknown shell"));
}

#[test]
fn format_flags_emit_text_sarif_and_github_and_refuse_on_generate() {
    let tmp = temp_dir("formats");
    build_fixture_site(&tmp);
    let site = tmp.join("site");
    let site_str = site.to_str().unwrap();
    let renamed = fixture("fixture_server_renamed");
    let renamed_str = renamed.to_str().unwrap();

    // Text format on drifted live surface
    let (code, out, err) = run_with_env(
        &[
            "check",
            "--site",
            site_str,
            "--format",
            "text",
            "--command",
            renamed_str,
        ],
        &[],
    );
    assert_eq!(code, 1, "expected exit 1, stderr: {err}");
    assert!(out.contains("almanac live: FAIL (exit 1"));
    assert!(out.contains("announced-tool-missing"));

    // SARIF 2.1.0 format on validate
    let (code, out, err) =
        run_with_env(&["validate", "--site", site_str, "--format", "sarif"], &[]);
    assert_eq!(code, 0, "validate sarif failed: {err}");
    let sarif: serde_json::Value = serde_json::from_str(&out).expect("valid sarif");
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(sarif["runs"][0]["tool"]["driver"]["name"], "almanac");

    // GitHub format + GITHUB_STEP_SUMMARY
    let summary_path = tmp.join("summary.md");
    let summary_str = summary_path.to_str().unwrap();
    let (code, out, err) = run_with_env(
        &[
            "check",
            "--site",
            site_str,
            "--format",
            "github",
            "--command",
            renamed_str,
        ],
        &[("GITHUB_STEP_SUMMARY", summary_str)],
    );
    assert_eq!(code, 1, "expected exit 1, stderr: {err}");
    assert!(out.contains("::error file=.well-known/ard.json"));
    let summary = std::fs::read_to_string(&summary_path).expect("summary file written");
    assert!(summary.contains("### Almanac Drift Gate (FAIL)"));
    assert!(summary.contains("`announced-tool-missing`"));

    // Refused on generate and migrate
    let (code, _, err) = run_with_env(
        &[
            "generate",
            "--site",
            site_str,
            "--domain",
            "example.com",
            "--format",
            "text",
        ],
        &[],
    );
    assert_eq!(code, 2);
    assert!(err.contains("--format applies to validate and check only"));

    let _ = std::fs::remove_dir_all(&tmp);
}
