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
        .args([
            "-k",
            "1",
            "10",
            "prlimit",
            "--as=1073741824",
            "--",
            env!("CARGO_BIN_EXE_sunder"),
        ])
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
    let d = fixture(
        include_str!("fixtures/flood.wat"),
        &format!("{BASE}[resources]\ninstances_per_store=1"),
    );
    run(&d, "resource_count");
    let d = fixture(
        &guest("(memory 1)", ""),
        &format!("{BASE}[resources]\nmemory_bytes=131072"),
    );
    let v = run(&d, "");
    assert_eq!(v["usage"]["memory_reserved"]["a"], 131072);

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

#[test]
fn migration_and_preflight() {
    let d = fixture(&guest("", ""), BASE);
    let p = d.path();
    let lock = |file: &str| cli(p, &["lock", "sunder.toml", "--output", file], 0);
    lock("trusted");
    fs::write(
        p.join("sunder.toml"),
        format!("{BASE}[resources]\nfuel=1000000"),
    )
    .unwrap();
    lock("equivalent");
    assert_eq!(
        fs::read(p.join("trusted")).unwrap(),
        fs::read(p.join("equivalent")).unwrap()
    );
    fs::write(p.join("sunder.toml"),format!("{BASE}[resources]\nfuel=2000000\ndeadline_ms=1000\n[components.a.resources]\nmemory_bytes=65536")).unwrap();
    lock("candidate");
    fs::remove_file(p.join("a.wasm")).unwrap();
    let reject = cli(
        p,
        &["run", "sunder.toml", "--locked", "--lockfile", "trusted"],
        1,
    );
    assert!(String::from_utf8_lossy(&reject.stderr).contains("resource policy"));
    let diff = || cli(p, &["diff", "trusted", "candidate", "--format", "json"], 0).stdout;
    let bytes = diff();
    assert_eq!(bytes, diff());
    let result: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(result["schema_version"], 2);
    assert_eq!(
        result["classifications"],
        serde_json::json!(["resource_limits_relaxed", "resource_limits_tightened"])
    );
    assert_eq!(result["changes"].as_array().unwrap().len(), 4);
    fs::write(p.join("legacy"), include_bytes!("fixtures/single.lock")).unwrap();
    let err = cli(p, &["verify", "sunder.toml", "--lockfile", "legacy"], 1);
    assert!(String::from_utf8_lossy(&err.stderr).contains("inspection-only"));
    let diff = cli(p, &["diff", "legacy", "candidate"], 0);
    let text = String::from_utf8(diff.stdout).unwrap();
    for term in ["schema 1", "schema 2", "unrecorded", "Component added"] {
        assert!(text.contains(term));
    }
}
#[test]
fn inputs() {
    let d = fixture("(component)", BASE);
    let p = d.path();
    let reject = |name: &str, reason: &str| {
        let out = cli(p, &["validate", name], 1);
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(reason),
            "{out:?}"
        );
    };
    let path = p.join("bad");
    fs::File::create(&path).unwrap().set_len(65537).unwrap();
    reject("bad", "exceeds");
    reject(".", "regular file");
    fs::File::create(&path).unwrap().set_len(262145).unwrap();
    assert!(
        String::from_utf8_lossy(&cli(p, &["inspect-lock", "bad"], 1).stderr).contains("exceeds")
    );
    assert!(
        Command::new("mkfifo")
            .arg(p.join("pipe"))
            .status()
            .unwrap()
            .success()
    );
    reject("pipe", "regular file");
    for (input, reason) in [
        ("fuel=0", "fuel"),
        ("fuel=-1", "invalid"),
        ("fuel=1000000001", "fuel"),
        ("fuel=18446744073709551616", "expected u64"),
        ("unknown=1", "unknown field"),
    ] {
        fs::write(&path, format!("{BASE}[resources]\n{input}")).unwrap();
        reject("bad", reason);
    }
    let mut manifest = BASE.to_string();
    for i in 0..32 {
        manifest += &format!("[components.c{i}]\nartifact='a.wasm'\n");
    }
    fs::write(&path, manifest).unwrap();
    reject("bad", "too many components");
    let edge = "[[bindings]]\nconsumer='a'\nprovider='a'\nimport='x'\nexport='x'\n";
    fs::write(&path, format!("{BASE}{}", edge.repeat(33))).unwrap();
    reject("bad", "too many bindings");
    let mut chain = BASE.to_string();
    for i in 0..8 {
        chain += &format!("[components.c{i}]\nartifact='a.wasm'\n");
    }
    for i in 0..7 {
        chain += &format!(
            "[[bindings]]\nconsumer='c{i}'\nprovider='c{}'\nimport='sunder:demo/storage@0.1.0'\nexport='sunder:demo/storage@0.1.0'\n",
            i + 1
        );
    }
    fs::write(&path, chain).unwrap();
    reject("bad", "depth ceiling");
    fs::File::create(p.join("a.wasm"))
        .unwrap()
        .set_len((4 << 20) + 1)
        .unwrap();
    reject("sunder.toml", "exceeds");
    // A valid large custom section repeated under distinct identities.
    let bytes = wat::parse_str(format!(
        "(component (@custom \"pad\" \"{}\"))",
        "x".repeat(3500000)
    ))
    .unwrap();
    fs::write(p.join("a.wasm"), bytes).unwrap();
    let mut many = String::from("schema-version=1\nname='many'\n");
    for i in 0..5 {
        many += &format!("[components.c{i}]\nartifact='a.wasm'\n");
    }
    fs::write(&path, many).unwrap();
    reject("bad", "exceeds");
}

