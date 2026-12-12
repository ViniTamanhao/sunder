# Contributing to SUNDER

Use [GitHub issues](https://github.com/ViniTamanhao/sunder/issues) for non-sensitive defects and design proposals. Include the revision, platform, reproduction steps and expected result. Follow [SECURITY.md](SECURITY.md) for potential vulnerabilities.

## Verify a change

Start with the [Linux build prerequisites](INSTALL.md). Install Python 3, GNU coreutils, util-linux, tar, gzip and diffutils for testing and packaging. From the checkout root run `scripts/check.sh`. The script builds the guests, checks formatting, runs native and Wasm Clippy, executes the test suite and verifies the release binary against both example workflows. See [development](docs/development.md) for focused commands.

Discuss authority changes, new dependencies or incompatible formats before implementation. Keep the host in `src/`, independent guests in `components/`, interfaces in `wit/` and execution regressions in `tests/`. Show the failing and corrected behavior with real guests under supervision.

Preserve these invariants when proposing a change.

- Derive linking, inspection, grants and budgets from one validated composition. Reachability never grants authority.
- Hash the bytes compiled by Wasmtime. Verify the entire composition before instantiation and consume the same preparation.
- Charge initialization, delegation and denied operations to the applicable budgets.
- Keep historical canonical vectors. Version incompatible semantics and review new lockfiles separately.

## Submit a patch

Work on a branch in your fork and open a pull request against `main`. Keep commits focused and buildable. Describe the behavior, affected contracts, authority and resource implications, tests run and documentation changes. Include relevant CLI output. Contributions to SUNDER use the [MIT License](LICENSE).

## Maintainer release checks

At a clean reviewed commit, run `scripts/release.sh` and confirm the [Linux workflow](https://github.com/ViniTamanhao/sunder/actions) passed on that exact revision. The workflow builds and tests the bundle without uploading it. Verify the checksum, `REVISION`, [third-party notices](THIRD_PARTY.md), [release notes](RELEASE_NOTES.md) and [security reporting route](SECURITY.md). Test installation and the standalone tutorial in a fresh directory. Compare the archive with an independent build. Record which platforms actually passed.

Tagging, pushing and publishing require separate maintainer approval. The checksum and archive should be distributed together through an authenticated release channel.
