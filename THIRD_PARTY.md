# Third-party notices for the Linux archive

SUNDER’s MIT license covers project code and documentation. Keep the project license, this file and the entire `notices/` directory with redistributed bundles. Each dependency retains its own terms.

## What is included

The archive’s `notices/INDEX.txt` lists the locked normal and build dependencies of the Linux x86-64 executable and the three shipped wasm32-wasip2 guests. The 0.5.0 review found 105 host and 36 guest packages, with 118 distinct name/version pairs across both graphs. The inventory includes build tools conservatively. It does not imply that every listed package is linked into the binaries. Test-only packages, unrelated platforms and the four additional demonstration guests are outside this archive.

Each package directory contains upstream license, copyright and notice files. The release script also copies the pinned Rust distribution’s `COPYRIGHT-library.html` and license texts. The Linux dynamic loader, glibc and libgcc are supplied by the system. The archive contains no Rust compiler or native system libraries.

## Review notes

- Preserve MIT copyright and permission notices. For crates offering alternative licenses, retain the supplied texts and follow the selected terms. An AND expression requires satisfying both parts.
- Wasmtime and Cranelift use Apache-2.0 with the LLVM exception. Several crates in that workspace declare the same license but omit the text. Their directories contain the license from the locked Wasmtime package. Retain applicable attribution notices and identify changes to upstream files if modified. No separate root NOTICE file was present in these locked crate sources.
- `encoding_rs` includes WHATWG data under BSD-3-Clause. Keep its COPYRIGHT and LICENSE-WHATWG, including the disclaimer and non-endorsement clause. `unicode-ident` also requires the Unicode notice. Preserve `foldhash`’s Zlib notice and identify altered sources.
- The guest toolchain supplies reactor startup code. The [wasi-libc licensing record](https://github.com/WebAssembly/wasi-libc/blob/main/LICENSE) describes its alternatives and separately licensed portions. For the [reactor startup](https://github.com/WebAssembly/wasi-libc/blob/main/libc-bottom-half/crt/crt1-reactor.c), the Apache-2.0 text and LLVM exception are in `notices/rust-licenses/`. Recheck imported C code and toolchain notices if the guest link changes.

## Repeating the review

Run `scripts/release.sh` in a clean checkout. Inspect the extracted index and notice files against Cargo.lock and the two target graphs. The collector uses Cargo’s locked, offline metadata and tree, and copies package-level files from the registry. Review new dependencies, embedded data, file-specific notices, generated code and toolchain changes manually. The inventory alone cannot certify legal compliance.
