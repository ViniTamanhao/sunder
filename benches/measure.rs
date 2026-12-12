//! Trusted synthetic workloads only. No external command-line inputs.
use std::{fs, hint::black_box, path::Path, time::Instant};
use sunder::{
    artifact::Digest,
    authority::Graph,
    composition::Composition,
    contract::{Contract, Verified},
    diff::Diff,
    runtime::run_unlocked,
};
use wasmtime::{Config, Engine, Instance, Module, Store, component::Component};

fn measure<T>(label: &str, mut setup: impl FnMut() -> T, mut work: impl FnMut(T)) {
    let mut samples = Vec::new();
    for i in 0..35 {
        let input = setup();
        let t = Instant::now();
        work(input);
        if i >= 4 {
            samples.push(t.elapsed().as_secs_f64() * 1e6);
        }
    }
    samples.sort_by(f64::total_cmp);
    println!("{label:26} {:10.3} {:10.3}", samples[15], samples[29]);
}
fn main() {
    println!("microseconds                  median        p95");
    let path = Path::new("examples/multi-hop/sunder.toml");
    let artifact = "target/wasm32-wasip2/release/sunder_plugin.wasm";
    let bytes = fs::read(artifact).unwrap();
    let source = fs::read_to_string(path).unwrap();
    measure(
        "parse TOML table",
        || (),
        |_| {
            black_box(toml::from_str::<toml::Table>(&source).unwrap());
        },
    );
    measure(
        "plugin read and hash",
        || (),
        |_| {
            black_box(Digest::hash(&fs::read(artifact).unwrap()));
        },
    );
    let engine = Engine::new(
        Config::new()
            .consume_fuel(true)
            .epoch_interruption(true)
            .max_wasm_stack(128 << 10),
    )
    .unwrap();
    measure(
        "plugin compile",
        || (),
        |_| {
            black_box(Component::from_binary(&engine, &bytes).unwrap());
        },
    );
    let load = || Composition::load(path).unwrap();
    let policy = load();
    let contract = Contract::from_composition(&policy).unwrap();
    measure(
        "prepare three",
        || (),
        |_| {
            black_box(load());
        },
    );
    measure(
        "project contract",
        || (),
        |_| {
            black_box(Contract::from_composition(&policy).unwrap());
        },
    );
    measure(
        "verify with preparation",
        || (),
        |_| {
            black_box(Verified::verify(path, &contract, None).unwrap());
        },
    );
    measure(
        "offline equal diff",
        || (),
        |_| {
            black_box(Diff::compare(&contract, &contract));
        },
    );
    measure(
        "graph and plugin BFS",
        || (),
        |_| {
            black_box(
                Graph::from_composition(&policy)
                    .authority("plugin")
                    .unwrap(),
            );
        },
    );
    measure("prepared three", load, |c| {
        assert_eq!(run_unlocked(c).receipt, Some(100042));
    });
    let dir = tempfile::tempdir().unwrap();
    let single = dir.path().join("single.toml");
    fs::write(&single,"schema-version=1\nname='single'\n[resources]\nfuel=100000\n[entrypoint]\ncomponent='one'\nexport='run'\n[components.one]\nartifact='one.wasm'").unwrap();
    for (label, body) in [
        ("prepared single", ""),
        ("prepared fuel trap", "(loop br 0)"),
    ] {
        let wasm = wat::parse_str(format!(
            r#"(component
 (core module $m (memory (export "m") 1)
 (func (export "run")(param i32)(result i32) {body} i32.const 0))
 (core instance $i (instantiate $m))
 (func (export "run")(param "sample" u16)(result (result u32))
 (canon lift (core func $i "run")(memory (core memory $i "m")))))"#
        ))
        .unwrap();
        fs::write(dir.path().join("one.wasm"), wasm).unwrap();
        measure(
            label,
            || Composition::load(&single).unwrap(),
            |c| {
                assert_eq!(
                    run_unlocked(c).failure,
                    if body.is_empty() { None } else { Some("fuel") }
                );
            },
        );
    }
    let provider = fs::canonicalize("target/wasm32-wasip2/release/sunder_storage.wasm").unwrap();
    let base = fs::read_to_string(&single).unwrap();
    for (kind, fixture) in [
        ("service", include_str!("../tests/fixtures/repeat.wat")),
        ("put", include_str!("../tests/fixtures/flood.wat")),
    ] {
        let extra = if kind == "service" {
            format!(
                r#"
[components.storage]
artifact='{}'
[[bindings]]
consumer='one'
provider='storage'
import='sunder:demo/storage@0.1.0'
export='sunder:demo/storage@0.1.0'
"#,
                provider.display()
            )
        } else {
            String::new()
        };
        fs::write(&single, format!("{base}{extra}")).unwrap();
        for n in [1, 400] {
            let text = fixture.replace(
                "br 0)\n      unreachable",
                &format!("local.get $n i32.const {n} i32.lt_u br_if 0) i32.const 16"),
            );
            fs::write(dir.path().join("one.wasm"), wat::parse_str(text).unwrap()).unwrap();
            measure(
                &format!("{kind} x{n}"),
                || Composition::load(&single).unwrap(),
                |c| {
                    let report = run_unlocked(c);
                    assert_eq!(report.failure, None);
                    assert_eq!(report.observations.usage.denied_writes, n);
                },
            );
        }
    }
    // Isolate instrumentation with a known terminating core module.
    let code = wat::parse_str(
        r#"(module (func (export "sum")(param i32)(result i32)(local i32)
 (loop $again local.get 0 local.get 1 i32.add local.set 1
 local.get 0 i32.const 1 i32.sub local.tee 0 br_if $again) local.get 1))"#,
    )
    .unwrap();
    for (label, fuel, epoch) in [
        ("core", false, false),
        ("core fuel", true, false),
        ("core fuel epoch", true, true),
    ] {
        let engine =
            Engine::new(Config::new().consume_fuel(fuel).epoch_interruption(epoch)).unwrap();
        let module = Module::new(&engine, &code).unwrap();
        let mut store = Store::new(&engine, ());
        if fuel {
            store.set_fuel(100000000).unwrap();
        }
        if epoch {
            store.set_epoch_deadline(1);
        }
        measure(
            &format!("{label} init"),
            || (),
            |_| {
                black_box(Instance::new(&mut store, &module, &[]).unwrap());
            },
        );
        let f = Instance::new(&mut store, &module, &[])
            .unwrap()
            .get_typed_func::<i32, i32>(&mut store, "sum")
            .unwrap();
        measure(
            label,
            || (),
            |_| {
                assert_eq!(f.call(&mut store, 50000).unwrap(), 1250025000);
            },
        );
    }
}