#[test]
fn engine_declared_maxima() {
    let memory = guest("", "i32.const 1 memory.grow drop")
        .replace("(export \"mem\") 1", "(export \"mem\") 1 1");
    let table = guest(
        "(table 1 1 funcref)",
        "ref.null func i32.const 1 table.grow 0 drop",
    );
    for (wat, reason) in [(memory, "memory_allocation"), (table, "table_allocation")] {
        let v = run(&fixture(&wat, BASE), reason);
        assert_eq!(v["execution"]["phase"], "entrypoint");
    }
}

#[test]
fn contract_resource_validation_and_mixed_changes() {
    let d = fixture(&guest("", ""), BASE);
    let p = d.path();
    let lock = |file: &str| cli(p, &["lock", "sunder.toml", "--output", file], 0);
    lock("trusted");
    for (policy, reason) in [
        (
            "[components.a.resources]\nfuel=1000001",
            "outside store share",
        ),
        (
            "[components.a.resources]\ntable_elements=1",
            "unknown field",
        ),
        ("[components.ghost.resources]\nfuel=1", "artifact"),
        ("[resources]\nmemories_per_store=9", "memories_per_store"),
        ("[resources]\nmax_call_depth=7", "max_call_depth"),
        ("[resources]\ndeadline_ms=30001", "deadline_ms"),
        ("[resources]\nmemory_bytes='2 MiB'", "invalid type"),
        ("[resources]\nmax_host_calls=0", "max_host_calls"),
        (
            "[components.b]\nartifact='a.wasm'\n[resources]\nfuel=1",
            "outside store share",
        ),
    ] {
        fs::write(p.join("sunder.toml"), format!("{BASE}{policy}")).unwrap();
        let out = cli(p, &["validate", "sunder.toml"], 1);
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(reason),
            "{out:?}"
        );
    }
    for policy in [
        "[components.a.resources]\nfuel=100",
        "[resources]\ndeadline_ms=100",
        "[resources]\nmax_host_calls=2000",
    ] {
        fs::write(p.join("sunder.toml"), format!("{BASE}{policy}")).unwrap();
        let out = cli(
            p,
            &["run", "sunder.toml", "--locked", "--lockfile", "trusted"],
            1,
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("contract mismatch"));
    }
    fs::write(
        p.join("sunder.toml"),
        format!("{BASE}capabilities=['protected-kv']\n[resources]\nmax_host_calls=2000"),
    )
    .unwrap();
    lock("mixed");
    let out = cli(p, &["diff", "trusted", "mixed", "--format", "json"], 0);
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        v["classifications"],
        serde_json::json!(["authority_expansion", "resource_limits_relaxed"])
    );
    let mut v: Value = serde_json::from_slice(&fs::read(p.join("trusted")).unwrap()).unwrap();
    v["contract"]["components"][0]["allocation"]["fuel"] = 1000001.into();
    fs::write(p.join("invalid"), serde_json::to_vec(&v).unwrap()).unwrap();
    let out = cli(p, &["inspect-lock", "invalid"], 1);
    assert!(String::from_utf8_lossy(&out.stderr).contains("outside store share"));
}

