# Working on SUNDER

SUNDER v0.4.1 investigates contract-bound resource enforcement. Keep the Linux host in src/,
independent guests in components/, WIT in wit/, examples in examples/, real
execution tests in tests/ and design evidence in docs/. Verify embedding APIs
against official documentation and the selected crate source. Review features
and dependencies for added authority.

The validated composition is the single source of truth for analysis, linking and authorization.
Locked execution must consume the exact prepared composition that passed contract verification.
Graph reachability is an analytical result, never an authorization grant.
A contract digest establishes content identity, not authenticity or safety.

Hash the exact binary buffer compiled by Wasmtime. Keep instance IDs independent
of digests. Pin the canonical payload with golden bytes. Version incompatible
format or adapter changes. Verify the entire composition against a trusted lock
before instantiation. Derive offline authority changes from validated lock
declarations. Compare binding edges and reachable grant holders independently.
Derive caller identity from its store and check explicit grants before mutation.

Use the pinned toolchain and commit Cargo.lock. Run scripts/check.sh for guest
compilation, workspace formatting, native and guest Clippy, tests and native
release build. Reproduce security regressions with real guests. Synchronize
examples, specifications and measured results. Keep future hardening separate.

Use descriptive conventional commits directly on main for v0.4.1. Decide the
branch and review policy separately for v0.5. Do not push without authorization.

Resource budgets are cumulative across the invocation and must not be replenished by delegation.
Unauthorized and failed operations may consume host resources and must be accounted for.
Guest resource limits do not establish a whole-process resource containment guarantee.

Install fuel, allocation limits and the shared deadline before instantiation.
Use bounded reads for every candidate. Supervise adversarial guests with timeouts.
Keep previous profiles offline and verify every generation of canonical bytes.
Disable component handles before instantiation. Keep guard protections enabled.
Count mediated attempts before rejecting exhausted fuel or expired deadlines.
