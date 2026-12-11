# Authority graph

The question for a reviewer is whether a component could influence a host capability through the bindings the operator approved. The graph borrows identities, bindings and grants from the validated composition. Its two node domains distinguish component instances from host capabilities even if their names coincide.

A binding edge points from the consumer to the provider and carries both interface identities. A grant edge points from the grantee to the named capability. The terminal capability has no outgoing edges. The only host capability today authorizes writes to the shared numeric map. Instance identity belongs to the manifest declaration. Artifact reuse introduces no edges.

For each origin the inspector lists its configured direct grants. Separately, it follows one or more binding edges to find components holding grants. It seeds a breadth-first queue with the origin's outgoing edges. Each discovered provider gets one predecessor edge. Processing in queue order finds the shortest number of binding hops to a grant holder. The first holder for each capability supplies its indirect witness. Reconstruction walks predecessors back to the origin and appends the terminal direct grant. Seeding with a binding allows even a cycle back to a directly granted origin to count as indirect. The executable validator rejects cycles.

Ordered maps and sorted binding metadata resolve ties by consumer, import, provider and export. Component and capability output is lexically ordered. Each reached component is expanded at most once after discovery, with an initial expansion at the origin. Work scales with the visited nodes and bindings plus ordered-map lookups and the reported path lengths. The algorithm avoids enumerating all paths through shared dependencies. Full inspection repeats the query per origin.

For a fixed graph, adding edges preserves previously reachable capabilities and removing edges can only shrink the set. The selected shortest witness can change in either case. Every binding in a witness belongs to the graph and its final component explicitly holds the grant. A direct grant and an indirect witness can coexist. The graph tests exercise a diamond, a cycle, a self-loop, an isolated node and two symbolic capabilities independently of guest execution.

## Reading a witness

In the multi-hop example, plugin reaches protected-kv through relay and storage. The operator granted only storage the write. The host checks the store identity for every actual write. The plugin's direct call is denied. Storage's successful write is an observation about this guest and input.

A different provider could ignore the sample, return an error or write another key. A narrow interface can expose only part of a grant. Component-level traversal conservatively includes downstream grants regardless of feasible call paths, dataflow or guest instructions. It establishes neither actual information flow nor the ability to exercise every operation. Contract work must preserve the distinction between reviewed graph inputs, potential paths and runtime effects.

## Comparing recorded grants

A validated contract provides the same directed bindings and direct-grant inputs to Graph as a prepared composition. For an offline diff, BFS retains one witness per reachable grant holder and capability. Live inspection continues to report the first shortest witness per capability. Recording every reached holder makes a second provider visible even when capability sets and the first witness are unchanged. Comparing binding objects separately also catches a relationship change that selected paths cannot explain. Runtime authorization always consults the calling instance's own grants. [Diff semantics](security-diffs.md)
