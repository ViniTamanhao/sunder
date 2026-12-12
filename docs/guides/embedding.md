# Embed verified execution

The Rust API is experimental. Pin the reviewed checkout, toolchain and Cargo.lock. Minor alpha versions may break source compatibility. In the checkout run `scripts/build-guests.sh` then `cargo run --locked --example controller -- 2000`. Expect `Soil moisture: 50%`. The [complete controller](../../examples/controller.rs) accepts only 12-bit input and checks that the returned percentage agrees with the written value.

For integration in another Cargo project, depend on the local `sunder` path. Separate review from execution.

1. `Composition::load(path)` validates, compiles and prelinks. Query `Graph::from_composition(&composition).authority("sensor")` to inspect direct grants and possible routes.
2. Use `Contract::from_composition(&composition)` to project a candidate. Inspect `candidate.resources()` and `candidate.allocation("sensor")`. Format 1 records lack these fields. Call `write(path, false)` to preserve existing approvals. Compare with `Diff::compare(&approved, &candidate)`.
3. At execution time obtain `Contract::read(path)` from a trusted channel. `Verified::verify(manifest_path, &approved, pin)` checks the optional independent digest and prepares the actual inputs. A previously inspected mutable path alone cannot carry the review decision.
4. Consume `verified.report_with_sample(raw)` once. Inspect `failure`, `phase`, `component`, `observations.usage` and `receipt`. `into_result()` propagates execution failures. A successful call can still have no receipt when the guest returned an error. Validate application results separately.

`Verified::execute` and `report` default to 42. The functions in `runtime` accepting a bare `Composition` are unlocked development APIs. Every invocation has fresh state. Keep native compilation and execution in a disposable worker for hostile input. [Worker setup](deployment.md)
