# ADR 5 · Reserve before execution

A suspended caller retains its store. Transferring a common balance on every nested call would require correctly reconciling traps and suspended ancestors. Instead divide invocation fuel, linear bytes and table elements equally among all declared stores, including disconnected ones. Component caps can discard more of a share. The sum cannot exceed the original limit. Underutilization is intentional.

Install one allowance before each instance starts. Count positive allocation deltas across resources in that store with no refunds. Wasmtime StoreLimits alone applies size caps individually. Use ResourceLimiter for cumulative deltas and core object counts. Keep one engine per composition and consume the composition once. A single cancellable watchdog advances its epoch. Relative deadlines require a separate expiry check when adding stores after the timer starts.

Use a fixed native execution stack, a Wasm stack limit, a structural depth ceiling and a runtime depth check. Bound all mediated attempts, including denials. Retain only a prefix of details so a diagnostic preference cannot silently remove enforcement. Counters and termination reasons survive truncation.
