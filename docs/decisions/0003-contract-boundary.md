# ADR 3 · Verify exact bytes and retain the executable composition

Accepted for v0.3.0.

The compatibility experiment needs to distinguish two components with the same world and grants. Read local bytes once. Hash and check them before ordinary Wasmtime binary compilation. Retain the prepared instance in the validated composition. A privately constructed Verified owns that composition after the entire contract matches. Instantiation consumes it. Reopening a path after verification would introduce a replacement window.

Use RustCrypto sha2 0.10.9 already in Cargo.lock. Use the existing tempfile dependency on the host for same-directory publication. Neither library is linked into guest worlds. Typed Serde structs reject duplicate keys before map materialization. Schema 1 restricts authoritative strings and numbers, so a fixed field order and sorted sets suffice for independently reproducible canonical bytes. Golden fixtures cover the domain separator and exact payload. The adapter ID covers observable initialization order, scalar dispatch and broker semantics. The separately pinned engine version permits offline compatibility review.

Records are untrusted input until their delivery or independent expected ID is trusted. Exact-byte verification detects substitution relative to that expectation. A new self-consistent record can describe arbitrary code. [Contract specification](../execution-contracts.md)
