#!/usr/bin/env bash
# Linker for Linux targets (.cargo/config.toml): links with lld, which is much faster than GNU ld on
# Rune's large crates (ADR-0007). Uses ld.lld from the PATH when there is one, and otherwise the lld
# that every Rust toolchain contains behind its gcc-ld wrapper, so no system package is needed.
# Arguments pass unchanged to the C compiler driver.
set -euo pipefail

if command -v ld.lld >/dev/null 2>&1; then
  exec cc -fuse-ld=lld "$@"
fi

sysroot="$(rustc --print sysroot)"
host=""
while read -r key value; do
  if [[ "${key}" == "host:" ]]; then
    host="${value}"
  fi
done < <(rustc -vV)
if [[ -z "${host}" ]]; then
  echo "cc-lld.sh: rustc -vV printed no host triple" >&2
  exit 1
fi

exec cc -fuse-ld=lld "-B${sysroot}/lib/rustlib/${host}/bin/gcc-ld" "$@"
