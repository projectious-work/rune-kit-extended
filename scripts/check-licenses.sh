#!/usr/bin/env bash
# Check the licenses of all dependencies against the company table (SSC-007 to SSC-012 in
# .standards/software-supply-chain.md): all packages of the four Rust workspaces with cargo-deny and
# deny.toml, and the npm packages of docs-site/ with the lists below. cargo-deny also checks the
# advisories and the sources, for which it uses the network.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$root"

if ! cargo deny --version >/dev/null 2>&1; then
  echo "check-licenses: cargo-deny is missing. Install: cargo install cargo-deny --locked" >&2
  exit 1
fi

status=0
for manifest in Cargo.toml trial/Cargo.toml upstream/Cargo.toml examples/mobile/Cargo.toml; do
  echo "$manifest"
  cargo deny --config deny.toml --manifest-path "$manifest" --workspace --all-features --locked \
    check licenses advisories sources || status=1
done

echo "docs-site/package-lock.json"
python3 - docs-site/package-lock.json <<'PYTHON' || status=1
import json, re, sys

PERMISSIVE = {
    "0BSD", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "BSL-1.0", "BlueOak-1.0.0",
    "CC0-1.0", "ISC", "MIT", "PSF-2.0", "Unicode-3.0", "Unicode-DFS-2016", "Unlicense", "Zlib",
}
# (package name, license in the lock file, review). None: the lock file names no license.
REVIEWED = [
    (r"lightningcss(-.+)?", "MPL-2.0", "runs in the Tailwind CLI when the site is built; unmodified, not published"),
    (r"elkjs", "EPL-2.0 OR GPL-3.0-or-later", "used under EPL-2.0; unmodified part of the published mermaid.min.js, "
     "with its license and source named in docs-site/static/vendor/mermaid/NOTICE.txt"),
    (r"khroma", None, "MIT by its file `license`; part of the published mermaid.min.js"),
]


def allowed(license):
    """One allowed license is enough in an expression with OR; anything else must match as a whole."""
    return any(part.strip("() ") in PERMISSIVE for part in re.split(r"\s+OR\s+", license or ""))


with open(sys.argv[1], encoding="utf-8") as file:
    packages = {path: data for path, data in json.load(file)["packages"].items() if path}
failures = []
for path, data in packages.items():
    name, license = path.rpartition("node_modules/")[2], data.get("license")
    reviewed = any(re.fullmatch(pattern, name) and license == known for pattern, known, _ in REVIEWED)
    if not reviewed and not allowed(license):
        failures.append(f"{name}: {license or 'no license found'}")
if failures:
    sys.exit("\n".join(failures))
print(f"{len(packages)} packages have an allowed license")
PYTHON

exit "$status"