#[test]
fn consistent_cli_reports() {
    let d = fixture(
        &guest("(func $s unreachable)(start $s)", ""),
        "schema-version=1\nname='inspect'\n[components.a]\nartifact='a.wasm'",
    );
    let p = d.path();
    cli(p, &["lock", "sunder.toml"], 0);
    for locked in [false, true] {
        for format in ["text", "json"] {
            let mut args = vec!["run", "sunder.toml", "--format", format];
            if locked {
                args.push("--locked");
            }
            let out = cli(p, &args, 1);
            let err = String::from_utf8(out.stderr).unwrap();
            assert!(
                err.contains("run requires an entrypoint")
                    && !err.contains("Terminated")
                    && !err.contains("initializing")
            );
            if format == "json" {
                assert!(out.stdout.is_empty());
            }
        }
    }
    let multi = include_str!("../examples/multi-hop/sunder.toml").replace(
        "../../target",
        concat!(env!("CARGO_MANIFEST_DIR"), "/target"),
    );
    for (limit, code) in [
        ("", 0),
        ("max_host_calls=4\nmax_protected_entries=1", 0),
        ("max_host_calls=3", 1),
    ] {
        fs::write(
            p.join("sunder.toml"),
            format!("{multi}\n[resources]\nmax_observations=1\n{limit}"),
        )
        .unwrap();
        let plain = cli(p, &["run", "sunder.toml"], code);
        let explicit = cli(p, &["run", "sunder.toml", "--format", "text"], code);
        assert_eq!(plain, explicit);
        let json = cli(p, &["run", "sunder.toml", "--format", "json"], code);
        let report: Value = serde_json::from_slice(&json.stdout).unwrap();
        let dropped = if code == 0 { 3 } else { 2 };
        assert_eq!(report["usage"]["dropped"], dropped);
        assert!(String::from_utf8(plain.stdout).unwrap().contains(&format!(
            "Observations truncated: 1 recorded, {dropped} dropped"
        )));
    }
}

#[test]
fn no_internal_handles() {
    let wat = include_str!("fixtures/internal-handle.wat");
    let v = run(&fixture(wat, BASE), "component_handles");
    assert_eq!(v["execution"]["phase"], "initialization");
    let late = wat.replace("(start $start)", "").replace(
        "(result i32) i32.const 0",
        "(result i32) call $start i32.const 0",
    );
    let v = run(&fixture(&late, BASE), "component_handles");
    assert_eq!(v["execution"]["phase"], "entrypoint");
}
#[test]
fn bounded_reservations_and_memory64() {
    // Two stores, each with two memory32s and one memory64. Relocate both index widths.
    let body = r#"i32.const 40 memory.grow 0 i32.const 1 i32.ne if unreachable end
 i64.const 40 memory.grow 2 i64.const 1 i64.ne if unreachable end
 i32.const 2621440 i32.const 42 i32.store
 i64.const 2621440 i32.const 42 i32.store 2"#;
    let wat = guest("(memory 1) (memory i64 1)", body);
    let total = 2 * 83 * 65536;
    let manifest = |bytes| {
        format!("{BASE}[components.b]\nartifact='a.wasm'\n[resources]\nmemory_bytes={bytes}")
    };
    let v = run(&fixture(&wat, &manifest(total)), "");
    assert_eq!(v["usage"]["memory_reserved"]["a"], 83 * 65536);
    assert_eq!(v["usage"]["memory_reserved"]["b"], 3 * 65536);
    run(&fixture(&wat, &manifest(total - 1)), "memory_bytes");
    let invalid = guest("(memory i64 1)", "i64.const 65536 i32.load 1 drop");
    run(&fixture(&invalid, BASE), "guest_trap");
}

