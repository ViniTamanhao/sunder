# CLI reference

Use `sunder COMMAND --help` for syntax, `sunder --version` for the host version. Supply paths before options. Explicit CLI paths resolve from the current directory. Artifact paths resolve from the manifest directory. Unknown, repeated or missing option values fail. Commands that read a manifest prepare all artifacts, including disconnected guests.

## Inspect and review

| Command | Result |
|---|---|
| `validate MANIFEST` | Check declarations, topology and actual interfaces without instantiation |
| `inspect MANIFEST [--component ID] [--format json]` | Show incident bindings, grants and shortest potential indirect witnesses |
| `explain MANIFEST ID protected-kv` | Report direct and indirect status independently and show a witness when reachable |
| `lock MANIFEST [--output FILE] [--force]` | Create a candidate. Default to sunder.lock beside the manifest. Only --force allows replacement |
| `inspect-lock FILE` | Inspect a record and authority paths offline |
| `diff PREVIOUS CANDIDATE [--format json] [--check]` | Compare validated records offline. Check mode exits 2 on changes |
| `verify MANIFEST [--lockfile FILE] [--expect-contract DIGEST]` | Verify all declarations and bytes against the selected record without starting guests |

## Execute

```text
sunder run MANIFEST --locked [--lockfile FILE] [--expect-contract DIGEST] [--sample U16] [--format json]
```

The default record is `sunder.lock` beside the manifest. An independent pin is `sha256:` followed by 64 lowercase hex digits. Pass it through a separate trusted channel. Verification failures never fall back. Text can print the verified ID before a later guest failure.

Use one to five ASCII decimal digits for `--sample` in 0..65535. The default is 42. The profile approves this range. The application decides which readings are meaningful. Pass `--format text` for the default presentation wherever JSON is supported.

For compatibility, omitting `--locked` runs current files without an approval. This development mode rejects lockfile and pin options. In a built checkout `demo` runs storage-demo unlocked and bare `inspect` inspects it. Either accepts one of `--revoke-grant` or `--remove-binding` to select a fixture. Use explicit paths outside the checkout.

## Status and diagnostics

- **0** means success, including unreachable queries, ordinary diffs and returned WIT errors. Check the receipt and denial counters.
- **1** means invalid arguments or inputs, incompatible profiles, mismatches, preparation or execution failures. Diagnostics use stderr and cap formatted errors at 8192 bytes plus prefix. Build missing guests, check artifact paths and use a separate lock and diff to investigate mismatches.
- **2** means a changed `diff --check`. A supervisor may supply its own status.

## JSON documents

Each successful JSON command writes one document on stdout. Errors before execution, including a missing entrypoint, give no JSON. Execution termination emits a report with status 1. These schemas are experimental.

- **inspect v1** includes schema_version, composition, bindings and components. Each component has component, direct_grants and potential_indirect. Witnesses include capability, holder and ordered bindings. Ordering is deterministic.
- **diff v2** includes previous and candidate identities, changes and classifications. See [change definitions](security-diffs.md).
- **run v1** contains schema_version, mode, contract_id (null if unlocked), status (completed or terminated), execution and usage. Keep the sample with the report externally. Execution includes resources, allocations, component, phase, receipt, failure and protected_entries. A completed null receipt means an application error. Failure categories include fuel, deadline_ms, wasm_stack, guest_trap, memory_bytes, table_elements, memory_allocation, table_allocation, resource_count, component_handles, exceeded max_* fields and runtime_error. Malformed ABI results can share runtime_error with host failures.
- **Usage** counts host_attempts, component_attempts, peak_depth, authorized_writes, denied_writes, recorded and dropped. Successful calls include maps fuel_used, memory_reserved and table_reserved. Empty maps after termination mean unavailable. JSON omits key values. Text shows the bounded map on successful execution and flags truncated observations.

[Try the review workflow](tutorials/review.md) · [Contract compatibility](execution-contracts.md)
