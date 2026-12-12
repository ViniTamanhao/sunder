# ADR 9 · A calibrated sensor as the alpha integration

At dff0104 the existing script passed all 56 tests including 19 supervised adversarial tests, both lint runs, formatting, guest and release builds and a compatible provider replacement. The old lock rejected the replacement. Selecting a separate contract changed 100042 to 200042. The two prior reviews still leave native compilation, delayed interruption, repeated compilation and a version-sensitive Wasmtime type checker in scope for further review.

A greenhouse controller needs vendor-specific calibration without handing its sensor extension a writable host map. A preview sink validates the converted reading. An updated recorder requests a grant so the embedding can consume the reading from a known slot. Reviewers can check the new indirect route, the new binary and the extra operation against a concrete purpose. The map lasts one invocation. The controller must decide whether to trust the reading.

A document processor or webhook would require allocating variable-length data and defining encodings before testing the review decision. A 12-bit analog reading fits the existing u16 sample. One storage port suffices, so the single-provider topology remains explicit. Additional ports would require changing topology and runtime dispatch together. No new host service or ambient authority is required.

Previous locked profiles always supplied 42. Advance to sunder-scalar-bounded-v3 for a caller-selected u16 with default 42. Preserve format 2, accounting, WIT and initialization order. Keep all previous profiles offline. A contract approves the full input range. Applications own narrower validation, units and result interpretation. The CLI and Rust API can vary the sample without changing composition identity.