fn one_put(before: &str) -> String {
    let s = include_str!("fixtures/flood.wat");
    let (prefix, _) = s.split_once("(loop").unwrap();
    let (_, suffix) = s.split_once("(core instance $env").unwrap();
    format!(
        "{prefix}{before} (call $put (i32.const 7) (i32.const 42) (i32.const 0)) i32.const 16)) (core instance $env{suffix}"
    )
}
#[test]
fn exclusive_fuel_at_put_and_return() {
    let wat = one_put("");
    for (fuel, attempts, writes, reason) in [
        (1, 0, 0, "fuel"),
        (2, 1, 0, "fuel"),
        (5, 1, 0, "fuel"),
        (6, 1, 1, "fuel"),
        (7, 1, 1, ""),
    ] {
        let d = fixture(
            &wat,
            &format!("{BASE}capabilities=['protected-kv']\n[resources]\nfuel={fuel}"),
        );
        let v = run(&d, reason);
        assert_eq!(v["usage"]["host_attempts"], attempts);
        assert_eq!(v["usage"]["authorized_writes"], writes);
        assert_eq!(v["execution"]["protected_entries"], writes);
        if reason.is_empty() {
            assert_eq!(v["usage"]["fuel_used"]["a"], 6);
        }
    }
}
#[test]
fn bulk_interruption_is_observed_before_protected_write() {
    let wat = one_put(
        "(drop (memory.grow (i32.const 767))) (memory.fill (i32.const 0) (i32.const 0) (i32.const 50331648))",
    );
    for (fuel, ms, reason) in [
        (1000, 2000, "fuel"),
        (1000000000, 2, "deadline_ms"),
        (1000000000, 2000, ""),
    ] {
        let d = fixture(
            &wat,
            &format!(
                "{BASE}capabilities=['protected-kv']\n[resources]\nfuel={fuel}\ndeadline_ms={ms}"
            ),
        );
        let v = run(&d, reason);
        assert_eq!(
            v["execution"]["protected_entries"],
            u32::from(reason.is_empty())
        );
    }
}

#[test]
fn post_return_fuel_and_malformed_results() {
    let post = guest("(func (export \"post\") (param i32) (loop br 0))", "").replace(
        "(memory (core memory $i \"mem\"))",
        "(memory (core memory $i \"mem\")) (post-return (core func $i \"post\"))",
    );
    let v = run(
        &fixture(&post, &format!("{BASE}[resources]\nfuel=10000")),
        "fuel",
    );
    assert_eq!(v["execution"]["phase"], "entrypoint");
    assert!(v["execution"]["receipt"].is_null());
    for wat in [
        guest("", "i32.const 0 i32.const 2 i32.store8"),
        guest("", "").replace("i32.const 0))", "i32.const 65536))"),
    ] {
        let v = run(&fixture(&wat, BASE), "runtime_error");
        assert!(v["execution"]["receipt"].is_null());
        assert_eq!(v["execution"]["protected_entries"], 0);
    }
}

#[test]
fn maximum_depth_and_recursive_guest() {
    let mut manifest = BASE.to_string();
    for n in 1..=6 {
        let provider = format!("node{n}");
        let consumer = if n == 1 {
            "a".to_string()
        } else {
            format!("node{}", n - 1)
        };
        let artifact = if n == 6 { "leaf.wasm" } else { "relay.wasm" };
        manifest += &format!(
            "[components.{provider}]\nartifact='{artifact}'\n[[bindings]]\nconsumer='{consumer}'\nprovider='{provider}'\nimport='sunder:demo/storage@0.1.0'\nexport='sunder:demo/storage@0.1.0'\n"
        );
    }
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    fs::write(p.join("sunder.toml"), manifest).unwrap();
    for (role, file) in [("plugin", "a"), ("relay", "relay"), ("storage", "leaf")] {
        fs::copy(
            format!("target/wasm32-wasip2/release/sunder_{role}.wasm"),
            p.join(format!("{file}.wasm")),
        )
        .unwrap();
    }
    let v = run(&d, "");
    assert_eq!(v["usage"]["peak_depth"], 6);
    let leaf = include_str!("fixtures/trapping-storage.wat")
        .replace(
            "(func (export \"record\")",
            "(func $deep call $deep) (func (export \"record\")",
        )
        .replace("unreachable", "call $deep unreachable");
    fs::write(p.join("leaf.wasm"), wat::parse_str(leaf).unwrap()).unwrap();
    let v = run(&d, "wasm_stack");
    assert_eq!(v["usage"]["peak_depth"], 6);
    assert_eq!(v["execution"]["component"], "node6");
}

