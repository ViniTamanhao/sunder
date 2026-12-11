# v0.1 architecture

The native host creates one Wasmtime engine and two synchronous stores per execution. Each guest is an independent Rust cdylib compiled for wasm32-wasip2. The linker for each store is constructed from an empty linker. There is no WASI context, OS resource table or inherited environment.

| WIT boundary | Caller | Callee | Data |
| --- | --- | --- | --- |
| probe-direct | host | plugin | unit result |
| run | host | plugin | u16 sample to fallible u32 receipt |
| storage.record-sample | plugin via host | storage | same typed sample and receipt |
| protected-kv.put | either guest | broker | u32 key and value to success or permission-denied |

Both binding generators read the two worlds in [demo.wit](../wit/demo.wit). The host uses Wasmtime bindgen and the guests use wit-bindgen. Shared host bindings for protected-kv give the two linkers the same broker implementation.

## Execution

1. Read the two paths in Composition. Compile and validate each byte stream with Component::from_binary. Instantiate the storage world and retain its typed export handle together with its store.
2. Install the broker import in the plugin linker. Install the storage bridge when the binding is approved. The bridge calls the generated storage export against its owning store. Only typed values and results cross the bridge. The plugin has its own instance and linear memory.
3. The host fixes each Caller identity at store construction. Both contexts refer to one immutable composition and one mutable host resource. A broker call records the attempt, checks the caller's grant and modifies the map only on success. No lock is held across guest execution.
4. Invoke the direct probe. The host checks the actual broker attempt and empty map. Invoke run with a sample. Storage selects key 7, computes a receipt in guest code and requests the write. The host checks the caller, returned receipt and entire map. A trap propagates as an execution error.
5. With the binding removed, Wasmtime pre-instantiation must fail. A second, type-only preflight with the binding supplied verifies that restoring that one definition fixes import and world matching. This diagnostic linker is never instantiated. Unexpected failures remain errors.

## Inspection

Composition names the two artifacts by role. Two booleans encode the only possible service edge and storage grant. The same predicates select linker definitions, authorize writes and derive the displayed two-hop route. Inspection describes trusted configuration without opening an artifact. Link-time type compatibility and observed guest behavior are verified by execution.

The bridge assumes an acyclic synchronous call to one dependency. No resource handles cross stores. General binding resolution, cyclic calls, artifact pinning and richer capability types remain design questions. [Isolation decision](decisions/0001-store-boundaries.md)
