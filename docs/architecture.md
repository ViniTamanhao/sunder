# Architecture

```text
TOML -> strict declarations -> structural checks -> compiled artifacts + interface checks
                                                          |
                                                validated Composition
                                                 /                 \
                                     labelled authority graph     prepared linkers
                                               |                   + direct grants
                                         inspect / explain               |
                                                               stores -> broker -> map
```

The manifest module rejects invalid policy before compilation. Composition::load obtains provider-first order, reads local artifacts and calls the bounded adapter validator. Each prepared instance retains Wasmtime's InstancePre and the checked indices of callable exports. The graph borrows the declarations of this validated object. Both execution modes ultimately consume this object. No execution path reopens a guest file.

The host builds an empty linker per declaration. It uses generated WIT host implementations for the exact mediated imports. The storage adapter requires a single synchronous record-sample function. The validator checks the imported and exported shape, named parameter and Wasmtime tuple types before instantiation. instantiate_pre checks required imports against the typed host definitions. Extra standalone guest exports do not acquire any host binding.

Execution initializes every declared instance in provider-first order, including disconnected instances. Each store owns its caller identity, a shared reference to the immutable composition and access to the per-run observations/map. A consumer holds the selected provider's live store and typed function through a shared handle. The host acquires that store for the synchronous call. A relay can then enter the next store. The observations lock is released before entering a guest. Only scalar samples and lifted results cross the bridge. Entry and service calls use Wasmtime's typed call API with its canonical ABI cleanup. Nested errors retain the calling identities.

The broker checks the actual calling store's explicit grant before any map insertion. The CLI reports observed guest-to-guest calls and broker decisions grouped by category. The example plugin probes a direct write within run before invoking storage. The storage guest chooses key 7 and computes the receipt. The relay forwards the sample in guest code.

[Interface and lifecycle decision](decisions/0002-declarative-composition.md) · [Graph semantics](authority-graph.md) · [Security boundary](security-model.md)

## Contract boundary

```text
TOML + local bytes → shared declaration checks → hash → compile and prelink
                                                  ↑             ↓
trusted JSON → strict parse → pin and profile → expected digests  Composition
                                                               /    |    \
                                                       inspect    record   payload equality
                                                                              ↓
                                                                          Verified
                                                                              ↓ consume
                                                                    stores and exact prelinks
```

The artifact module gives the prepared binary its SHA-256 identity. The contract module projects an immutable payload from the composition, normalizes offline records, verifies a trusted selection and publishes complete lockfiles. No pathname survives in the authoritative payload. The lock never becomes a runtime grant table. The verified wrapper owns the very composition that passed equality and calls the existing executor with the invocation sample. The unlocked development path also consumes a validated composition.

Offline inspection and comparison reconstruct graph inputs from the validated JSON declarations. The diff module compares those graphs and the underlying records, including changes independent of reachability. [Contract specification](execution-contracts.md) · [Comparison](security-diffs.md)

## Resource accounting during execution

```text
bounded TOML → validated limits + per-ID shares + topology
                         ↓ compare declarations ← trusted format 2
bounded binaries → hash/check → compile/prelink → Composition
                                                   ↓ full contract equality
                                                Verified
                                                   ↓ consume once
             private engine ← joined timer    execution worker
                                                   ↓
                              prelimited stores ↔ invocation ledger
                                                   ↓
                                       result and bounded report
```

Preparation creates a fresh engine even when multiple IDs share a digest. All prelinks within that composition share this engine. The manifest owns the limits and Composition retains the resolved shares. The contract projects those values. A locked run consumes Verified without rereading inputs. Each store gets its quota and caller identity before initialization. The broker ledger counts attempts and retains capped events and protected state. Every exit joins the invocation worker. The timer is scoped inside that worker. [Accounting details](resource-accounting.md)
