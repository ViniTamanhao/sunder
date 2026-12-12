# Resource policy · bounded scalar profile 1

Manifest schema 1 accepts two optional tables. They apply in both modes.

```toml
[resources]
fuel = 1500000
memory_bytes = 67108864
max_component_calls = 100
deadline_ms = 1000

[components.plugin.resources]
fuel = 250000
memory_bytes = 16777216
```

All fields are positive integers. Unknown names, signs below zero, floats, unit strings, overflows, zero, shares below one and requests over ceilings fail before compilation. Declaring resources for an unknown component creates an incomplete declaration and fails without its artifact. Components can specify only fuel and memory_bytes. Each can only lower or equal its share.

| Invocation field in wire order | Default | Host ceiling | Unit and scope |
|---|---:|---:|---|
| fuel | 1000000 | 1000000000 | Wasmtime units divided across stores |
| memory_bytes | 67108864 | 268435456 | Linear bytes divided across stores |
| table_elements | 4096 | 65536 | Slots divided across stores |
| memories_per_store | 4 | 8 | Defined core memories per store |
| tables_per_store | 4 | 8 | Defined core tables per store |
| instances_per_store | 16 | 32 | Core instances per store |
| max_host_calls | 1000 | 100000 | All mediated operations |
| max_component_calls | 1000 | 100000 | Subset crossing stores |
| max_call_depth | 6 | 6 | Simultaneously active service edges |
| max_observations | 128 | 4096 | Combined detailed event prefix |
| max_protected_entries | 128 | 4096 | Distinct u32 keys with u32 values |
| deadline_ms | 2000 | 30000 | Best-effort elapsed milliseconds from before initialization |

For each divided field every store gets floor(total / declared component count) before optional caps. Unused shares and remainders remain unavailable. Linear allocations normally use 65536-byte pages. Smaller shares are legal and can cause initialization failure. Object count limits multiply by the number of stores, at most 32. The independent topology ceiling is six edges. A lower selected depth fences actual calls, so a composition may validate yet fail to run. Independent attempt caps may overlap. The first violation terminates execution, except that observation overflow drops details and a missing capability returns a normal denial.

The small multi-hop workload used 255 reported fuel units, four operations, depth two and one key on the measured build. It reserved 1114112 bytes per store and ten table slots in total. These defaults leave room for loops, initialization, Rust linear stacks and disconnected guests while keeping event and object counts small. They are experimental headroom choices. No allocation or timing success is promised. Effective fields and shares enter contract identity even when omitted. See [accounting](resource-accounting.md).
