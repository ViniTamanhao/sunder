# Working on SUNDER

SUNDER 0.1.0 investigates how component composition changes reachable authority.
Keep the Linux Rust host in src/, independent guest crates in components/, shared
contracts in wit/, execution tests in tests/ and design evidence in docs/.
Use the pinned stable toolchain and commit Cargo.lock. Verify external APIs
against official documentation and the selected crate source before changing
the embedding. Review dependency and feature changes for added authority.

Use cargo fmt --all -- --check. Build both guests with scripts/build-guests.sh,
then run cargo clippy --all-targets --locked -- -D warnings, cargo test --locked
and cargo build --release --locked. Lint guest crates on their Wasm target as
described in docs/development.md.

Derive caller identity from its store. Check grants before mutating host state.
Resolve only approved interfaces and keep all host OS authority explicit.
Exercise real guests when testing security boundaries. Keep execution and
inspection tied to the same composition. Prefer the smallest design that
demonstrates a requirement. Keep future graph analysis and contracts on the
roadmap. Update documentation and executable examples when behavior changes,
distinguishing measured results from intentions.

Use descriptive conventional commits for coherent, checked milestones. Direct
commits to main are authorized specifically for v0.1. Decide branch and pull
request policy explicitly for subsequent versions.
