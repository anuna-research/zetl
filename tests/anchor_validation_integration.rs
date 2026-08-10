//! End-to-end coverage for heading-anchor validation (SPEC-051).

use assert_cmd::Command;
use serde_json::Value;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn zetl_cmd(vault: &Path) -> Command {
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("zetl");
    cmd.arg("--dir")
        .arg(vault)
        .arg("--no-cache")
        .args(["--format", "json"]);
    // The shell's conventional `NO_COLOR=1` is not a valid value for zetl's
    // boolean CLI environment binding, so keep this fixture hermetic.
    cmd.env_remove("NO_COLOR");
    cmd
}

fn write_file(root: &Path, relative: &str, content: &str) {
    fs::write(root.join(relative), content).expect("write fixture file");
}

fn check_json(cmd: &mut Command) -> (Value, std::process::ExitStatus) {
    let output = cmd.output().expect("run zetl");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let json = serde_json::from_str(&stdout).unwrap_or_else(|error| {
        panic!("expected JSON check report: {error}\nstdout: {stdout}\nstderr: {stderr}")
    });
    (json, output.status)
}

#[test]
fn check_anchors_reports_missing_fragment_with_explicit_id_guidance() {
    let vault = TempDir::new().expect("create fixture vault");
    write_file(vault.path(), "Source.md", "See [[Target#OQ-501]].\n");
    write_file(
        vault.path(),
        "Target.md",
        "### OQ-501: Does the legacy envelope migrate?\n",
    );

    let (json, status) = check_json(zetl_cmd(vault.path()).arg("check").arg("--anchors"));

    assert!(
        !status.success(),
        "a missing heading anchor must fail check"
    );
    assert_eq!(json["summary"]["anchor_errors"], 1);
    let diagnostics = json["anchor_diagnostics"]
        .as_array()
        .expect("anchor diagnostics must be an array");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["source"], "Source");
    assert_eq!(diagnostics[0]["target"], "Target");
    assert_eq!(diagnostics[0]["fragment"], "oq-501");
    assert!(
        diagnostics[0]["message"]
            .as_str()
            .expect("diagnostic message")
            .contains("{#oq-501}"),
        "diagnostic should tell authors how to add a stable explicit id: {diagnostics:?}"
    );

    let (full_json, full_status) = check_json(zetl_cmd(vault.path()).arg("check"));
    assert!(
        !full_status.success(),
        "full check must fail when an anchor target is missing"
    );
    assert_eq!(full_json["summary"]["anchor_errors"], 1);
    assert_eq!(
        full_json["anchor_diagnostics"].as_array().map(Vec::len),
        Some(1)
    );
}

#[test]
fn check_anchors_accepts_an_explicit_heading_id_and_runs_in_full_check() {
    let vault = TempDir::new().expect("create fixture vault");
    write_file(
        vault.path(),
        "Source.md",
        "See [[Target#OQ-501]] and [[Target#Mission Statement]].\n",
    );
    write_file(
        vault.path(),
        "Target.md",
        "### OQ-501: Does the legacy envelope migrate? {#oq-501}\n\n## Mission Statement\n\nSee [[Source]].\n",
    );

    let (anchors_json, anchors_status) =
        check_json(zetl_cmd(vault.path()).arg("check").arg("--anchors"));
    assert!(
        anchors_status.success(),
        "explicit heading ids should resolve"
    );
    assert_eq!(anchors_json["summary"]["anchor_errors"], 0);
    assert_eq!(anchors_json["anchor_diagnostics"], serde_json::json!([]));

    let (full_json, full_status) = check_json(zetl_cmd(vault.path()).arg("check"));
    assert!(
        full_status.success(),
        "full check should include valid anchor checks"
    );
    assert_eq!(full_json["summary"]["anchor_errors"], 0);
}
