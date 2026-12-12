# Review a recorder upgrade

Start in `examples/moisture` after the [source build](../../README.md#quickstart), or `moisture` in the extracted bundle. Put the matching binary on PATH. Use a fresh directory for generated records. This tutorial assumes the supplied examples came from a trusted checkout or bundle.

### Check the preview

```sh
review=$(mktemp -d)
sunder validate sunder.toml
sunder inspect sunder.toml
sunder lock sunder.toml --output "$review/local.lock"
sunder diff sunder.lock "$review/local.lock" --check
sunder verify sunder.toml
sunder run sunder.toml --locked --sample 2000
```

Expect 50 and an empty map. If the check exits 2, stop and examine the differences. Build environment changes can alter the artifact bytes. Check the sources and build provenance before using a separate local lock. Never automatically refresh an approved file.

### Evaluate the update

The [candidate manifest](../../examples/moisture/update.toml) keeps both instance IDs and the binding. It replaces the sink, grants it `protected-kv` and raises the host attempt limit.

```sh
sunder inspect update.toml --component sensor
sunder explain update.toml sensor protected-kv
sunder lock update.toml --output "$review/candidate.lock"
sunder diff sunder.lock "$review/candidate.lock"
sunder inspect-lock "$review/candidate.lock"
```

Review the [recorder source](../../components/recorder/src/lib.rs). It rejects percentages over 100, chooses slot 1 and reports an error if the write is denied. The host grant allows other keys too. Check whether that scope is acceptable, whether the binary matches your build and why an extra operation is needed. A change limited to artifact identity also needs review.

### Confirm rejection

```sh
sunder run update.toml --locked --sample 2000
```

Expect exit 1 and `contract mismatch: resource policy`. The default record is `sunder.lock` beside the manifest. Declaration checks stop at the policy mismatch before loading the new sink. Keep using the original preview if you reject the update.

### Opt in after review

```sh
sunder diff update.lock "$review/candidate.lock" --check
sunder verify update.toml --lockfile "$review/candidate.lock"
sunder run update.toml --locked --lockfile "$review/candidate.lock" --sample 2000
```

The bundled candidate matches the reviewed example. The map now contains `{1: 50}`. Keep the exact selected record in protected version control. Each run starts from a fresh map. Try 900 for 100%, 3100 for 0%, or 4096 for a returned error with no service call. The command accepts the full u16 range, and the sensor checks the application range.
