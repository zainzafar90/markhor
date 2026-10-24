#!/usr/bin/env python3
"""License tally of the spike's macOS build graph, from `cargo metadata` (no cargo-deny here)."""

import collections
import json
import subprocess
import sys

COPYLEFT = ("GPL", "LGPL", "AGPL", "MPL", "EPL", "CDDL", "EUPL", "OSL", "SSPL", "CC-BY-SA")


def build_graph(manifest_dir: str) -> dict:
    output = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--filter-platform", "aarch64-apple-darwin"],
        cwd=manifest_dir,
        capture_output=True,
        text=True,
        check=True,
    )
    return json.loads(output.stdout)


def reachable(meta: dict) -> list:
    """Normal and build dependencies only: dev-dependencies do not ship."""
    nodes = {node["id"]: node for node in meta["resolve"]["nodes"]}
    root = meta["resolve"]["root"]
    seen, stack = set(), [root]
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            if any(kind["kind"] in (None, "build") for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    seen.discard(root)
    packages = {package["id"]: package for package in meta["packages"]}
    return [packages[package_id] for package_id in seen]


def main() -> int:
    packages = reachable(build_graph(sys.argv[1]))
    by_license = collections.defaultdict(list)
    for package in packages:
        license_text = package.get("license") or f"license_file: {package.get('license_file')}"
        source = "git" if (package.get("source") or "").startswith("git+") else "crates.io"
        by_license[license_text].append(f"{package['name']} {package['version']} ({source})")

    print(f"{len(packages)} packages in the macOS build graph")
    for license_text, names in sorted(by_license.items(), key=lambda item: -len(item[1])):
        flag = " <- copyleft or unusual" if any(word in license_text for word in COPYLEFT) else ""
        print(f"{len(names):4}  {license_text}{flag}")
    print()
    for license_text, names in sorted(by_license.items()):
        if any(word in license_text for word in COPYLEFT) or "OR" not in license_text and "MIT" not in license_text:
            print(f"{license_text}: {', '.join(sorted(names))}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
