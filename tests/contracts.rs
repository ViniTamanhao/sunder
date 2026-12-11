//! Contract review through the public CLI, with independently compiled guests.
use serde_json::Value;
use std::{fs, path::Path, process::Command};
use sunder::artifact::Digest;
use tempfile::TempDir;

const BASE: &str = include_str!("../examples/multi-hop/sunder.toml");
struct Project(TempDir);
impl Project {
    fn new() -> Self {
        let p = Self(tempfile::tempdir().unwrap());
        for name in ["plugin", "relay", "storage", "storage_alt"] {
            let file = format!("sunder_{name}.wasm");
            fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("target/wasm32-wasip2/release")
                    .join(&file),
                p.0.path().join(file),
            )
            .unwrap();
        }
        p.manifest(BASE);
        p
    }
    fn manifest(&self, text: &str) {
        fs::write(
            self.0.path().join("sunder.toml"),
            text.replace("../../target/wasm32-wasip2/release/", ""),
        )
        .unwrap();
    }
    fn cli(&self, args: &[&str], status: i32) -> String {
        let o = Command::new(env!("CARGO_BIN_EXE_sunder"))
            .current_dir(self.0.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            o.status.code(),
            Some(status),
            "{args:?} {}",
            String::from_utf8_lossy(&o.stderr)
        );
        if status == 1 {
            assert!(o.stdout.is_empty());
            String::from_utf8(o.stderr).unwrap()
        } else {
            assert!(o.stderr.is_empty());
            String::from_utf8(o.stdout).unwrap()
        }
    }
    fn candidate(&self, text: &str) -> String {
        self.manifest(text);
        self.cli(
            &[
                "lock",
                "sunder.toml",
                "--output",
                "candidate.lock",
                "--force",
            ],
            0,
        );
        self.cli(&["run", "sunder.toml", "--locked"], 1);
        self.cli(&["diff", "sunder.lock", "candidate.lock", "--check"], 2)
    }
    fn read(&self, path: &str) -> Vec<u8> {
        fs::read(self.0.path().join(path)).unwrap()
    }
}
#[test]
fn lifecycle_substitution_relocation_and_offline_diff() {
    let p = Project::new();
    p.cli(&["run", "sunder.toml", "--locked"], 1);
    p.cli(&["lock", "sunder.toml"], 0);
    for args in [
        vec!["lock", "sunder.toml", "--output", "--force", "sunder.lock"],
        vec![
            "run",
            "sunder.toml",
            "--lockfile",
            "--locked",
            "sunder.lock",
        ],
        vec!["lock", "sunder.toml", "--force", "--force"],
    ] {
        p.cli(&args, 1);
    }
    let approved = p.read("sunder.lock");
    let lock: Value = serde_json::from_slice(&approved).unwrap();
    let pin = lock["contract_id"].as_str().unwrap();
    p.cli(&["verify", "sunder.toml", "--expect-contract", pin], 0);
    assert!(
        p.cli(
            &["run", "sunder.toml", "--locked", "--expect-contract", pin],
            0
        )
        .contains("{7: 100042}")
    );
    p.cli(&["lock", "sunder.toml"], 1);
    let q = Project::new();
    let parts: Vec<_> = BASE.split("[[bindings]]").collect();
    q.manifest(&format!(
        "# relocated\n{}[[bindings]]{}\n[[bindings]]{}",
        parts[0], parts[2], parts[1]
    ));
    q.cli(&["lock", "sunder.toml"], 0);
    assert_eq!(approved, q.read("sunder.lock"));
    let mut reordered = lock.clone();
    reordered["contract"]["components"]
        .as_array_mut()
        .unwrap()
        .reverse();
    reordered["contract"]["bindings"]
        .as_array_mut()
        .unwrap()
        .reverse();
    fs::write(
        p.0.path().join("order.lock"),
        serde_json::to_vec(&reordered).unwrap(),
    )
    .unwrap();
    assert!(
        p.cli(&["diff", "sunder.lock", "order.lock", "--check"], 0)
            .contains("No semantic change")
    );
    fs::copy(
        p.0.path().join("sunder_storage_alt.wasm"),
        p.0.path().join("sunder_storage.wasm"),
    )
    .unwrap();
    p.cli(&["validate", "sunder.toml"], 0);
    assert!(
        p.cli(&["verify", "sunder.toml"], 1)
            .contains("artifact mismatch for storage")
    );
    assert!(p.candidate(BASE).contains("Artifact storage"));
    p.cli(
        &[
            "run",
            "sunder.toml",
            "--locked",
            "--lockfile",
            "candidate.lock",
            "--expect-contract",
            pin,
        ],
        1,
    );
    assert!(
        p.cli(
            &[
                "run",
                "sunder.toml",
                "--locked",
                "--lockfile",
                "candidate.lock"
            ],
            0
        )
        .contains("{8: 200042}")
    );
    fs::remove_file(p.0.path().join("sunder_storage.wasm")).unwrap();
    p.cli(&["lock", "sunder.toml", "--force"], 1);
    assert_eq!(approved, p.read("sunder.lock"));
    p.cli(&["inspect-lock", "candidate.lock"], 0);
    let args = ["diff", "sunder.lock", "candidate.lock", "--format", "json"];
    let report = p.cli(&args, 0);
    assert_eq!(report, p.cli(&args, 0));
    let diff: Value = serde_json::from_str(&report).unwrap();
    assert_eq!(diff["changes"].as_array().unwrap().len(), 1);
    assert_eq!(diff["changes"][0]["kind"], "artifact");
    fs::write(
        p.0.path().join("sunder.lock"),
        String::from_utf8(approved)
            .unwrap()
            .replace("multi-hop", "tampered"),
    )
    .unwrap();
    assert!(
        p.cli(&["verify", "sunder.toml"], 1)
            .contains("inconsistent contract identity")
    );
    p.cli(&args, 1);
}
#[test]
fn compare_enforced_authority_and_rebinding() {
    let p = Project::new();
    p.cli(&["lock", "sunder.toml"], 0);
    let expanded = BASE
        .replace(
            "[components.plugin]",
            "[components.plugin]\ncapabilities=['protected-kv']",
        )
        .replace(
            "[components.relay]",
            "[components.relay]\ncapabilities=['protected-kv']",
        );
    let changes = p.candidate(&expanded);
    assert!(changes.contains("Direct grant added plugin -> protected-kv"));
    assert!(
        changes.contains(
            "plugin -> relay -> protected-kv, plugin -> relay -> storage -> protected-kv"
        )
    );
    assert!(
        p.cli(
            &[
                "run",
                "sunder.toml",
                "--locked",
                "--lockfile",
                "candidate.lock"
            ],
            0
        )
        .contains("Protected write by plugin: authorized")
    );
    let revoked = BASE.replace("capabilities = [\"protected-kv\"]", "");
    let changes = p.candidate(&revoked);
    assert!(changes.contains("Direct grant removed storage"));
    assert!(changes.contains("plugin -> relay -> storage -> protected-kv => unreachable"));
    assert!(
        p.cli(
            &[
                "run",
                "sunder.toml",
                "--locked",
                "--lockfile",
                "candidate.lock"
            ],
            0
        )
        .contains("Protected map: {}")
    );
    let two = format!("{BASE}\n[components.second]\nartifact='sunder_storage.wasm'");
    p.manifest(&two);
    p.cli(&["lock", "sunder.toml", "--force"], 0);
    let rebound = two.replace("provider = \"storage\"", "provider = \"second\"");
    assert!(p.candidate(&rebound).contains("Binding: relay"));
    let reverse = p.cli(&["diff", "candidate.lock", "sunder.lock"], 0);
    assert!(reverse.contains("unreachable => plugin -> relay -> storage -> protected-kv"));
    // Approve the unprivileged selection, then attempt to regain indirect access.
    p.cli(&["lock", "sunder.toml", "--force"], 0);
    assert!(
        p.candidate(&two)
            .contains("unreachable => plugin -> relay -> storage -> protected-kv")
    );
    p.cli(&["lock", "sunder.toml", "--force"], 0);
    let changes = p.candidate(&format!("{rebound}\ncapabilities=['protected-kv']"));
    assert!(changes.contains(
        "plugin -> relay -> storage -> protected-kv => plugin -> relay -> second -> protected-kv"
    ));
    let candidate = p.cli(
        &[
            "run",
            "sunder.toml",
            "--locked",
            "--lockfile",
            "candidate.lock",
        ],
        0,
    );
    assert!(candidate.contains("Protected write by second: authorized"));
}
#[test]
fn complete_verification_precedes_first_initializer() {
    let p = Project::new();
    let trap = format!("{BASE}\n[components.aaa]\nartifact='start.wasm'");
    p.manifest(&trap);
    fs::write(p.0.path().join("start.wasm"),wat::parse_str("(component (core module $m (func $f unreachable) (start $f)) (core instance (instantiate $m)))").unwrap()).unwrap();
    p.cli(&["lock", "sunder.toml"], 0);
    p.cli(&["verify", "sunder.toml"], 0);
    // This invocation passes verification before the actual initializer traps.
    let result = Command::new(env!("CARGO_BIN_EXE_sunder"))
        .current_dir(p.0.path())
        .args(["run", "sunder.toml", "--locked"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("initializing aaa"));
    fs::copy(
        p.0.path().join("sunder_storage_alt.wasm"),
        p.0.path().join("sunder_storage.wasm"),
    )
    .unwrap();
    assert!(
        p.cli(&["run", "sunder.toml", "--locked"], 1)
            .contains("artifact mismatch for storage")
    );
}
#[test]
fn structural_errors_and_profile_compatibility() {
    let p = Project::new();
    p.cli(&["lock", "sunder.toml"], 0);
    let bytes = p.read("sunder.lock");
    let base: Value = serde_json::from_slice(&bytes).unwrap();
    for (field, index, property, value, reason) in [
        ("bindings", 0, "provider", "absent", "unknown component"),
        ("bindings", 0, "export", "other", "unsupported interface"),
        ("bindings", 0, "consumer", "relay", "conflicting binding"),
        ("components", 1, "id", "plugin", "duplicate component"),
    ] {
        let mut edited = base.clone();
        edited["contract"][field][index][property] = value.into();
        fs::write(
            p.0.path().join("bad.lock"),
            serde_json::to_vec(&edited).unwrap(),
        )
        .unwrap();
        assert!(p.cli(&["inspect-lock", "bad.lock"], 1).contains(reason));
    }
    // Re-pin canonical bytes independently of Contract::from_composition.
    let compact = String::from_utf8(bytes)
        .unwrap()
        .split_whitespace()
        .collect::<String>();
    let payload = compact
        .split_once(",\"contract\":")
        .unwrap()
        .1
        .strip_suffix('}')
        .unwrap()
        .replace("51.0.1", "51.0.2");
    let id = Digest::hash(&[b"SUNDER/contract/1\0", payload.as_bytes()].concat());
    fs::write(
        p.0.path().join("engine.lock"),
        format!(r#"{{"contract_id":"{id}","contract":{payload}}}"#),
    )
    .unwrap();
    assert!(
        p.cli(&["diff", "sunder.lock", "engine.lock"], 0)
            .contains("Wasmtime: 51.0.1 => 51.0.2")
    );
    assert!(
        p.cli(&["verify", "sunder.toml", "--lockfile", "engine.lock"], 1)
            .contains("incompatible execution profile")
    );
}
#[test]
fn components_ports_and_entrypoints_change_independently() {
    let p = Project::new();
    p.cli(&["lock", "sunder.toml"], 0);
    let copy = format!(
        "{BASE}\n[components.front]\nartifact='sunder_plugin.wasm'\n[[bindings]]\nconsumer='front'\nprovider='relay'\nimport='sunder:demo/storage@0.1.0'\nexport='sunder:demo/storage@0.1.0'"
    );
    let changed = p.candidate(&copy.replace("component = \"plugin\"", "component = \"front\""));
    assert!(changed.contains("Component added front"));
    assert!(changed.contains("Entrypoint: plugin.run => front.run"));
    assert!(changed.contains("Binding: none => front"));
    assert!(
        p.cli(&["diff", "candidate.lock", "sunder.lock"], 0)
            .contains("Component removed front")
    );
    p.cli(&["lock", "sunder.toml", "--force"], 0);
    p.manifest(&copy);
    assert!(
        p.cli(&["verify", "sunder.toml"], 1)
            .contains("Entrypoint: front.run => plugin.run")
    );
    p.manifest(BASE);
    assert!(
        p.cli(&["verify", "sunder.toml"], 1)
            .contains("Component removed front")
    );
}

#[test]
fn an_additional_holder_survives_an_unchanged_shortest_witness() {
    let p = Project::new();
    let both = BASE.replace(
        "[components.relay]",
        "[components.relay]\ncapabilities=['protected-kv']",
    );
    p.manifest(&both.replace("capabilities = [\"protected-kv\"]", ""));
    p.cli(&["lock", "sunder.toml"], 0);
    p.candidate(&both);
    let json: Value = serde_json::from_str(&p.cli(
        &["diff", "sunder.lock", "candidate.lock", "--format", "json"],
        0,
    ))
    .unwrap();
    let change = json["changes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["kind"] == "indirect" && v["component"] == "plugin")
        .unwrap();
    assert_eq!(change["previous"][0], change["candidate"][0]);
    assert_eq!(change["candidate"][1]["holder"], "storage");
    assert_eq!(change["previous"].as_array().unwrap().len(), 1);
}

#[test]
fn unreadable_artifact_is_a_closed_failure() {
    use std::os::unix::fs::PermissionsExt;
    let p = Project::new();
    p.cli(&["lock", "sunder.toml"], 0);
    let path = p.0.path().join("sunder_storage.wasm");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    // Elevated test runners can read mode 000. A directory deterministically
    // exercises the same read error there.
    if fs::read(&path).is_ok() {
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
    }
    assert!(
        p.cli(&["run", "sunder.toml", "--locked"], 1)
            .contains("reading artifact")
    );
}

#[test]
fn locked_run_of_inspection_only_composition_fails_before_initialization() {
    let p = Project::new();
    fs::write(
        p.0.path().join("start.wasm"),
        wat::parse_str(
            "(component (core module $m (func $f unreachable) (start $f)) (core instance (instantiate $m)))",
        )
        .unwrap(),
    )
    .unwrap();
    p.manifest(
        "schema-version = 1\nname = 'inspect-only'\n[components.aaa]\nartifact = 'start.wasm'\n",
    );
    p.cli(&["lock", "sunder.toml"], 0);
    p.cli(&["verify", "sunder.toml"], 0);
    let out = Command::new(env!("CARGO_BIN_EXE_sunder"))
        .current_dir(p.0.path())
        .args(["run", "sunder.toml", "--locked"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Verified sha256:"));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("run requires an entrypoint"), "{stderr}");
    assert!(!stderr.contains("initializing aaa"), "{stderr}");
}

#[test]
fn diff_json_classifications_cover_all_change_categories() {
    let p = Project::new();
    p.cli(&["lock", "sunder.toml"], 0);
    let diff_classes = |prev: &str, cand: &str| -> Vec<String> {
        let json: Value =
            serde_json::from_str(&p.cli(&["diff", prev, cand, "--format", "json"], 0)).unwrap();
        json["classifications"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_owned())
            .collect()
    };

    // 1. Composition rename only -> composition_identity
    p.candidate(&BASE.replace("name = \"multi-hop\"", "name = \"renamed-hop\""));
    assert_eq!(
        diff_classes("sunder.lock", "candidate.lock"),
        vec!["composition_identity"]
    );

    // 2. Direct authority expansion only (grant plugin) -> authority_expansion
    p.candidate(&BASE.replace(
        "[components.plugin]",
        "[components.plugin]\ncapabilities = ['protected-kv']",
    ));
    assert_eq!(
        diff_classes("sunder.lock", "candidate.lock"),
        vec!["authority_expansion"]
    );

    // 3. Authority reduction (revoke storage) -> binding_or_path + authority_reduction
    p.candidate(&BASE.replace("capabilities = [\"protected-kv\"]", ""));
    assert_eq!(
        diff_classes("sunder.lock", "candidate.lock"),
        vec!["binding_or_path", "authority_reduction"]
    );

    // 4. Binding-only path shortening (plugin -> storage, same holder) -> binding_or_path
    let direct_path = BASE.replace("provider = \"relay\"", "provider = \"storage\"");
    let text_diff = p.candidate(&direct_path);
    assert!(text_diff.contains("(retargeted)"), "{text_diff}");
    assert_eq!(
        diff_classes("sunder.lock", "candidate.lock"),
        vec!["binding_or_path"]
    );

    // 5. Simultaneous expansion and reduction via changed grant holder ->
    //    binding_or_path + authority_expansion + authority_reduction
    let two = format!(
        "{BASE}\n[components.second]\nartifact = 'sunder_storage.wasm'\ncapabilities = ['protected-kv']"
    );
    p.manifest(&two);
    p.cli(&["lock", "sunder.toml", "--output", "base2.lock"], 0);
    p.manifest(&two.replace("provider = \"storage\"", "provider = \"second\""));
    p.cli(&["lock", "sunder.toml", "--output", "swap.lock"], 0);
    assert_eq!(
        diff_classes("base2.lock", "swap.lock"),
        vec![
            "binding_or_path",
            "authority_expansion",
            "authority_reduction",
        ]
    );

    // 6. Entrypoint change only -> entrypoint
    let with_front = format!(
        "{BASE}\n[components.front]\nartifact = 'sunder_plugin.wasm'\n[[bindings]]\nconsumer = 'front'\nimport = 'sunder:demo/storage@0.1.0'\nprovider = 'relay'\nexport = 'sunder:demo/storage@0.1.0'"
    );
    p.manifest(&with_front);
    p.cli(&["lock", "sunder.toml", "--output", "entry1.lock"], 0);
    p.manifest(&with_front.replace("component = \"plugin\"", "component = \"front\""));
    p.cli(&["lock", "sunder.toml", "--output", "entry2.lock"], 0);
    assert_eq!(
        diff_classes("entry1.lock", "entry2.lock"),
        vec!["entrypoint"]
    );

    // 7. Execution profile (Wasmtime version) change only -> execution_semantics
    let bytes = p.read("sunder.lock");
    let compact: String = String::from_utf8(bytes)
        .unwrap()
        .split_whitespace()
        .collect();
    let payload = compact
        .split_once(",\"contract\":")
        .unwrap()
        .1
        .strip_suffix('}')
        .unwrap()
        .replace("51.0.1", "51.0.2");
    let id = Digest::hash(&[b"SUNDER/contract/1\0", payload.as_bytes()].concat());
    fs::write(
        p.0.path().join("engine.lock"),
        format!(r#"{{"contract_id":"{id}","contract":{payload}}}"#),
    )
    .unwrap();
    assert_eq!(
        diff_classes("sunder.lock", "engine.lock"),
        vec!["execution_semantics"]
    );

    // 8. Artifact-only change -> artifact_identity
    fs::copy(
        p.0.path().join("sunder_storage_alt.wasm"),
        p.0.path().join("sunder_storage.wasm"),
    )
    .unwrap();
    p.candidate(BASE);
    assert_eq!(
        diff_classes("sunder.lock", "candidate.lock"),
        vec!["artifact_identity"]
    );
}
