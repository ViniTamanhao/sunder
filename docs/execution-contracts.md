# Execution contracts · current format 2

Profile v3 accepts any caller-selected u16 sample (default 42) in locked and unlocked execution. The adapter binds that range. Each invocation supplies its own input and receives its own result and usage report. Neither enters the contract. Historical profiles fixed locked input at 42. All earlier adapters are offline only. The [v3 vector](../tests/fixtures/canonical-bounded-v3.json) hashes to `adbc1d10692efaccab570d6aec66c4db643871bde7fe9025ae8ffae54ae75a04`. [Decision](decisions/0009-sensor-input.md)

SUNDER 0.5.0 writes format 2. Its JSON envelope, ASCII restrictions, normalized order, ID-independent instance names and SHA-256 procedure follow the historical specification below with these changes.

* Both schema_version and canonicalization_version are 2. manifest_schema_version stays 1. The current adapter is `sunder-scalar-bounded-v3` and the required execution engine is 51.0.1.
* Append allocation after grants on every component, ordered fuel, memory_bytes, table_elements. Append resources after bindings on the payload with all twelve integers in [policy table order](resource-policy.md). No null, missing, duplicate, unknown or positional fields are permitted in either object. Readers check effective shares and ceilings. Declaration shorthand never enters canonical bytes.
* Hash ASCII `SUNDER/contract/2`, a zero byte and compact UTF-8 payload bytes. The [v0.4.0 canonical vector](../tests/fixtures/canonical-v2.json) for the historical empty component yields `eed8472612d27ac111a09bf7238f0e793d711f1c278cac54625b588354358cf0`. For that previous profile see [envelope](../tests/fixtures/single-v2.lock) and [multi-hop example](examples/multi-hop-v2.lock).
* Preserve scalar interfaces, provider order and caller grants. The profile adds the [accounting rules](resource-accounting.md), including fuel, epoch checks, 128 KiB guest stack, bounded native worker, store quotas and cumulative mediation. Changes to those semantics require profile review and versioning.
* Verify trusted selection and profile, validate current manifest and compare IDs, composition name, entry, bindings, grants, limits and allocations before artifact I/O. Verify each owned binary before compiling it. Finally require full payload equality. Both raised and lowered limits fail. The consuming verified object owns the exact preparations and policy.

The v0.4.0 adapter `sunder-scalar-bounded-v1` remains valid for offline review. The 0.4.1 [canonical bytes](../tests/fixtures/canonical-bounded-v2.json) yield `288eaacd1efcac39a213c4efe3b2985ae372f8de9b1f072b523c9d7f73a9697c`. The adapter is the only changed payload field in this [empty component record](../tests/fixtures/single-bounded-v2.lock) and the [0.4.1 multi-hop lock](examples/multi-hop-041.lock). It identifies the zero-handle limit, movable memory settings and stricter import checks. [ADR 8](decisions/0008-corrected-scalar-profile.md)

Both verify and locked run reject previous adapters before manifest or artifact access. An independent pin still applies to the exact selected record. Never reuse the previous digest for a new candidate. Unlocked runs always use the current semantics.

Format 1 remains readable offline within current input and graph size ceilings. Historical chains may exceed the execution depth ceiling. Never execute or verify a format 1 lock as a bounded contract. Review a separate candidate and select it deliberately.

```sh
sunder inspect-lock previous.lock
sunder lock sunder.toml --output candidate.lock
sunder diff previous.lock candidate.lock
sunder verify sunder.toml --lockfile candidate.lock
sunder run sunder.toml --locked --lockfile candidate.lock --format json
```

## Historical format 1 · v0.3 and v0.3.1


An operator records a validated local composition, reviews its declarations and preserves the resulting JSON through a trusted channel. Generating a candidate requires all the component artifacts. Offline review needs only the records. A checked-in [multi-hop lock](examples/multi-hop.lock) records one actual build.

## Wire format and identity

The envelope has exactly two fields, `contract_id` and `contract`. All payload fields below are mandatory. No authoritative fields exist outside the payload. The envelope digest is a consistency check. Presentation, the source manifest, artifact locators, timestamps, host build path and inspection output contribute zero bytes.

| Payload field in canonical order | Meaning |
| --- | --- |
| schema_version | JSON integer 1 |
| canonicalization_version | JSON integer 1 |
| manifest_schema_version | JSON integer 1 |
| adapter | String `sunder-scalar-v1` |
| wasmtime | Three dot-separated decimal u32 values with no leading zeros. Locked execution requires `51.0.1` |
| composition | Manifest name |
| entrypoint | JSON null for inspection-only compositions, otherwise an object ordered component, export |
| components | Nonempty array of objects ordered id, artifact_digest, grants |
| bindings | Array of objects ordered consumer, import, provider, export |

Read directly into typed structs with unknown and duplicate fields rejected. Require JSON objects at struct positions and all fields even for null or empty values. Require valid endpoints, supported interfaces, unique consumer ports, unique instance IDs, valid grants, a valid entry declaration and an acyclic graph. Offline checks cannot establish an export exists in a particular binary. Preparation checks that separately. The reader rejects unsupported schema, adapter and identity semantics.

