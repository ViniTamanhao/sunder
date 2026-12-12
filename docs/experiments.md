> Historical transcripts for 0.3 through 0.4.1. For the current profile use the [review tutorial](tutorials/review.md).

# v0.3 execution evidence

The release smoke test copies the multi-hop guests into a temporary project, records their contract, swaps in storage-alt at the original storage path and selects a separately generated candidate. These values came from the local pinned build. Run scripts/review-example.sh after building the host and all guests.

```text
Generated sha256:a3496df1f49b7f4763f35d3d46b36c92d6f86061047f8c93c18e617b8c9be309 in sunder.lock
Verified sha256:a3496df1f49b7f4763f35d3d46b36c92d6f86061047f8c93c18e617b8c9be309
Verified sha256:a3496df1f49b7f4763f35d3d46b36c92d6f86061047f8c93c18e617b8c9be309
Call: plugin -> relay.record-sample
Call: relay -> storage.record-sample
Protected write by plugin: denied
Protected write by storage: authorized
Guest result: 100042
Protected map: {7: 100042}
Validated multi-hop
sunder: component storage artifact sunder_storage.wasm: artifact mismatch for storage: expected sha256:da4f74570e3d0bcf83f64fa6af536ddf3c67825e2f3cda784855d92e44bf6536, actual sha256:cc5d86b25e5a4e167bdf2eb9ed39b434f1d67796efa2c2a4f642d874682c9433
Generated sha256:84845873974bb3b850bdf540293a8365373b6c6a70274a7461a8f45f09b595bc in candidate.lock
Previous: sha256:a3496df1f49b7f4763f35d3d46b36c92d6f86061047f8c93c18e617b8c9be309
Candidate: sha256:84845873974bb3b850bdf540293a8365373b6c6a70274a7461a8f45f09b595bc
Artifact storage: sha256:da4f74570e3d0bcf83f64fa6af536ddf3c67825e2f3cda784855d92e44bf6536 => sha256:cc5d86b25e5a4e167bdf2eb9ed39b434f1d67796efa2c2a4f642d874682c9433
Verified sha256:84845873974bb3b850bdf540293a8365373b6c6a70274a7461a8f45f09b595bc
Call: plugin -> relay.record-sample
Call: relay -> storage.record-sample
Protected write by plugin: denied
Protected write by storage: authorized
Guest result: 200042
Protected map: {8: 200042}
```

| Experiment | Reproduction and observations |
| --- | --- |
| A · Stable contract | The lifecycle CLI test generates the same lock bytes after relocating the artifacts, reversing bindings and adding a TOML comment. Locked execution records the two typed calls and one authorized write. |
| B · Compatible substitution | Transcript above. A real second storage component implements the same WIT world. The offline diff contains exactly one artifact change. |
| C · Direct expansion | compare_enforced_authority_and_rebinding grants plugin and relay. The former's actual direct write is authorized. Plugin also acquires a witness to relay's grant. |
| D · Indirect expansion | Two storage instances share identical bytes. Rebinding relay from the ungranted instance to storage changes plugin's witness from unreachable to plugin → relay → storage → protected-kv. The reverse comparison shows the loss. |
| E · Changed relationships | Rebinding between two granted instances changes the holder while retaining capability reachability. an_additional_holder_survives_an_unchanged_shortest_witness retains the original witness and checks the additional holder explicitly. |
| F · Reduction | Removing storage's grant fails old-contract verification. The separate candidate removes both upstream witnesses, denies the write and leaves the map empty. |
| G · Tampering | Editing the composition name without recalculating the digest fails internal consistency. The separately generated valid replacement lock fails the independently supplied original pin. |
| H · Time of check | verified_execution_retains_exact_compatible_provider replaces the original path after successful verification. The retained execution writes key 7. A subsequent verification rejects the bytes. Selecting the new contract writes key 8. |

complete_verification_precedes_first_initializer adds an alphabetically first disconnected component with a trapping core start. Its matching contract verifies and its execution traps during initialization. Substitution in a later component produces the digest diagnostic before that initializer can trap. [Contract CLI regressions](../tests/contracts.rs) · [Execution regressions](../tests/execution.rs)

Adding the relay grant alone produced this diff excerpt. The relay guest forwards its input, so this particular run still observed only storage's authorized write.

```text
Potential indirect plugin / protected-kv: plugin -> relay -> storage -> protected-kv => plugin -> relay -> protected-kv, plugin -> relay -> storage -> protected-kv
Direct grant added relay -> protected-kv (candidate indirect holders: storage)
```

## v0.4 resource experiment

With the same pinned guests, the [format 2 record](examples/multi-hop-v2.lock) produced the [successful execution report](examples/locked-report.json). Repeating with the README resource change produced the [failure report](examples/call-limit-report.json). Both outputs were pretty-printed without changing values. The latter terminates with status 1. Service attempts include the rejected edge. Only the first call and plugin denial produce detail records. Budget termination remains visible in the failure field.

The following commands now produce the [0.4.1 success](examples/locked-report-041.json) and [0.4.1 failure](examples/call-limit-report-041.json) from the [new profile](examples/multi-hop-041.lock). The previous outputs above are historical.

```sh
demo=$(mktemp -d)
sed "s|../../target|$PWD/target|" examples/multi-hop/sunder.toml > "$demo/sunder.toml"
host=$PWD/target/release/sunder
(
  cd "$demo" || exit 1
  "$host" lock sunder.toml
  "$host" run sunder.toml --locked --format json
  printf '\n[resources]\nfuel=2000000\nmax_component_calls=1\n' >> sunder.toml
  "$host" lock sunder.toml --output candidate.lock
  "$host" diff sunder.lock candidate.lock
  "$host" run sunder.toml --locked --lockfile candidate.lock --format json
)
```

[Resource-only diff](security-diffs.md) · [Additional failure cases](adversarial-tests.md) · [Measurements](benchmarks.md)
