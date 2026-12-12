# Installing the Linux evaluation build

This local x86-64 GNU/Linux bundle includes a dynamically linked executable, two example compositions, their recorded contracts, three guests and a standalone Rust starter. It has no public download yet. Until a license is chosen, keep it private. Check the origin of both files independently. Matching checksums detect corruption and cannot authenticate the publisher.

From the directory containing the archive and checksum, use a new empty extraction directory on a compatible system with glibc and libgcc.

```sh
sha256sum -c sunder-0.5.0-linux-x86_64.tar.gz.sha256
tar xzf sunder-0.5.0-linux-x86_64.tar.gz
cd sunder-0.5.0-linux-x86_64
./sunder --version
./sunder --help
./sunder run moisture/sunder.toml --locked --sample 2000
./sunder diff moisture/sunder.lock moisture/update.lock
./sunder run moisture/update.toml --locked --lockfile moisture/update.lock --sample 2000
```

Both return 50. Only the second writes slot 1. To install for one account, choose an unused destination on PATH and run `install -Dm755 sunder "$HOME/.local/bin/sunder"`. Keep the moisture directory together. The demo command expects the source tree. If the loader cannot start the trusted binary, check `ldd ./sunder` and build from source on your host if needed. Keep the included Rust toolchain file and wit directory beside sensor for independent guest builds.

To build your own guest, open COMPONENT.md inside the archive. A fresh build can change artifact identity. Create and review a separate contract before executing it. The release script exercises that workflow with the bundled starter in a temporary directory.
