use serde_json::Value;
use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sunder"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn machine_and_human_queries() {
    let path = "examples/multi-hop/sunder.toml";
    let args = ["inspect", path, "--component", "plugin", "--format", "json"];
    let output = cli(&args);
    assert!(output.status.success());
    assert_eq!(output.stdout, cli(&args).stdout);
    let v: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(v["schema_version"], 1);
    assert_eq!(v["components"].as_array().unwrap().len(), 1);
    assert_eq!(
        v["components"][0]["potential_indirect"][0]["holder"],
        "storage"
    );
    for (args, needle) in [
        (vec!["validate", path], "Validated multi-hop"),
        (vec!["inspect", path], "Component: relay"),
        (
            vec!["explain", path, "plugin", "protected-kv"],
            "Potential indirect authority: true",
        ),
        (
            vec![
                "explain",
                "examples/revoked-grant/sunder.toml",
                "plugin",
                "protected-kv",
            ],
            "Unreachable",
        ),
        (vec!["run", path], "relay -> storage.record-sample"),
        (vec!["demo"], "{7: 100042}"),
        (vec!["demo", "--revoke-grant"], "Protected map: {}"),
        (vec!["inspect", "--help"], "Usage:"),
        (
            vec!["inspect", "--revoke-grant", "--format", "json"],
            "\"composition\": \"revoked-grant\"",
        ),
        (
            vec!["inspect", "--revoke-grant", "--component", "storage"],
            "Component: storage",
        ),
    ] {
        let out = cli(&args);
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains(needle));
    }
    for (args, needle) in [
        (
            vec!["explain", path, "absent", "protected-kv"],
            "unknown component",
        ),
        (
            vec!["explain", path, "plugin", "other"],
            "unknown capability",
        ),
        (vec!["demo", "--remove-binding"], "missing required binding"),
        (
            vec![
                "inspect",
                "examples/missing-binding/sunder.toml",
                "--format",
                "json",
            ],
            "missing required binding",
        ),
        (vec!["invalid"], "Usage"),
        (
            vec!["inspect", "--revoke-grant", "--remove-binding"],
            "cannot combine",
        ),
        (
            vec!["inspect", path, "--revoke-grant"],
            "cannot be combined with a manifest path",
        ),
        (
            vec!["inspect", path, "--component", "--format", "json"],
            "missing value for --component",
        ),
        (
            vec!["inspect", path, "--format", "json", "--format", "text"],
            "duplicate option --format",
        ),
        (
            vec!["inspect", "nonexistent.toml", "--format", "yaml"],
            "unknown inspect format yaml",
        ),
        (
            vec![
                "diff",
                "missing-a.lock",
                "missing-b.lock",
                "--format",
                "yaml",
            ],
            "unknown diff format yaml",
        ),
        (
            vec!["explain", "nonexistent.toml", "plugin", "other"],
            "unknown capability other",
        ),
    ] {
        let out = cli(&args);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains(needle));
    }
    let empty = tempfile::tempdir().unwrap();
    assert!(
        !Command::new(env!("CARGO_BIN_EXE_sunder"))
            .current_dir(empty.path())
            .arg("demo")
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn unexpected_guest_trap_is_failure() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = include_str!("../examples/storage-demo/sunder.toml")
        .replace(
            "../../target/wasm32-wasip2/release/sunder_storage.wasm",
            "trap.wasm",
        )
        .replace(
            "../../target",
            &format!("{}/target", env!("CARGO_MANIFEST_DIR")),
        );
    let path = dir.path().join("sunder.toml");
    std::fs::write(&path, manifest).unwrap();
    std::fs::write(
        dir.path().join("trap.wasm"),
        wat::parse_str(include_str!("fixtures/trapping-storage.wat")).unwrap(),
    )
    .unwrap();
    let out = cli(&["run", path.to_str().unwrap()]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("unreachable"));
}

#[test]
fn inspection_only_manifest_with_relative_symlink() {
    use std::{fs, os::unix::fs::symlink, path::Path};
    let dir = tempfile::tempdir().unwrap();
    let artifact = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/wasm32-wasip2/release/sunder_storage.wasm");
    symlink(artifact, dir.path().join("provider.wasm")).unwrap();
    let manifest = dir.path().join("sunder.toml");
    fs::write(&manifest, "schema-version=1\nname='one'\n[components.recorder]\nartifact='provider.wasm'\ncapabilities=['protected-kv']").unwrap();
    let path = manifest.to_str().unwrap();
    let out = cli(&["explain", path, "recorder", "protected-kv"]);
    assert!(out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("recorder --[direct grant]--> protected-kv")
    );
    let out = cli(&["run", path]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("requires an entrypoint"));
}

#[test]
fn locked_sample_is_invocation_data() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("approved");
    let lock = file.to_str().unwrap();
    let manifest = "examples/multi-hop/sunder.toml";
    assert!(cli(&["lock", manifest, "--output", lock]).status.success());
    let mut identity = None;
    for n in [0, 42, 65535] {
        let out = cli(&[
            "run",
            manifest,
            "--locked",
            "--lockfile",
            lock,
            "--sample",
            &n.to_string(),
            "--format",
            "json",
        ]);
        assert!(out.status.success());
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["execution"]["receipt"], 100000 + n);
        assert!(v["contract_id"].is_string());
        assert_eq!(
            identity.get_or_insert(v["contract_id"].clone()),
            &v["contract_id"]
        );
    }
    for bad in ["65536", "-1", "+2", "1.2", "", "000000"] {
        let out = cli(&["run", "missing", "--locked", "--sample", bad]);
        assert!(!out.status.success() && out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("--sample requires"));
    }
}

#[test]
fn every_command_has_local_help() {
    for command in [
        "validate",
        "inspect",
        "explain",
        "lock",
        "inspect-lock",
        "verify",
        "diff",
        "run",
        "demo",
    ] {
        let o = cli(&[command, "--help"]);
        assert!(o.status.success() && o.stderr.is_empty());
        assert!(
            String::from_utf8_lossy(&o.stdout).starts_with(&format!("Usage: sunder {command} "))
        );
    }
}
