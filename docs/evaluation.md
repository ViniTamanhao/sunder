# Reviewing the same sensor update with other tools

Internal evaluation on Linux. No participants or usability timings. The task was to identify a replacement sink, determine who could influence a write, check an increased operation allowance, reject stale approval and select the new implementation. The [two manifests](../examples/moisture/) have 26 and 27 lines including whitespace. All probes use trusted fixtures. Use the [worker](guides/deployment.md) for unfamiliar artifacts.

## Executed probes

**SUNDER 0.5.0.** From the built checkout, one `explain` query shows both the sensor's empty direct grant and the sink witness. One offline `diff` shows the changed sink digest, grant, indirect authority and attempt budget. No custom host code is needed with the supplied map. Starting from a proposed manifest requires generating a candidate first. [The script](../scripts/smoke.sh) checks stale rejection and explicit selection. A separate [sensor rebuild](tutorials/component.md) changed only the artifact and returned 75 for input 1500. The unchanged path did not excuse the replacement.

**[WAC](https://github.com/bytecodealliance/wac) 0.12.1.** Built with `cargo install --locked --version 0.12.1 wac-cli`. In a disposable directory containing the three staged guest files, run the following.

```sh
for v in preview recorder; do
  wac plug sunder_sensor.wasm --plug sunder_$v.wasm -o $v.wasm
  wac plug sunder_sensor.wasm --plug sunder_$v.wasm -t | grep '^  (import' || :
  sha256sum $v.wasm
done
```

One plug operation per variant produced valid components with distinct hashes (d86b7f19… and 7d48b887…). Preview had no outer import. Recorder exposed `sunder:demo/protected-kv@0.1.0`. This is useful evidence before building a host. WAC supports much broader composition, including explicit source wiring and graph resolution. The import alone cannot tell the reviewer whether the embedding grants it. This probe needed a separate digest check and host policy for approval, metering and attribution.

**[Wasmtime](https://docs.wasmtime.dev/api/wasmtime/struct.Store.html) 51.0.1.** A separate Rust binary used the same dependency line as [Cargo.toml](../Cargo.toml) with WAC's trusted outputs immediately above its crate directory. The complete reduced probe follows. Run with `timeout 10 cargo run --offline` after building it. It intentionally stops at the missing import.

```rust
use wasmtime::{Engine,Store,component::{Component,Linker}};
fn main() -> wasmtime::Result<()> {
    let engine = Engine::default();
    let linker = Linker::new(&engine);
    for bytes in [include_bytes!("../../preview.wasm").as_slice(),
                  include_bytes!("../../recorder.wasm").as_slice()] {
        let component = Component::from_binary(&engine,bytes)?;
        let mut store = Store::new(&engine, ());
        let instance = linker.instantiate(&mut store,&component)?;
        let run = instance.get_typed_func::<(u16,), (Result<u32,()>,)>(&mut store,"run")?;
        println!("{:?}",run.call(&mut store,(2000,))?);
    }
    Ok(())
}
```

The first returned `(Ok(50),)`. The second failed linking at the map import. Direct embedding is concise when the interface is already closed. The engine supplies typed linking, store data, fuel, epochs and limiters. Adding the map and preserving separate principal identities, cumulative policy, artifact comparison and review witnesses would be embedding work in this design. The bare probe supplies no such protections.

**[Spin](https://github.com/spinframework/spin/releases/tag/v4.3.1) 4.3.1 (33fa014).** To probe local composition, create `spin.toml` alongside the same files.

```toml
spin_manifest_version = 2
[application]
name = "moisture"
version = "0.1.0"
[[trigger.http]]
route = "/..."
component = "sensor"
[component.sensor]
source = "sunder_sensor.wasm"
[component.sensor.dependencies]
"sunder:demo/storage@0.1.0" = { path = "./sunder_preview.wasm" }
```

`spin doctor` reported no problems. Run `timeout 4 spin up --temp ./scratch --listen 127.0.0.1:0`, change preview to recorder and repeat with `./scratch2`. Neither served requests. The preview lacked HTTP exports and the recorder required the custom map. `diff scratch/spin.lock scratch2/spin.lock` showed only the source path change in these local records. This tests dependency resolution with an intentionally unmatched trigger. A fair application comparison would implement a trigger and map or adapt the application to Spin-native storage.

Spin already supports [selective dependency permissions](https://spinframework.dev/v4/writing-apps#dependency-permissions). Its CLI help documents `spin registry pull --prepare` and digest checks with `spin up --from-prepared`. These are separate from the local lock experiment. The [store implementation](https://github.com/spinframework/spin/blob/v4.3.1/crates/core/src/store.rs) provides resource controls. Prepared registry substitution, equivalent invocation partitioning and a holder-aware comparison were not tested.

## Documentation evidence and distribution

**wasmCloud v2** models [workloads](https://wasmcloud.com/docs/overview/workloads/) with components and optional services. Its [runtime](https://wasmcloud.com/docs/runtime/) supports host plugins, a plausible integration for a custom map. It addresses broader deployment needs. The corresponding binary pinning, per-instance budgets, approval boundary and reviewer effort for this task remain unmeasured. See [previous research](prior-art.md) for v1.

**OCI.** The [image manifest](https://github.com/opencontainers/image-spec/blob/main/manifest.md) identifies configuration and layers by descriptors. [Wasm package tools](https://github.com/bytecodealliance/wasm-pkg-tools) support pulling components by tag or digest. A registry manifest digest identifies a different object from a component binary digest. Neither covers SUNDER’s bindings and allocations. Keep registry access outside the runtime. A future separate fetch step could resolve an immutable descriptor, check media types, size, layer count and digests, bound any expansion, then stage exact component bytes locally. Require publisher authentication and protect cached bytes and credentials separately. The ordinary lock check must still hash the bytes compiled. A local bundle meets the current need without adding registry trust or networking.

## Decision

SUNDER shortened this specific review by bringing identity, binding, grant-holder explanation, numeric limits and execution selection into one workflow. WAC already made the new import apparent. Spin addresses substantial adjacent permission and distribution needs. No experiment establishes that equivalent tools cannot be assembled or that external reviewers will make better decisions. Keep the small reference runtime to test the consequences of review decisions. Ask independent reviewers to identify the grant, its effective scope, the budget change and an artifact-only substitution before approval. If they prefer existing runtimes, evaluate exporting analysis to those workflows before adding more adapters.
