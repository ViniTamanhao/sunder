# ADR 4 · Compare declarations and every reachable holder

Accepted for v0.3.0.

Reuse the component graph over declarations in each structurally validated record. Compare full bindings, grants and artifact identities independently. For indirect authority, retain a shortest path to every reached holder. One shortest witness per capability would hide an additional holder. Enumerating every path through a general graph can require exponential output.

Represent changes as typed variants with deterministic iteration. A direct reduction and an indirect expansion can appear in one comparison. Unsupported adapter semantics stop analysis. An engine-version change remains visible offline because declared graph meaning belongs to the adapter. A diff supplies review evidence and has no power to change a grant, approve a candidate or execute code. [Comparison specification](../security-diffs.md)
