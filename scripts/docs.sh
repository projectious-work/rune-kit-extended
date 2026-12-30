#!/usr/bin/env bash
# Preview or build the documentation site in docs-site/.
#
#   scripts/docs.sh serve [hugo arguments...]   live preview on http://localhost:1316/rune-kit-extended/
#   scripts/docs.sh build [hugo arguments...]   production build into docs-site/public/
#
# DOCS_BASE_URL overrides the base URL of the production build.
set -euo pipefail

DOCS_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../docs-site" && pwd)"
DOCS_BASE_URL="${DOCS_BASE_URL:-https://projectious-work.github.io/rune-kit-extended/}"
PORT=1316

die() {
  echo "docs: $*" >&2; exit 1
}

command="${1:-}"
case "${command}" in
  serve | build) shift ;;
  -h | --help)
    sed -n '2,7s/^# \{0,1\}//p' "${BASH_SOURCE[0]}"; exit 0
    ;;
  *) die "usage: scripts/docs.sh serve|build [hugo arguments...]" ;;
esac

for tool in hugo go npm; do
  command -v "${tool}" >/dev/null 2>&1 || die "${tool} is required. See docs-site/README.md."
done

# Reinstall when the lockfile is newer than the installed packages.
if [[ ! -f "${DOCS_ROOT}/node_modules/.package-lock.json" ||
  "${DOCS_ROOT}/package-lock.json" -nt "${DOCS_ROOT}/node_modules/.package-lock.json" ]]; then
  npm --prefix "${DOCS_ROOT}" ci
fi

if [[ "${command}" == serve ]]; then
  exec hugo server --source "${DOCS_ROOT}" --bind 0.0.0.0 --port "${PORT}" \
    --baseURL "http://localhost:${PORT}/rune-kit-extended/" "$@"
fi

hugo --source "${DOCS_ROOT}" --gc --minify --cleanDestinationDir --panicOnWarning \
  --baseURL "${DOCS_BASE_URL}" "$@"

# Each page has to bring its content security policy; one that only leads to another page needs none.
missing="$(grep -rL --include='*.html' -i -e 'http-equiv="\?content-security-policy' -e 'http-equiv="\?refresh' \
  "${DOCS_ROOT}/public" || true)"
[[ -z "${missing}" ]] || die "no content security policy in: ${missing}"
