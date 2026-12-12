# Contributing

Start on x86-64 Linux with rustup, a C linker, Python 3, GNU coreutils, Git, tar, gzip and util-linux. Install Rust with `rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-wasip2`. Run `scripts/check.sh` from a clean checkout. Cargo needs initial registry access or a populated cache. Build host and guest targets separately. See [development](docs/development.md).

Discuss changes to authority, dependencies or wire formats before implementation. Keep the host in src, guest crates in components, interfaces in wit and execution regressions in tests. Show the failing and corrected behavior with real guests under timeout and external limits. Keep all historical canonical vectors and add new ones for new profiles. Never refresh a reviewed lock to hide a test failure. Document compatibility, resource costs and the effect on grants and reachability.

Keep patches small, buildable and conventionally named. Include test results, relevant CLI transcripts and updated user documentation in review requests. The alpha maintainer works directly on main. Coordinate submissions with the maintainer before sending patches while licensing remains undecided. Follow [security guidance](SECURITY.md) for sensitive reports.

For local release preparation run `scripts/release.sh` at a reviewed clean commit. Inspect target/dist, release notes, included revision, starter and checksums. GitHub Actions runs the same script on an ephemeral runner with read-only checkout and no artifact upload. No automatic publication step exists. Before any manually authorized distribution, resolve licensing and reporting, review third-party notices, verify on a second Linux machine and authenticate the release channel.
