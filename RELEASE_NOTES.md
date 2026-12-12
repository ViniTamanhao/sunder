# SUNDER v0.5.0 — Public alpha release notes

**Draft for maintainer review.** SUNDER helps developers review what WebAssembly components can do directly and what they might influence through dependencies. This experimental alpha targets x86-64 GNU/Linux.

## Try the moisture sensor

A sensor converts a raw reading of 2000 into 50% moisture. Replacing the preview service with a recorder leaves the reading unchanged and gives the sensor a route to a protected write.

From the extracted archive, compare both contracts before trying the update.

```sh
./sunder run moisture/sunder.toml --locked --sample 2000
./sunder diff moisture/sunder.lock moisture/update.lock
```

The diff identifies a changed sink binary, a direct grant, a newly reachable grant holder and an increase from one host call to two. The original approval rejects the update. After review, run the recorder with its own lock.

```sh
./sunder run moisture/update.toml --locked --lockfile moisture/update.lock --sample 2000
```

The recorder writes slot 1. Its grant allows any numeric key. Each invocation starts with an empty map.

## Changes since 0.4.1

- Supply a sample through `run --sample` or Rust’s `Verified::report_with_sample`. Review resource allocations from a parsed contract.
- Use `sunder COMMAND --help`, a standalone component starter and a Rust controller example.
- Prepare a Linux archive with the CLI, three guests, two manifests and contracts, WIT, starter sources, a worker example and license notices. [Installation instructions](INSTALL.md) cover the source build and archive.

## Compatibility

Manifest schema 1 and contract format 2 remain in use. The new `sunder-scalar-bounded-v3` profile permits any u16 input. The default remains 42. Previous profiles support offline inspection and comparison only.

Keep the old approval. Generate a separate record with `sunder lock sunder.toml --output candidate.lock`, compare it with `sunder diff sunder.lock candidate.lock` and review the changed profile and all other differences. Select the approved file explicitly with `--locked --lockfile candidate.lock`. Never regenerate an approval automatically on mismatch.

## Limits and reporting

One scalar service per consumer and a transient numeric map define the supported application boundary. Potential authority is conservative. Trust the delivery of your selected contract. Protect hostile inputs with external process isolation during preparation and execution. Guest quotas do not bound native compiler work or total process memory. The Rust API is experimental. Avoid production use.

[Report vulnerabilities privately](SECURITY.md). SUNDER uses the [MIT License](LICENSE). See [third-party notices](THIRD_PARTY.md).
