# CLI

Run these examples from the checkout root after building the guests and native host. Substitute the path to the binary when invoking it elsewhere. An explicit manifest can live in any directory.

```sh
target/release/sunder --help
target/release/sunder --version
target/release/sunder validate examples/storage-demo/sunder.toml
target/release/sunder inspect examples/multi-hop/sunder.toml --component relay
target/release/sunder inspect examples/storage-demo/sunder.toml --format json
target/release/sunder explain examples/multi-hop/sunder.toml plugin protected-kv
target/release/sunder run examples/revoked-grant/sunder.toml
```

| Command | Behavior |
| --- | --- |
| `validate MANIFEST` | Parse declarations, check topology and prepare all actual artifacts. Print the validated composition name |
| `inspect [MANIFEST] [--component ID] [--format text\|json]` | Validate first. List bindings, direct grants and shortest indirect witnesses. A component filter includes incident bindings and its full downstream witness |
| `explain MANIFEST ID CAPABILITY` | Report direct and indirect status separately and print each available witness. A known unreachable capability prints Unreachable |
| `run MANIFEST` | Validate and instantiate, then call the selected run export with sample 42. Print observed guest calls, broker decisions, guest result and final protected map |
| `demo [--revoke-grant\|--remove-binding]` | Run the storage-demo, revoked-grant or missing-binding example relative to the working directory |
| `--help`, `-h`, `--version`, `-V` | Print usage or software version |

A bare inspect selects storage-demo. The legacy inspect scenario flags (`--revoke-grant`, `--remove-binding`) select the same manifests as demo and can be combined with `--component` and `--format`, but cannot be combined with each other or with an explicit manifest path. `inspect --help` prints usage. Format flags (`inspect --format`, `diff --format`) and `explain` capability names are validated before reading files. Unlike v0.1, inspection requires built artifacts. Removing a required binding fails during validation for every command, including demo. No guest begins initialization. The plugin performs its own direct probe as part of run. Per-scenario expected receipts and maps are asserted by the regression suite.

Exit 0 means a command completed, including an unreachable query or a normal WIT error result. Revocation completes with two denied writes and an empty map. The host reports authorization from observed broker decisions separately from the guest result. Exit 1 covers argument errors, unknown query targets, invalid manifests/artifacts, missing entrypoints, initialization failures and traps. Diagnostics go to stderr.

Schema 1 inspection JSON includes composition, components, bindings and schema_version. Each component has direct_grants and potential_indirect. Each indirect witness has capability, holder and an ordered list of binding objects. A direct grant's holder is the listed component. Output is deterministic, including ties, and contains no execution effects. This experimental format carries no cross-version compatibility or integrity guarantee.

## Contract workflow

| Command | Behavior |
| --- | --- |
| `lock MANIFEST [--output FILE] [--force]` | Validate all artifacts and safely publish the candidate. Default destination is sunder.lock beside the manifest. An existing destination requires --force. |
| `verify MANIFEST [--lockfile FILE] [--expect-contract DIGEST]` | Check the record, optional independent digest, profile and actual composition. Print the verified ID. |
| `run MANIFEST --locked [--lockfile FILE] [--expect-contract DIGEST]` | Complete verification, consume the retained preparations, initialize the guests and call run. Lockfile-specific run options require --locked. |
| `inspect-lock FILE` | Offline inspection of recorded digests, entrypoint, grants, bindings and potential indirect witnesses. |
| `diff PREVIOUS CANDIDATE [--format text\|json] [--check]` | Compare two internally consistent contracts without artifacts. Check mode exits 2 when they differ. |

Explicit paths resolve relative to the current directory. Missing or invalid inputs, profile incompatibility, verification errors, traps and failed writes exit 1. Commands otherwise exit 0, including an ordinary diff containing differences. Diffs provide a JSON document on stdout when requested. Errors go to stderr. Locked run emits a verified ID before initialization, so a later runtime failure can have a verification line on stdout. A verification failure emits no execution output. No command silently refreshes the expected record.

See the [complete command sequence](../README.md), [measured CLI output](experiments.md) and [exit status tests](../tests/contracts.rs).
