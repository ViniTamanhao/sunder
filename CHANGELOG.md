# Changes

## 0.5.0 · Alpha candidate

[Release notes and migration](RELEASE_NOTES.md)

- Supply a u16 invocation sample through the CLI or verified Rust API. The default remains 42. Bounded profile v3 requires separate review even for unchanged manifests. Previous profiles remain available offline.
- Review how a recorder update gives the moisture sensor indirect access to a protected map.
- Use command-specific help, a standalone Rust starter and a contained CI review example.
- Build a Linux archive with a checksum, source revision, MIT license and dependency notices.

## Earlier development milestones

### 0.4.1

Bounded profile v2 disabled component handles, reduced memory reservations and checked caller budgets before native effects. Earlier records became offline only.

### 0.4.0

Format 2 introduced enforced invocation and store limits, bounded reads and structured usage reports.

### 0.3.1 and 0.3.0

Introduced exact artifact contracts and offline authority diffs. Follow-up fixes covered normalization, binding comparison, lock permissions and CLI errors.

### 0.2 and 0.1

Typed calls between independent stores and mediated writes became declarative compositions with explainable direct and indirect authority.