#[test]
fn large_wasm_backtrace_is_bounded() {
    let name = "deep".repeat(100);
    let module = format!(
        "(func ${name} (param i32) local.get 0 i32.eqz if unreachable end local.get 0 i32.const 1 i32.sub call ${name})"
    );
    let wat = guest(&module, &format!("i32.const 120 call ${name}"));
    let d = fixture(&wat, BASE);
    let out = cli(d.path(), &["run", "sunder.toml"], 1);
    let diagnostic = String::from_utf8(out.stderr).unwrap();
    assert!(diagnostic.contains("guest_trap"));
    assert!(diagnostic.contains("backtrace"));
    assert!(
        (8192..8400).contains(&diagnostic.len()),
        "length {}",
        diagnostic.len()
    );
}

#[test]
fn empty_caller_balance_blocks_initializer_and_delegation() {
    let start = one_put("")
        .replace(
            "(func (export \"run\") (param i32) (result i32) (local $n i32)",
            "(func $start",
        )
        .replace(
            "i32.const 16))",
            " ) (start $start) (func (export \"run\") (param i32) (result i32) i32.const 16))",
        );
    let d = fixture(
        &start,
        &format!("{BASE}capabilities=['protected-kv']\n[resources]\nfuel=5"),
    );
    let v = run(&d, "fuel");
    assert_eq!(v["execution"]["phase"], "initialization");
    assert_eq!(v["usage"]["host_attempts"], 1);
    assert_eq!(v["execution"]["protected_entries"], 0);
    let service = include_str!("fixtures/repeat.wat").replace("(loop", "(block");
    let manifest = format!(
        r#"{BASE}
[components.a.resources]
fuel=2
[components.b]
artifact='{}/target/wasm32-wasip2/release/sunder_storage.wasm'
capabilities=['protected-kv']
[[bindings]]
consumer='a'
provider='b'
import='sunder:demo/storage@0.1.0'
export='sunder:demo/storage@0.1.0'
"#,
        env!("CARGO_MANIFEST_DIR")
    );
    let v = run(&fixture(&service, &manifest), "fuel");
    assert_eq!(v["usage"]["component_attempts"], 1);
    assert_eq!(v["usage"]["peak_depth"], 0);
    assert_eq!(v["execution"]["protected_entries"], 0);
}

#[test]
fn previous_bounded_profile_is_offline_only() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path();
    let previous = include_bytes!("fixtures/single-v2.lock");
    fs::write(p.join("old"), previous).unwrap();
    fs::write(
        p.join("current"),
        include_bytes!("fixtures/single-bounded-v2.lock"),
    )
    .unwrap();
    cli(p, &["inspect-lock", "old"], 0);
    let result = cli(
        p,
        &["diff", "old", "current", "--format", "json", "--check"],
        2,
    );
    let v: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        v["classifications"],
        serde_json::json!(["execution_semantics"])
    );
    assert_eq!(v["changes"].as_array().unwrap().len(), 1);
    assert_eq!(v["changes"][0]["previous_schema"], 2);
    assert_eq!(v["changes"][0]["candidate_schema"], 2);
    let err = cli(
        p,
        &[
            "run",
            "missing.toml",
            "--locked",
            "--lockfile",
            "old",
            "--format",
            "json",
        ],
        1,
    );
    assert!(err.stdout.is_empty());
    assert!(String::from_utf8_lossy(&err.stderr).contains("inspection-only"));
    assert_eq!(fs::read(p.join("old")).unwrap(), previous);
}
