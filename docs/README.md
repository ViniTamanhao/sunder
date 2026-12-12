# SUNDER documentation

## Learn by doing

1. [Try the sensor](../README.md#quickstart) from source or [install the Linux archive](../INSTALL.md).
2. [Build a component](tutorials/component.md) outside this repository and connect it to the sink.
3. [Review a dependency](tutorials/review.md), reject an unapproved update and select a candidate.

For compatibility and migration, see the [0.5.0 release notes](../RELEASE_NOTES.md). [Report security issues privately](../SECURITY.md).

## Operate and integrate

- [Configure grants, check authority and tune limits](guides/policy.md)
- [Migrate and verify contracts](execution-contracts.md) and [interpret comparisons](security-diffs.md)
- [Embed SUNDER in Rust](guides/embedding.md)
- [Contain untrusted input and gate changes in CI](guides/deployment.md)

## Look up a detail

[CLI, JSON reports and exit codes](cli.md) · [Manifest and capability rules](manifest.md) · [WIT interfaces](../wit/demo.wit) · [Resource fields and ceilings](resource-policy.md) · [Contract encoding](execution-contracts.md)

## Understand the model

A **component** implements a typed WebAssembly world. Its **artifact** is the exact binary. An **instance** is a named participant with its own store. A **composition** connects instances through **bindings** from required imports to provided exports.

A **capability** permits a host operation. A **grant holder** has that direct authority. A caller connected to the holder can have **potential indirect authority** even if its own grants are empty.

An **execution contract** identifies bytes and declarations, including a **resource policy** of limits and allocations. The **execution profile** fixes adapter behavior and the engine requirement. **Locked execution** checks the selected record and consumes a **verified composition** containing the same prepared code.

[Vision](vision.md) · [Architecture](architecture.md) · [Authority paths](authority-graph.md) · [Accounting](resource-accounting.md) · [Security boundary](security-model.md)

## Contribute and evaluate

[Contributing](../CONTRIBUTING.md) · [Build and test](development.md) · [Adversarial checks](adversarial-tests.md) · [Benchmarks](benchmarks.md) · [Roadmap](roadmap.md) · [Feasibility](feasibility.md) · [Alternative tools and OCI](evaluation.md)

## Engineering archive

Existing paths remain stable for citations. Earlier version headings describe those revisions. Use the current guides above for commands.

[Decisions](decisions/) · [Independent 0.3 review](reviews/v0.3.0-independent-review.md) · [Independent 0.4 review](reviews/v0.4.0-independent-review.md) · [Earlier comparisons](prior-art.md) · [Experimental transcripts](experiments.md) · [Historical locks and reports](examples/) · [Canonical vectors](../tests/fixtures/)
