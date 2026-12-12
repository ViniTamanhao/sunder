# Reviewing contract changes

Diff reads both envelopes, validates their structure, normalizes declarations and verifies both internal digests. It reconstructs a separate authority graph for each side. This operation requires no manifest, artifacts, linker, stores or guest code. It establishes what the records declare. Use verify against a trusted record to check current bytes.

Match instances only by ID. Additions and removals remain independent events. A changed artifact digest on a persistent ID is always reported, including when WIT types and every grant are unchanged. A different implementation can write another key using the very same permission.

Match bindings by `(consumer, import)`. Compare both endpoint IDs and both interface names. Missing sides represent addition or removal. A binding edit identifies addition, removal, retargeting, interface replacement or both retargeting and interface replacement; both JSON (`edit`) and text (`(added)`, `(removed)`, `(retargeted)`, etc.) reports display this edit kind. The interface-change and multi-import variants are exercised with synthetic edge pairs. Every changed edge is reported, even when reachability is unchanged. Schema 1 accepts only one interface identity. A contract using another identity is rejected during validation. An adapter change would require new comparison semantics.

Direct grants are set differences by component and capability. A direct change also identifies the candidate's indirect holders when present. For each origin follow at least one binding edge, then a terminal grant. Compare **all reachable holders** per capability, with one shortest labelled witness per holder. Empty-to-nonempty means a newly reachable indirect capability. Nonempty-to-empty means a loss. Two nonempty lists can show a changed path or changed holders. A component's own grant produces no indirect relationship in an executable acyclic composition.

For example, granting relay while storage retains its grant leaves protected-kv reachable from plugin. The candidate has witnesses to both relay and storage. Conversely, granting storage downstream of an already granted relay preserves plugin's shortest witness to relay and adds a witness to storage. The tests cover both using executable compositions.

A breadth-first traversal uses sorted outgoing edges and one predecessor per reached provider. It preserves the deterministic shortest explanation for each holder without enumerating all paths. An edge change can affect alternative paths even when selected witnesses remain identical. Review the edge records alongside the witnesses. The comparison cannot determine which path guest code takes, whether a path can exercise the full grant, or which declaration uniquely caused an observed effect.

## Output and automation

Original format 1 JSON contains schema_version, previous and candidate digest strings, changes and classifications. Each change has a kind. Component and grant events carry added booleans. Artifact and engine changes carry both values. Binding and entrypoint records carry both values with null for absence. Indirect changes include both witness arrays, each identifying the capability, terminal holder and ordered binding objects. A composition rename is its own change. A profile engine version difference is visible, while unknown schema or adapter semantics stop comparison.

Original events appear in composition, engine, entrypoint, sorted consumer port, then sorted component ID order. Within each component, instance or artifact events precede direct grants and indirect changes, ordered by capability. Witnesses follow deterministic breadth-first discovery order. Classifications use a fixed enum order. An empty change list means semantic equality. Authority expansion and reduction refer to configured grants or reachable holder relationships. Several classifications can coexist. No category expresses a vulnerability finding or automatic approval decision.

```sh
sunder diff sunder.lock candidate.lock
sunder diff sunder.lock candidate.lock --format json --check
```

Ordinary comparison exits 0 for any valid pair. Check mode exits 2 for differences and 0 for equality. Invalid input exits 1 with diagnostics on stderr. The JSON report stays on stdout. [Measured substitution transcript](experiments.md)

## Format 2 diff output

Both input generations use diff schema_version 2. Consumers must handle two new change kinds and three additional classifications. A profile event identifies both schemas and adapters under execution_semantics. Resource events precede the original event sequence, first in policy order then by sorted component ID and allocation field. Each has component (null for invocation), field, previous, candidate and classification. Missing sides use null and resource_policy_changed. This includes newly recorded fields and added or removed components. Historical absence supplies no numeric baseline. Numeric increases use resource_limits_relaxed and decreases resource_limits_tightened. The top-level classifications set contains every applicable category.

```text
Resource invocation fuel: 1000000 => 2000000 (relaxed)
Resource invocation max_component_calls: 1000 => 1 (tightened)
Resource component plugin fuel: 333333 => 666666 (relaxed)
Resource component relay fuel: 333333 => 666666 (relaxed)
Resource component storage fuel: 333333 => 666666 (relaxed)
```

This measured multi-hop change left authority unchanged. Changing component count can also change every surviving allocation. A larger observation buffer changes diagnostic retention. A shorter deadline can prevent useful work. Classifications describe numerical directions only. They neither rate security nor approve execution.

## v0.4.1 comparison

A difference in either schema_version or adapter emits a profile event and execution_semantics. A known profile change alone does not imply an authority change or numeric relaxation. For example, comparing the two recorded format 2 demos produced the following sole change.

```text
Execution profile: schema 2 sunder-scalar-bounded-v1 => schema 2 sunder-scalar-bounded-v2
```

Synthetic tests separate schema-only from adapter-only comparisons. The public reader still rejects unsupported schema/profile pairs.
