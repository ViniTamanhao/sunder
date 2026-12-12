# Install SUNDER on Linux

The 0.5.0 alpha targets x86-64 GNU/Linux. Start from the public source tree or use a trusted archive built with the release script. You only need Rust to build SUNDER or develop a guest. These instructions do not assume a hosted binary is available.

## Build from source

Install Git, rustup and a native compiler and linker. The first build needs access to the Rust distribution and Cargo registry. From a directory where you can create a new checkout, run the following.

```sh
git clone https://github.com/ViniTamanhao/sunder.git
cd sunder
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2
scripts/build-guests.sh
scripts/native-release.sh
target/release/sunder --version
target/release/sunder run examples/moisture/sunder.toml --locked --sample 2000
```

The CLI reports `sunder 0.5.0`. The preview returns 50 and an empty map. To put the executable on PATH for this shell, run `export PATH="$PWD/target/release:$PATH"`. A source checkout keeps guest files under `target/wasm32-wasip2/release`. Run the guest build before using the source manifests.

To make the portable example directory and standalone starter, install Python 3, GNU coreutils, tar, gzip, diffutils and util-linux. Run `scripts/release.sh` from a clean checkout. It runs the checks and creates the archive and checksum in `target/dist/`. Change to that directory for the next section.

## Use an archive

Start with the archive and its checksum in the same directory. Confirm their origin independently. Matching checksums detect corruption but cannot authenticate the publisher. Extract into a fresh directory.

```sh
sha256sum -c sunder-0.5.0-linux-x86_64.tar.gz.sha256
dest=$(mktemp -d)
tar xzf sunder-0.5.0-linux-x86_64.tar.gz -C "$dest"
cd "$dest/sunder-0.5.0-linux-x86_64"
./sunder --version
./sunder --help
./sunder run moisture/sunder.toml --locked --sample 2000
./sunder diff moisture/sunder.lock moisture/update.lock
```

The preview returns 50. Check the sink replacement, new map grant, indirect path and additional host call. After accepting the recorder for this example, select its contract.

```sh
./sunder run moisture/update.toml --locked --lockfile moisture/update.lock --sample 2000
```

The receipt stays 50. The protected map now holds `{1: 50}`. Keep the `moisture/` directory together. For the component tutorial, open `COMPONENT.md` in the archive and keep `sensor/`, `wit/` and `rust-toolchain.toml` together. The `demo` command expects a source checkout.

## Optional user installation

From the extracted directory, choose an unused destination. The following commands avoid replacing an existing installation.

```sh
mkdir -p "$HOME/.local/bin"
test ! -e "$HOME/.local/bin/sunder" && test ! -L "$HOME/.local/bin/sunder" &&
  install -m755 sunder "$HOME/.local/bin/sunder"
export PATH="$HOME/.local/bin:$PATH"
sunder --version
```

If the trusted binary cannot start, check `ldd ./sunder` for a missing loader, glibc or libgcc. Build from source on your host if those versions differ. A contract mismatch requires investigating the current manifest, profile and artifact bytes. Preserve the approved lock and generate a separate candidate.

Keep `LICENSE`, `THIRD_PARTY.md` and `notices/` with redistributions. The archive records its source commit in `REVISION`.
