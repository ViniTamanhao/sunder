# Build an independent sensor

Start in an [extracted bundle](../../INSTALL.md) with rustup and a native linker. The `sensor` directory is a standalone Rust cdylib. The bundle includes the interface package, toolchain pin and a guest-only Cargo lock. You need no SUNDER source or native host build.

### Create your project

```sh
cp -r sensor my-sensor
cd my-sensor
rustup toolchain install 1.100.1 --profile minimal --target wasm32-wasip2
cat Cargo.toml
cat ../wit/demo.wit
cat src/lib.rs
```

The `sensor` world imports `sunder:demo/storage@0.1.0` and exports `run`. The starter uses `wit_bindgen::generate!` with path `../wit`. It supplies a global allocator and panic handler for a `no_std` guest. Keep those and the `export!(Sensor)` invocation. A core Wasm module lacks the component interface SUNDER checks. Use the component-producing target below.

### Implement calibration

For a new probe with wet and dry readings of 1000 and 3000, replace the entire `impl Guest for Sensor` block with this one. The intermediate multiplication fits u32 and the rounded result stays in 0..100.

```rust
impl Guest for Sensor {
    fn run(sample: u16) -> Result<u32, ()> {
        if sample > 4095 {
            return Err(());
        }
        let wet = 3000 - sample.clamp(1000, 3000);
        let percent = (u32::from(wet) * 100 + 1000) / 2000;
        sunder::demo::storage::record_sample(percent as u16)
    }
}
```

```sh
cargo build --release --locked --target wasm32-wasip2
cp target/wasm32-wasip2/release/sunder_sensor.wasm ../moisture/custom.wasm
cd ../moisture
sed 's/sunder_sensor.wasm/custom.wasm/' update.toml > custom.toml
cat custom.toml
```

### Register and review

The manifest selects `sensor.run`, sets `components.sensor.artifact` and binds the exact storage interface to `sink`. Only `components.sink.capabilities` contains `protected-kv`. Leave sensor grants empty. All imports must match the [supported interfaces](../manifest.md).

```sh
../sunder validate custom.toml
../sunder inspect custom.toml
../sunder lock custom.toml --output custom.lock
../sunder diff update.lock custom.lock
```

Expect a changed sensor digest even though its potential authority is unchanged. After reviewing the candidate, run it with a sample of 1500.

```sh
../sunder run custom.toml --locked --lockfile custom.lock --sample 1500
```

Expect 75 and a write to slot 1. If validation reports an unknown import, check the WIT world and whether a dependency introduced WASI services. SUNDER links only the registered synchronous adapters.
