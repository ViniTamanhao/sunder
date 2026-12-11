# Reviewing contract changes

Diff reads both envelopes, validates their structure, normalizes declarations and verifies both internal digests. It reconstructs a separate authority graph for each side. This operation requires no manifest, artifacts, linker, stores or guest code. It establishes what the records declare. Use verify against a trusted record to check current bytes.

Match instances only by ID. Additions and removals remain independent events. A changed artifact digest on a persistent ID is always reported, including when WIT types and every grant are unchanged. A different implementation can write another key using the very same permission.

Match bindings by `(consumer, import)`. Compare both endpoint IDs and both interface names. Missing sides represent addition or removal. A binding edit identifies addition, removal, retargeting, interface replacement or both retargeting and interface replacement; both JSON (`edit`) and text (`(added)`, `(removed)`, `(retargeted)`, etc.) reports display this edit kind. The interface-change and multi-import variants are exercised with synthetic edge pairs. Every changed edge is reported, even when reachability is unchanged. Schema 1 accepts only one interface identity. A contract using another identity is rejected during validation. An adapter change would require new comparison semantics.

Direct grants are set differences by component and capability. A direct change also identifies the candidate's indirect holders when present. For each origin follow at least one binding edge, then a terminal grant. Compare **all reachable holders** per capability, with one shortest labelled witness per holder. Empty-to-nonempty means a newly reachable indirect capability. Nonempty-to-empty means a loss. Two nonempty lists can show a changed path or changed holders. A component's own grant produces no indirect relationship in an executable acyclic composition.

For example, granting relay while storage retains its grant leaves protected-kv reachable from plugin. The candidate has witnesses to both relay and storage. Conversely, granting storage downstream of an already granted relay preserves plugin's shortest witness to relay and adds a witness to storage. The tests cover both using executable compositions.

A breadth-first traversal uses sorted outgoing edges and one predecessor per reached provider. It preserves the deterministic shortest explanation for each holder without enumerating all paths. An edge change can affect alternative paths even when selected witnesses remain identical. Review the edge records alongside the witnesses. The comparison cannot determine which path guest code takes, whether a path can exercise the full grant, or which declaration uniquely caused an observed effect.

## Output and automation

Format 1 JSON contains schema_version, previous and candidate digest strings, changes and classifications. Each change has a kind. Component and grant events carry added booleans. Artifact and engine changes carry both values. Binding and entrypoint records carry both values with null for absence. Indirect changes include both witness arrays, each identifying the capability, terminal holder and ordered binding objects. A composition rename is its own change. A profile engine version difference is visible, while unknown schema or adapter semantics stop comparison.

Events appear in composition, engine, entrypoint, sorted consumer port, then sorted component ID order. Within each component, instance or artifact events precede direct grants and indirect changes, ordered by capability. Witnesses follow deterministic breadth-first discovery order. Classifications use a fixed enum order. An empty change list means semantic equality. Authority expansion and reduction refer to configured grants or reachable holder relationships. Several classifications can coexist. No category expresses a vulnerability finding or automatic approval decision.

```sh
sunder diff sunder.lock candidate.lock
sunder diff sunder.lock candidate.lock --format json --check
```

Ordinary comparison exits 0 for any valid pair. Check mode exits 2 for differences and 0 for equality. Invalid input exits 1 with diagnostics on stderr. The JSON report stays on stdout. [Measured substitution transcript](experiments.md)
