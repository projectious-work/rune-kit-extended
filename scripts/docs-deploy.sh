#!/usr/bin/env bash
# Publish the documentation site to the gh-pages branch, which GitHub Pages serves.
#
#   scripts/docs-deploy.sh --dry-run   build the site and its commit, push nothing
#   scripts/docs-deploy.sh             publish the current origin/main
#
# Builds the gallery of this commit too (scripts/docs-gallery.sh), which needs the Rust tools of
# scripts/build-web.sh. The first run creates gh-pages. Every run adds one generated commit and never
# force-pushes. Never edit gh-pages by hand.
#
# DOCS_REMOTE selects another remote (default: origin).
set -euo pipefail

readonly REPO="projectious-work/rune-kit-extended"
readonly SITE_URL="https://projectious-work.github.io/rune-kit-extended/"
REMOTE="${DOCS_REMOTE:-origin}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

die() {
  echo "docs-deploy: $*" >&2; exit 1
}

dry_run=false
case "${1:-}" in
  "") ;;
  --dry-run) dry_run=true ;;
  -h | --help)
    sed -n '2,12s/^# \{0,1\}//p' "${BASH_SOURCE[0]}"; exit 0
    ;;
  *) die "unknown argument: $1 (see --help)" ;;
esac

cd "${ROOT}"
[[ -z "$(git status --porcelain)" ]] || die "the working tree has uncommitted changes."
git var GIT_COMMITTER_IDENT >/dev/null 2>&1 || die "set git user.name and user.email first."
git fetch --quiet "${REMOTE}" main
source_commit="$(git rev-parse HEAD)"
if [[ "${source_commit}" != "$(git rev-parse FETCH_HEAD)" ]]; then
  [[ "${dry_run}" == true ]] || die "HEAD is not ${REMOTE}/main. Only merged commits are published."
  echo "docs-deploy: HEAD is not ${REMOTE}/main; a real deployment would stop here." >&2
fi

work="$(mktemp -d)"
trap 'rm -rf -- "${work}"' EXIT
scripts/docs-gallery.sh
[[ -z "$(git status --porcelain)" ]] || die "building the gallery changed files in the working tree."
DOCS_BASE_URL="${SITE_URL}" scripts/docs.sh build --destination "${work}/site"
touch "${work}/site/.nojekyll"
for page in index.html 404.html docs/index.html docs/getting-started/index.html docs/roadmap/index.html changelog/index.html \
  gallery/index.html gallery/app/{index.html,app.js,app_bg.wasm,THIRD_PARTY_NOTICES.txt,RUST_LIBRARY_NOTICES.html}; do
  [[ -s "${work}/site/${page}" ]] || die "the build has no ${page}."
done

grep -q "${source_commit}" "${work}/site/gallery/index.html" || die "the gallery is not of commit ${source_commit:0:12}."

# Build the commit in a temporary index, so that the checkout stays as it is.
export GIT_INDEX_FILE="${work}/index"
git -C "${work}/site" --git-dir="$(git rev-parse --absolute-git-dir)" --work-tree=. add --all --force .
tree="$(git write-tree)"
unset GIT_INDEX_FILE

parent=()
if git ls-remote --exit-code "${REMOTE}" refs/heads/gh-pages >/dev/null; then
  git fetch --quiet "${REMOTE}" gh-pages
  if [[ "${tree}" == "$(git rev-parse 'FETCH_HEAD^{tree}')" ]]; then
    echo "docs-deploy: gh-pages already has this content."
    exit 0
  fi
  parent=(-p "$(git rev-parse FETCH_HEAD)")
fi
commit="$(git commit-tree "${tree}" ${parent[@]+"${parent[@]}"} \
  -m "docs: deploy ${source_commit:0:12}" \
  -m "Source: https://github.com/${REPO}/commit/${source_commit}
Generator: $(hugo version | cut -d' ' -f1-2)")"

if [[ "${dry_run}" == true ]]; then
  echo "docs-deploy: dry run passed; nothing was pushed. Files: $(git ls-tree -r --name-only "${commit}" | wc -l)"
  exit 0
fi
git push "${REMOTE}" "${commit}:refs/heads/gh-pages"

pages="$(gh api "repos/${REPO}/pages" --jq '.source.branch + .source.path' 2>/dev/null || true)"
[[ "${pages}" == "gh-pages/" ]] || die "gh-pages is pushed, but GitHub Pages does not serve it.
Open https://github.com/${REPO}/settings/pages and choose branch gh-pages, folder / (root)."
for path in "" docs/ docs/roadmap/ gallery/ gallery/app/ gallery/app/app_bg.wasm; do
  curl -fsS -o /dev/null --retry 8 --retry-delay 10 --retry-all-errors "${SITE_URL}${path}" ||
    die "${SITE_URL}${path} does not respond. GitHub may still be publishing; check again in a few minutes."
done
echo "docs-deploy: published ${source_commit:0:12} at ${SITE_URL}"
