# Set a grant and size its budget

Open the [recorder manifest](../../examples/moisture/update.toml). The approved consumer is `sensor`. The sink alone gets `capabilities = ["protected-kv"]`. The grant permits insert or overwrite of any u32 key with any u32 value in this invocation. A one-entry ceiling limits the number of distinct keys, leaving repeated overwrites possible. The first key remains the service’s choice.

From the moisture directory use `sunder explain update.toml sensor protected-kv`. Confirm the direct answer is false and the witness ends at sink. To test denial with these trusted fixtures, copy the file in place, remove the grant and use a separate lock.

```sh
sed '/^capabilities/d' update.toml > denied.toml
sunder lock denied.toml --output denied.lock
sunder diff update.lock denied.lock
sunder run denied.toml --locked --lockfile denied.lock --sample 2000 --format json
```

After reviewing the reduction, expect one denial, zero protected entries and a null receipt. Exit 0 means the call returned normally. A denial can still count against the operation limit. Inspect both result and counters.

The recorder needs one component call and one put. Set `max_component_calls` to 1 and `max_host_calls` to 2. A host ceiling of 1 terminates the put before authorization. Each guest starts with 5000 fuel and 2 MiB of linear capacity. Include initialization in measurements, leave headroom for different builds and test worst inputs. Review [all ceilings](../resource-policy.md) and [accounting details](../resource-accounting.md) before changing limits. Use a separate candidate for every policy edit.
