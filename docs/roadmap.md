# Roadmap

| Version | Status | Deliverable |
| --- | --- | --- |
| 0.1 · Feasibility | Completed | Two isolated Wasm guests, one typed binding, explicit host-write authorization, observed denial and inspection of one indirect path. |
| 0.2 · Authority graph | Completed | Declarative TOML manifests, explicit bindings and grants, conservative direct and transitive reachability, inspection commands. |
| 0.3 · Execution contracts | Completed | SHA-256 artifact identities, JSON composition lockfiles, verification and security-aware dependency diffs. |
| 0.3.1 · Corrective hardening | Completed | Independent review remediation: canonical grant normalization, `(consumer, import)` diff keying, umask-aware lockfile permissions, unified CLI option parsing, and initialization/offline-contract/diff regression coverage. |
| 0.4 · Runtime enforcement and security | Completed | Contract-bound guest and host budgets, bounded inputs, supervised adversarial tests, structured reports and release measurements. |
| 0.4.1 · Corrective security review | Completed | Zero component handles, smaller movable memory reservations, exclusive fuel checks at mediation, consistent diagnostics and explicit profile migration. |
| 0.5 · Public alpha | Release candidate | Public source, verified Linux packaging, standalone guest starter and moisture sensor dependency review. [Release notes](../RELEASE_NOTES.md). |

Cargo.lock pins Rust build dependencies. The separate sunder.lock records local guest artifacts, bindings, grants and execution semantics. The alpha retains the bounded registry and synchronous stores. Signing, remote resolution, a global artifact store, arbitrary linking, provenance, production availability guarantees and complete information-flow analysis are outside its scope. [Measured feasibility assessments](feasibility.md)