Canonical bytes are UTF-8 JSON with exactly the field order above, no BOM, no whitespace between tokens and no final newline. Integers use unsigned decimal. Strings are double-quoted. All admissible string contents are ASCII and require no escaping in canonical form. Names match `[a-z][a-z0-9-]*`. Interface and capability names come from the fixed adapter registry. Digests use `sha256:` followed by precisely 64 lowercase hex digits. Input JSON escapes are decoded before reserialization. Sort components by ID, grants by capability, and bindings lexicographically by (consumer, import, provider, export), ascending by ASCII bytes. Duplicates fail even if identical. Arrays with no elements serialize as `[]`. Manifest defaults are resolved before recording. Lockfiles explicitly encode every empty array and absent entrypoint.

Compute SHA-256 over the concatenation of the 17 ASCII bytes of `SUNDER/contract/1`, one zero byte, and the canonical payload. Prefix the lowercase hex result with `sha256:`. Hashing the entire pretty file yields a different value. Whitespace, key order and equivalent declaration ordering in a valid input file are insignificant. This restricted encoding has its own version and golden vectors. It makes no JCS interoperability claim. [JSON](https://www.rfc-editor.org/rfc/rfc8259.html) · [JCS](https://www.rfc-editor.org/rfc/rfc8785.html)

### Worked vector

The empty component has the eight bytes `00 61 73 6d 0d 00 01 00`. Its SHA-256 is `24eaf3439a60c96764c4f2c92a0a81b52bd4fe5d5b91f090184a0f6486b1bf29`. One inspection-only instance named one in composition single produces these canonical bytes on a single line.

```json
{"schema_version":1,"canonicalization_version":1,"manifest_schema_version":1,"adapter":"sunder-scalar-v1","wasmtime":"51.0.1","composition":"single","entrypoint":null,"components":[{"id":"one","artifact_digest":"sha256:24eaf3439a60c96764c4f2c92a0a81b52bd4fe5d5b91f090184a0f6486b1bf29","grants":[]}],"bindings":[]}
```

An independent calculation from the repository root prints `f63046e163e534f28b32153da174d8ff0a14eed04f52ce92a0327dfb6c990522`.

```sh
(printf 'SUNDER/contract/1\000'; cat tests/fixtures/canonical.json) | sha256sum
```

The [complete envelope](../tests/fixtures/single.lock) and [canonical bytes](../tests/fixtures/canonical.json) are preserved as historical regression fixtures. An incompatible encoding needs a new format version.

## Execution profile

Schema 1 binds exact Wasmtime compatibility and adapter semantics. The adapter uses the pinned crate's default Engine with std, runtime, cranelift and component-model enabled and no default Cargo features. Start each invocation with a fresh empty numeric map. Each named instance has a distinct store. Initialize all instances, including disconnected ones. Visit roots in ascending component ID order, follow each consumer's sole provider chain to an initialized node or leaf, then initialize the uninitialized suffix in reverse. Guest initializers can have effects. This ordering rule is part of the adapter contract.

Use the synchronous sunder:demo/storage@0.1.0 adapter with one record-sample operation. Dispatch to the selected provider store. The protected-kv@0.1.0 adapter checks the caller's explicit protected-kv grant before every put. Only scalar values cross the service boundary. Invoke the selected run export with sample 42 in locked mode. The host supplies no WASI context. Witness paths, host diagnostics and the unlocked library's caller-selected sample supply no execution authority.

SUNDER 0.3.1 implements this profile without changing contract format 1 or existing contract identities. Its marketing version is informational. Any change to these semantics requires review and an incompatible adapter ID or schema where necessary. The engine version is an enforced constraint. A known adapter with another engine version can be compared offline. An unknown adapter cannot support a sound authority comparison. No field attests to the host executable, CPU, kernel, compiler or platform integrity.

## Preparation, persistence and verification

1. Resolve local TOML paths relative to the manifest. Read each declared artifact once per instance into owned bytes. SHA-256 covers the whole binary, including custom sections. Relocation and symlink names have no identity. Independently built artifacts may differ.
2. In verification, parse the expected lock, check its self-identity, optional independent pin and execution profile. Reject unexpected instances. Compare each expected artifact digest with the owned bytes before compiling them.
3. Compile those bytes with Component::from_binary. Check actual types and imports using the bounded registry and construct InstancePre. This stage never instantiates guests or accepts precompiled native input.
4. Compare the entire normalized payload derived from the prepared composition. On success, Verified owns that composition. Its consuming execute method uses the retained preparations. A failure exits before guest initialization and leaves the expected contract alone.
5. Generation uses the same validated composition, serializes and validates the complete candidate, then writes a unique temporary file in the destination directory. Before syncing and persisting, it sets file permissions: new lockfiles use `0o644 & !umask` (reading Linux `/proc/self/status`, defaulting to `0o022`), never granting group-write, world-write or execute bits; replacing an existing regular lockfile with `--force` preserves its existing permission bits. Sync the file, publish without clobber by default (atomic replacement with explicit `--force`), then sync the directory. Readers see a complete old or new record on a local Linux filesystem that supports these operations. Concurrent forced writers can replace one another. A directory sync failure after publication means crash durability is uncertain. Preserve trusted directory ownership and reviewed copies externally.

The expected record belongs in reviewed version control or another trusted channel. A caller can pass an independently trusted digest through --expect-contract. Changes to both declarations and a recomputed local lock can pass self-consistency. A trusted prior pin rejects that replacement. Hashes establish neither authorship nor safe behavior. A malicious verifier can ignore every check.
