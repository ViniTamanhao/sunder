"""Collect notices for the two locked release builds, including build tools."""
import json
from pathlib import Path
import shutil
import subprocess
import sys


def output(*args):
    return subprocess.check_output(args, text=True)


def graph(target, *roots):
    metadata = json.loads(output("cargo", "metadata", "--locked", "--offline",
                                 "--format-version", "1", "--filter-platform", target))
    packages = {}
    for package in metadata["packages"]:
        key = (package["name"], "v" + package["version"])
        if key in packages:
            raise SystemExit(f"Ambiguous source for {key}")
        packages[key] = package
    tree = output("cargo", "tree", "--locked", "--offline", "--target", target,
                  "--edges", "normal,build", "--prefix", "none", "--format", "{p}",
                  *[arg for root in roots for arg in ("-p", root)])
    keys = {tuple(line.split()[:2]) for line in tree.splitlines() if line}
    return {key: packages[key] for key in keys if key[0] not in roots}


def collect(destination):
    host = graph("x86_64-unknown-linux-gnu", "sunder")
    guests = graph("wasm32-wasip2", "sunder-sensor", "sunder-preview", "sunder-recorder")
    packages = {**host, **guests}
    wasmtime = next(p for p in host.values() if p["name"] == "wasmtime")
    shared = Path(wasmtime["manifest_path"]).with_name("LICENSE")
    entries = []
    for key, package in sorted(packages.items()):
        name, version = key
        expression = package["license"]
        source = Path(package["manifest_path"]).parent
        files = sorted(p for p in source.iterdir() if p.is_file() and
                       p.name.upper().startswith(("LICENSE", "LICENCE", "COPYING",
                                                  "COPYRIGHT", "NOTICE", "UNLICENSE")))
        # Several Wasmtime workspace crates omit their shared license file.
        if not files and expression == "Apache-2.0 WITH LLVM-exception" and name.startswith(
                ("cranelift-", "pulley-", "wasmtime-internal-")):
            files = [shared]
        if not expression or not files or not package["source"]:
            raise SystemExit(f"Review missing notices for {name} {version}")
        scope = " + ".join(label for label, data in [("host", host), ("guest", guests)]
                           if key in data)
        directory = f"{name}-{version[1:]}"
        folder = destination / directory
        folder.mkdir()
        for path in files:
            shutil.copyfile(path, folder / path.name)
        entries.append(f"{directory}\t{scope}\t{expression}")
    rust = Path(output("rustc", "--print", "sysroot").strip()) / "share/doc/rust"
    shutil.copyfile(rust / "COPYRIGHT-library.html", destination / "COPYRIGHT-library.html")
    shutil.copytree(rust / "licenses", destination / "rust-licenses")
    index = destination / "INDEX.txt"
    index.write_text("Package directory\tBuild graph (including build tools)\tDeclared license\n"
                     + "\n".join(entries) + "\n", encoding="utf-8")
    print(f"Collected notices for {len(host)} host and {len(guests)} guest dependencies "
          f"({len(entries)} distinct name/version pairs).")


if __name__ == "__main__":
    root = Path(sys.argv[1])
    root.mkdir()
    collect(root)
