use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use sunder::{authority::Graph, composition::Composition, runtime::execute};
use tempfile::TempDir;

const BASE: &str = include_str!("../examples/storage-demo/sunder.toml");
const MULTI: &str = include_str!("../examples/multi-hop/sunder.toml");
const TRAP: &str = include_str!("fixtures/trapping-storage.wat");

fn example(name: &str) -> Composition {
    Composition::load(format!("examples/{name}/sunder.toml")).unwrap()
}

struct Fixture {
    dir: TempDir,
    path: PathBuf,
}
impl Fixture {
    fn new(text: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sunder.toml");
        let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
        fs::write(
            &path,
            text.replace("../../target", target.to_str().unwrap()),
        )
        .unwrap();
        Self { dir, path }
    }
    fn wasm(text: &str, role: &str, bytes: &[u8]) -> Self {
        let f = Self::new(&text.replace(
            &format!("../../target/wasm32-wasip2/release/sunder_{role}.wasm"),
            "test.wasm",
        ));
        fs::write(f.dir.path().join("test.wasm"), bytes).unwrap();
        f
    }
    fn error(&self) -> String {
        format!("{:#}", Composition::load(&self.path).err().unwrap())
    }
}

#[test]
fn original_and_multihop_guest_observations_match_inspection() {
    for name in ["storage-demo", "multi-hop", "revoked-grant"] {
        for sample in [0, 42, u16::MAX] {
            let composition = example(name);
            let graph = Graph::from_composition(&composition);
            let a = graph.authority("plugin").unwrap();
            assert!(a.direct_grants.is_empty());
            let expected: Vec<_> = if name == "multi-hop" {
                vec![("plugin", "relay"), ("relay", "storage")]
            } else {
                vec![("plugin", "storage")]
            };
            if name == "revoked-grant" {
                assert!(a.potential_indirect.is_empty());
            } else {
                assert_eq!(
                    a.potential_indirect[0]
                        .bindings
                        .iter()
                        .map(|b| (b.consumer.as_str(), b.provider.as_str()))
                        .collect::<Vec<_>>(),
                    expected
                );
            }
            let result = execute(composition, sample).unwrap();
            let granted = name != "revoked-grant";
            let value = u32::from(sample) + 100000;
            assert_eq!(result.receipt, granted.then_some(value));
            assert_eq!(
                result.observations.values,
                if granted {
                    BTreeMap::from([(7, value)])
                } else {
                    BTreeMap::new()
                }
            );
            assert_eq!(
                result.observations.attempts,
                [("plugin".into(), false), ("storage".into(), granted)]
            );
            assert_eq!(
                result
                    .observations
                    .calls
                    .iter()
                    .map(|(a, b)| (a.as_str(), b.as_str()))
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
    let missing = Composition::load("examples/missing-binding/sunder.toml")
        .err()
        .unwrap();
    assert!(format!("{missing:#}").contains("missing required binding"));
}

#[test]
fn independent_instances_and_shared_provider() {
    let source = BASE
        .replace("plugin", "front")
        .replace("sunder_front", "sunder_plugin")
        .replace("components.storage", "components.keeper")
        .replace("provider = \"storage\"", "provider = \"keeper\"");
    let source = format!(
        "{source}\n[components.other]\nartifact = \"../../target/wasm32-wasip2/release/sunder_plugin.wasm\"\n[components.empty]\nartifact = \"../../target/wasm32-wasip2/release/sunder_storage.wasm\"\n[[bindings]]\nconsumer = \"other\"\nimport = \"sunder:demo/storage@0.1.0\"\nprovider = \"keeper\"\nexport = \"sunder:demo/storage@0.1.0\""
    );
    for target in ["keeper", "empty"] {
        let f = Fixture::new(&source.replacen(
            "provider = \"keeper\"",
            &format!("provider = \"{target}\""),
            1,
        ));
        let policy = Composition::load(&f.path).unwrap();
        let g = Graph::from_composition(&policy);
        assert_eq!(
            g.authority("other").unwrap().potential_indirect[0].holder,
            "keeper"
        );
        assert_eq!(
            g.authority("front").unwrap().potential_indirect.len(),
            usize::from(target == "keeper")
        );
        let result = execute(policy, 42).unwrap();
        assert_eq!(result.observations.calls, [("front".into(), target.into())]);
        assert_eq!(
            result.observations.attempts,
            [("front".into(), false), (target.into(), target == "keeper")]
        );
    }
}

#[test]
fn artifact_validation_fails_closed() {
    for (role,bytes,reason) in [
        ("plugin",b"broken".to_vec(),"compiling component"),
        ("plugin",wat::parse_str("(module)").unwrap(),"compiling component"),
        ("plugin",wat::parse_str("(component)").unwrap(),"absent declared import"),
        ("storage",wat::parse_str("(component)").unwrap(),"absent declared export"),
        ("plugin",wat::parse_str("(component (import \"unapproved-host-op\" (func)))").unwrap(),"unapproved-host-op"),
        ("storage",wat::parse_str(TRAP.replace("u16","u32")).unwrap(),"expected (sample: u16)"),
        ("plugin",wat::parse_str("(component (import \"sunder:demo/protected-kv@0.1.0\" (instance (export \"put\" (func)))))").unwrap(),"absent declared import"),
    ] {
        let f=Fixture::wasm(BASE,role,&bytes);
        let error=f.error();
        for s in [role,"test.wasm","sunder.toml",reason] {assert!(error.contains(s),"{error}");}
    }
    let wrong_version = wat::parse_str(TRAP.replace("@0.1.0", "@0.1.1")).unwrap();
    assert!(
        Fixture::wasm(BASE, "storage", &wrong_version)
            .error()
            .contains("unsupported exported interface")
    );
    let missing = Fixture::new(&BASE.replace("sunder_plugin.wasm", "missing.wasm"));
    assert!(missing.error().contains("reading artifact"));
    let cyclic = Fixture::new(&MULTI.replace("provider = \"storage\"", "provider = \"relay\""));
    assert!(cyclic.error().contains("cycle"));
    let unbound = include_str!("../examples/missing-binding/sunder.toml");
    let unknown = wat::parse_str("(component (import \"unapproved-host-op\" (func)))").unwrap();
    assert!(
        Fixture::wasm(unbound, "plugin", &unknown)
            .error()
            .contains("unapproved-host-op")
    );
}

#[test]
fn preflight_checks_entry_and_host_signature() {
    let simple = "schema-version=1\nname='test'\n[components.one]\nartifact='test.wasm'\n";
    for (wat, entry, reason) in [
        ("(component)", true, "missing entrypoint"),
        (
            "(component (core module $m (func (export \"f\"))) (core instance $i (instantiate $m)) (func (export \"run\") (canon lift (core func $i \"f\"))))",
            true,
            "expected synchronous function",
        ),
        (
            "(component (import \"sunder:demo/protected-kv@0.1.0\" (instance (export \"put\" (func)))))",
            false,
            "checking mediated imports",
        ),
    ] {
        let f = Fixture::new(&format!(
            "{simple}{}",
            if entry {
                "[entrypoint]\ncomponent='one'\nexport='run'"
            } else {
                ""
            }
        ));
        fs::write(f.dir.path().join("test.wasm"), wat::parse_str(wat).unwrap()).unwrap();
        assert!(f.error().contains(reason), "{}", f.error());
    }
}

#[test]
fn nested_trap_uses_prepared_bytes_even_after_replacement() {
    let f = Fixture::wasm(MULTI, "storage", &wat::parse_str(TRAP).unwrap());
    let policy = Composition::load(&f.path).unwrap();
    fs::write(f.dir.path().join("test.wasm"), b"replaced").unwrap();
    let error = format!("{:#}", execute(policy, 42).unwrap_err());
    for reason in [
        "plugin calling relay",
        "relay calling storage",
        "unreachable",
    ] {
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn validation_and_inspection_do_not_run_initializers() {
    let f = Fixture::new(&format!("{BASE}\n[components.start]\nartifact='init.wasm'"));
    fs::write(f.dir.path().join("init.wasm"),wat::parse_str("(component (core module $m (func $start unreachable) (start $start)) (core instance (instantiate $m)))").unwrap()).unwrap();
    let policy = Composition::load(&f.path).unwrap();
    assert!(
        Graph::from_composition(&policy)
            .authority("start")
            .unwrap()
            .direct_grants
            .is_empty()
    );
    let error = format!("{:#}", execute(policy, 42).unwrap_err());
    assert!(
        error.contains("initializing start") && error.contains("unreachable"),
        "{error}"
    );
}

#[test]
fn direct_and_indirect_grants_are_independent_in_execution() {
    let both = MULTI.replace(
        "[components.plugin]",
        "[components.plugin]\ncapabilities = ['protected-kv']",
    );
    let fixture = Fixture::new(&both);
    let composition = Composition::load(&fixture.path).unwrap();
    let report = Graph::from_composition(&composition)
        .authority("plugin")
        .unwrap();
    assert_eq!(report.direct_grants, ["protected-kv"]);
    assert_eq!(report.potential_indirect[0].holder, "storage");
    let outcome = execute(composition, 42).unwrap();
    assert_eq!(
        outcome.observations.values,
        BTreeMap::from([(7, 100042), (99, 9000)])
    );
    assert_eq!(
        outcome.observations.attempts,
        [("plugin".into(), true), ("storage".into(), true)]
    );

    let revoked = Fixture::new(&MULTI.replace("capabilities = [\"protected-kv\"]", ""));
    let composition = Composition::load(&revoked.path).unwrap();
    let graph = Graph::from_composition(&composition);
    for id in ["plugin", "relay"] {
        assert!(graph.authority(id).unwrap().potential_indirect.is_empty());
    }
    let outcome = execute(composition, 42).unwrap();
    assert!(outcome.receipt.is_none());
    assert!(outcome.observations.values.is_empty());
    assert_eq!(outcome.observations.calls.len(), 2);
}

#[test]
fn verified_execution_retains_exact_compatible_provider() {
    use sunder::contract::{Contract, Verified};
    let artifacts = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/wasm32-wasip2/release");
    let fixture = Fixture::wasm(
        MULTI,
        "storage",
        &fs::read(artifacts.join("sunder_storage.wasm")).unwrap(),
    );
    let approved = Contract::from_composition(&Composition::load(&fixture.path).unwrap()).unwrap();
    let verified = Verified::verify(&fixture.path, &approved, Some(approved.id())).unwrap();
    fs::copy(
        artifacts.join("sunder_storage_alt.wasm"),
        fixture.dir.path().join("test.wasm"),
    )
    .unwrap();
    assert_eq!(
        verified.execute().unwrap().observations.values,
        BTreeMap::from([(7, 100042)])
    );
    let error = Verified::verify(&fixture.path, &approved, None)
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains("artifact mismatch for storage"));
    let candidate = Contract::from_composition(&Composition::load(&fixture.path).unwrap()).unwrap();
    assert_ne!(candidate.id(), approved.id());
    let diff = sunder::diff::Diff::compare(&approved, &candidate);
    assert!(matches!(
        diff.changes.as_slice(),
        [sunder::diff::Change::Artifact {
            component: "storage",
            ..
        }]
    ));
    assert_eq!(
        Verified::verify(&fixture.path, &candidate, None)
            .unwrap()
            .execute()
            .unwrap()
            .observations
            .values,
        BTreeMap::from([(8, 200042)])
    );
}

#[test]
fn initialization_order_and_capability_mediation() {
    // Component that calls protected-kv.put(key, val) in its core start function,
    // and optionally exports sunder:demo/storage@0.1.0 (which writes key+10, val+sample).
    let init_put = |key: u32, val: u32, export_storage: bool| {
        let storage_export = if export_storage {
            r#"
  (func $record (param "sample" u16) (result (result u32))
    (canon lift (core func $i "record") (memory $mem)))
  (instance $service (export "record-sample" (func $record)))
  (export "sunder:demo/storage@0.1.0" (instance $service))"#
        } else {
            ""
        };
        wat::parse_str(format!(
            r#"(component
  (import "sunder:demo/protected-kv@0.1.0" (instance $kv
    (type $err (enum "permission-denied"))
    (export "error-code" (type $err_t (eq $err)))
    (export "put" (func (param "key" u32) (param "value" u32) (result (result (error $err_t)))))))
  (alias export $kv "put" (func $put))
  (core module $mem_mod
    (memory (export "memory") 1))
  (core instance $mem_inst (instantiate $mem_mod))
  (alias core export $mem_inst "memory" (core memory $mem))
  (core func $put_core (canon lower (func $put) (memory $mem)))
  (core module $m
    (import "env" "memory" (memory 1))
    (import "env" "put" (func $put (param i32 i32 i32)))
    (func $init
      (call $put (i32.const {key}) (i32.const {val}) (i32.const 0)))
    (start $init)
    (func (export "record") (param $sample i32) (result i32)
      (call $put
        (i32.const {svc_key})
        (i32.add (i32.const {val}) (local.get $sample))
        (i32.const 0))
      (i32.store8 (i32.const 16) (i32.const 0))
      (i32.store (i32.const 20) (i32.add (i32.const {val}) (local.get $sample)))
      (i32.const 16)))
  (core instance $env
    (export "memory" (memory $mem))
    (export "put" (func $put_core)))
  (core instance $i (instantiate $m (with "env" (instance $env))))
  {storage_export}
)"#,
            svc_key = key + 10
        ))
        .unwrap()
    };

    // Component that calls storage.record-sample(5) during start and exports run.
    let init_caller = wat::parse_str(
        r#"(component
  (import "sunder:demo/storage@0.1.0" (instance $svc
    (export "record-sample" (func (param "sample" u16) (result (result u32))))))
  (alias export $svc "record-sample" (func $rec))
  (core module $mem_mod
    (memory (export "memory") 1))
  (core instance $mem_inst (instantiate $mem_mod))
  (alias core export $mem_inst "memory" (core memory $mem))
  (core func $rec_core (canon lower (func $rec) (memory $mem)))
  (core module $m
    (import "env" "memory" (memory 1))
    (import "env" "rec" (func $rec (param i32 i32)))
    (func $init
      (call $rec (i32.const 5) (i32.const 0)))
    (start $init)
    (func (export "run") (param $sample i32) (result i32)
      (i32.store8 (i32.const 16) (i32.const 0))
      (i32.store (i32.const 20) (local.get $sample))
      (i32.const 16)))
  (core instance $env
    (export "memory" (memory $mem))
    (export "rec" (func $rec_core)))
  (core instance $i (instantiate $m (with "env" (instance $env))))
  (func $run (param "sample" u16) (result (result u32))
    (canon lift (core func $i "run") (memory $mem)))
  (export "run" (func $run))
)"#,
    )
    .unwrap();

    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("aaa.wasm"), &init_caller).unwrap();
    fs::write(dir.path().join("bbb.wasm"), init_put(2, 200, false)).unwrap();
    fs::write(dir.path().join("ccc.wasm"), init_put(1, 100, true)).unwrap();
    fs::write(dir.path().join("ddd.wasm"), init_put(4, 400, false)).unwrap();
    let manifest = dir.path().join("sunder.toml");
    fs::write(
        &manifest,
        r#"schema-version = 1
name = "init-order"

[entrypoint]
component = "aaa"
export = "run"

[components.aaa]
artifact = "aaa.wasm"

[components.bbb]
artifact = "bbb.wasm"

[components.ccc]
artifact = "ccc.wasm"
capabilities = ["protected-kv"]

[components.ddd]
artifact = "ddd.wasm"
capabilities = ["protected-kv"]

[[bindings]]
consumer = "aaa"
import = "sunder:demo/storage@0.1.0"
provider = "ccc"
export = "sunder:demo/storage@0.1.0"
"#,
    )
    .unwrap();

    let policy = Composition::load(&manifest).unwrap();
    let outcome = execute(policy, 42).unwrap();
    assert_eq!(outcome.receipt, Some(42));
    // Ascending roots [aaa, bbb, ccc, ddd] with aaa -> ccc must initialize:
    // ccc (put 1=100 authorized), then aaa (calls ccc.record-sample(5) -> put 11=105 authorized),
    // then bbb (put 2=200 denied), then ddd (put 4=400 authorized).
    assert_eq!(
        outcome.observations.calls,
        vec![("aaa".into(), "ccc".into())]
    );
    assert_eq!(
        outcome.observations.attempts,
        vec![
            ("ccc".into(), true),
            ("ccc".into(), true),
            ("bbb".into(), false),
            ("ddd".into(), true),
        ]
    );
    assert_eq!(
        outcome.observations.values,
        BTreeMap::from([(1, 100), (4, 400), (11, 105)])
    );

    use sunder::contract::{Contract, Verified};
    let locked = || {
        let expected = Contract::from_composition(&Composition::load(&manifest).unwrap()).unwrap();
        Verified::verify(&manifest, &expected, None)
            .unwrap()
            .execute()
    };
    assert_eq!(
        locked().unwrap().observations.calls,
        outcome.observations.calls
    );
    let base = fs::read_to_string(&manifest).unwrap();
    for id in ["aaa", "ccc"] {
        fs::write(
            &manifest,
            format!("{base}\n[components.{id}.resources]\nfuel=1"),
        )
        .unwrap();
        let e = locked().unwrap_err();
        assert_eq!(
            e.downcast_ref::<wasmtime::Trap>(),
            Some(&wasmtime::Trap::OutOfFuel),
            "{e:#}"
        );
    }
}

#[test]
fn repeated_invocations_have_independent_ledgers() {
    use sunder::runtime::run_unlocked;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sunder.toml");
    let base = MULTI.replace(
        "../../target",
        concat!(env!("CARGO_MANIFEST_DIR"), "/target"),
    );
    for max in [2, 4, 2, 4] {
        fs::write(&path, format!("{base}\n[resources]\nmax_host_calls={max}")).unwrap();
        let report = run_unlocked(Composition::load(&path).unwrap());
        assert_eq!(report.failure, (max == 2).then_some("max_host_calls"));
        assert_eq!(report.protected_entries, usize::from(max == 4));
        assert_eq!(
            report.observations.usage.host_attempts,
            if max == 2 { 3 } else { 4 }
        );
    }
}
