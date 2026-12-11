# Working on SUNDER

SUNDER v0.2.0 investigates declarative composition and potential authority.
Keep the Linux host in src/, independent guests in components/, WIT contracts
in wit/, manifest examples in examples/, execution tests in tests/ and design
evidence in docs/. Verify embedding APIs against official documentation and
the selected crate source. Review dependencies and features for added authority.

The validated composition is the single source of truth for analysis, linking
and authorization. Derive identity from the store and check explicit grants
before mutation. Graph reachability must never create runtime capability grants.
Validate actual artifacts without instantiation. Exercise real guests across
security boundaries. Keep contracts and general-purpose linking outside v0.2.

Use the pinned toolchain, commit Cargo.lock and run scripts/build-guests.sh,
cargo fmt --all -- --check, cargo clippy --all-targets --locked -- -D warnings,
cargo test --locked and cargo build --release --locked. Lint all guest crates
on wasm32-wasip2 as described in docs/development.md. Keep examples and docs
synchronized and distinguish measured results from intentions.

Use descriptive conventional commits for coherent checked milestones. Direct
commits to main are authorized for v0.2. Decide branch and review policy
explicitly for v0.3 and subsequent releases.
