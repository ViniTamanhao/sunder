# ADR 8 · Retain format 2 and advance the scalar profile

The same numeric declarations can now reject a previously successful handle allocation, change growth behavior or prevent a previously observable write. Those differences affect approval. Record sunder-scalar-bounded-v2 in the existing adapter field. Keep the format 2 domain, field order and resource schema unchanged. Only this profile executes. The two previous profiles are readable and comparable offline. Require a separately selected candidate.

Every store starts with zero component handle slots. The supported ABI has only scalars and scalar results. A 2 MiB initial reservation accommodates the observed 1114112-byte Rust memories. Another 2 MiB of growth slack limits repeated movement without reserving gigabytes per small memory. Keep Wasmtime guards, signal traps and compiler bounds protections. Relocation is allowed and may copy data.

The generated store-aware import option requires Wasmtime's async feature in 51.0.1. Instead use synchronous typed LinkerInstance::func_wrap with StoreContextMut and retain generated WIT Host methods and checked prelinks. Count attempts before checking the original caller's remaining fuel and the shared monotonic deadline. Both guest returns and entry into native adapters require a positive observed balance. There is no refund or rollback.
