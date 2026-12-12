//! Never enter a hostile guest in the test runner.
use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::TempDir;
const BASE: &str = "schema-version=1\nname='test'\n[entrypoint]\ncomponent='a'\nexport='run'\n[components.a]\nartifact='a.wasm'\n";
fn cli(dir: &Path, args: &[&str], code: i32) -> Output {
    let out = Command::new("timeout")
        .args(["-k", "1", "10", env!("CARGO_BIN_EXE_sunder")])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
    out
}
fn guest(module: &str, body: &str) -> String {
    format!(
        r#"(component (core module $m
 (memory (export "mem") 1) {module}
 (func (export "run") (param i32)(result i32) {body} i32.const 0))
 (core instance $i (instantiate $m))
 (func (export "run") (param "sample" u16)(result (result u32))
 (canon lift (core func $i "run")(memory (core memory $i "mem")))))"#
    )
}
fn fixture(wat: &str, manifest: &str) -> TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("a.wasm"), wat::parse_str(wat).unwrap()).unwrap();
    fs::write(d.path().join("sunder.toml"), manifest).unwrap();
    d
}
fn run(d: &TempDir, reason: &str) -> Value {
    let path = d.path();
    cli(path, &["lock", "sunder.toml", "--force"], 0);
    let out = cli(
        path,
        &["run", "sunder.toml", "--locked", "--format", "json"],
        i32::from(!reason.is_empty()),
    );
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        v["execution"]["failure"].as_str().unwrap_or(""),
        reason,
        "{v}"
    );
    assert_eq!(v["mode"], "locked");
    v
}
const LOOP: &str = "(loop br 0)";
#[test]
fn initialization_entry_and_deadline() {
    for (module, body, policy, reason, phase) in [
        ("", LOOP, "fuel=500", "fuel", "entrypoint"),
        (
            "(func $start (loop br 0))(start $start)",
            "",
            "fuel=500",
            "fuel",
            "initialization",
        ),
        (
            "",
            LOOP,
            "fuel=1000000000\ndeadline_ms=50",
            "deadline_ms",
            "entrypoint",
        ),
        ("", "unreachable", "fuel=10000", "guest_trap", "entrypoint"),
    ] {
        let d = fixture(
            &guest(module, body),
            &format!("{BASE}[resources]\n{policy}"),
        );
        let v = run(&d, reason);
        assert_eq!(v["execution"]["phase"], phase);
    }
}
#[test]
fn allocations() {
    for (module, body, policy, reason) in [
        ("", "", "memory_bytes=65535", "memory_bytes"),
        (
            "",
            "i32.const 1 memory.grow drop",
            "memory_bytes=65536",
            "memory_bytes",
        ),
        ("(memory 1)", "", "memory_bytes=100000", "memory_bytes"),
        ("(memory 1)", "", "memories_per_store=1", "resource_count"),
        (
            "(table 2 funcref)",
            "",
            "table_elements=1",
            "table_elements",
        ),
        (
            "(table 1 funcref)",
            "ref.null func i32.const 1 table.grow 0 drop",
            "table_elements=1",
            "table_elements",
        ),
        (
            "(table 1 funcref)(table 1 funcref)",
            "",
            "tables_per_store=1",
            "resource_count",
        ),
    ] {
        let d = fixture(
            &guest(module, body),
            &format!("{BASE}[resources]\n{policy}"),
        );
        run(&d, reason);
    }
    let d = fixture(
        &guest("", ""),
        &format!("{BASE}[components.b]\nartifact='a.wasm'\n[resources]\nmemory_bytes=120000"),
    );
    run(&d, "memory_bytes");
}
#[test]
fn delegation() {
    let multi = include_str!("../examples/multi-hop/sunder.toml").replace(
        "../../target",
        concat!(env!("CARGO_MANIFEST_DIR"), "/target"),
    );
    for (policy, reason) in [
        ("[resources]\nmax_call_depth=1", "max_call_depth"),
        ("[resources]\nmax_host_calls=2", "max_host_calls"),
        ("[resources]\nmax_component_calls=1", "max_component_calls"),
        ("[components.storage.resources]\nfuel=60", "fuel"),
        ("", ""),
    ] {
        let d = if reason == "fuel" {
            let mut text = format!("{multi}\n{policy}");
            let path = format!(
                "{}/target/wasm32-wasip2/release/sunder_storage.wasm",
                env!("CARGO_MANIFEST_DIR")
            );
            text = text.replace(&path, "a.wasm");
            fixture(
                &include_str!("fixtures/trapping-storage.wat")
                    .replace("unreachable", "(loop br 0) unreachable"),
                &text,
            )
        } else {
            fixture("(component)", &format!("{multi}\n{policy}"))
        };
        let v = run(&d, reason);
        if reason == "fuel" {
            assert_eq!(v["execution"]["component"], "storage");
            assert_eq!(v["usage"]["peak_depth"], 2);
        }
        if reason.is_empty() {
            assert_eq!(v["execution"]["receipt"], 100042);
            assert_eq!(v["usage"]["host_attempts"], 4);
        }
    }
}

#[test]
fn flooding() {
    let wat = include_str!("fixtures/flood.wat");
    let limits = "[resources]\nmax_host_calls=32\nmax_observations=3\nmax_protected_entries=2";
    let d = fixture(wat, &format!("{BASE}{limits}"));
    let v = run(&d, "max_host_calls");
    assert_eq!(v["usage"]["host_attempts"], 33);
    assert_eq!(v["usage"]["denied_writes"], 32);
    assert_eq!(v["usage"]["recorded"], 3);
    assert_eq!(v["usage"]["dropped"], 29);
    assert_eq!(v["execution"]["protected_entries"], 0);
    let granted = format!("{BASE}capabilities=['protected-kv']\n{limits}");
    let v = run(&fixture(wat, &granted), "max_protected_entries");
    assert_eq!(v["execution"]["protected_entries"], 2);
    assert_eq!(v["usage"]["authorized_writes"], 2);
    let v = run(
        &fixture(
            &wat.replace(
                "(local.get $n) (i32.const 42)",
                "(i32.const 1) (i32.const 42)",
            ),
            &granted.replace("entries=2", "entries=1"),
        ),
        "max_host_calls",
    );
    assert_eq!(v["execution"]["protected_entries"], 1);
    assert_eq!(v["usage"]["authorized_writes"], 32);
}
#[test]
fn repeat() {
    let base = format!(
        r#"{BASE}
[components.b]
artifact='{}/target/wasm32-wasip2/release/sunder_storage.wasm'
[[bindings]]
consumer='a'
provider='b'
import='sunder:demo/storage@0.1.0'
export='sunder:demo/storage@0.1.0'
"#,
        env!("CARGO_MANIFEST_DIR")
    );
    for (limit, reason) in [
        ("[resources]\nmax_component_calls=5", "max_component_calls"),
        ("[resources]\nmax_host_calls=10", "max_host_calls"),
        ("[components.b.resources]\nfuel=400", "fuel"),
    ] {
        let d = fixture(
            include_str!("fixtures/repeat.wat"),
            &format!("{base}{limit}"),
        );
        let v = run(&d, reason);
        assert!(v["usage"]["component_attempts"].as_u64().unwrap() > 1);
        assert_eq!(v["usage"]["peak_depth"], 1);
        if reason == "fuel" {
            assert_eq!(v["execution"]["component"], "b");
        } else {
            assert_eq!(v["usage"]["component_attempts"], 6);
            assert_eq!(v["usage"]["host_attempts"], 11);
        }
    }
}
