# Roadmap

| Version | Status | Deliverable |
| --- | --- | --- |
| 0.1 · Feasibility | Implemented | Two isolated Wasm guests, one typed binding, explicit host-write authorization, observed denial and inspection of one indirect path. |
| 0.2 · Authority graph | Completed | Declarative TOML manifests, explicit bindings and grants, conservative direct and transitive reachability, inspection commands. |
| 0.3 · Execution contracts | Planned | SHA-256 artifact identities, JSON composition lockfiles, verification and security-aware dependency diffs. |
| 0.4 · Runtime enforcement and security | Planned | Hardened mediation, resource budgets, adversarial testing, benchmarks and an expanded threat model. |
| 0.5 · Public alpha | Planned | Distribution, developer workflow, CI integration and real-world extension examples. |

The Cargo workspace lockfile records Rust build dependencies. The v0.2 schema selects mutable local artifacts. Immutable execution contracts, artifact identity, signatures and security-aware dependency diffs remain deferred. The bounded host registry and graph do not provide resource budgets or information-flow analysis. Each milestone depends on evidence that the preceding experiment warrants further work.
