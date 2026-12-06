#!/usr/bin/env bash
#
# Check that every DOI and arXiv id cited in the docs and in the Rust sources
# is listed in the scientific sources registry, and that the French registry
# mirrors the English one.
#
# Usage:
#   scripts/check-sources.sh [ROOT]     # ROOT defaults to the repository root
#
# Reads ROOT/docs/**/*.md (except docs/superpowers/, the two registries) and
# ROOT/crates/**/*.rs for citations, and ROOT/docs/SOURCES.md plus
# ROOT/docs/FR/SOURCES-FR.md for the registry. Standard output, one line per
# problem:
#   missing: <id> (<file>:<line>)    cited, absent from docs/SOURCES.md
#   fr-mirror missing: <id>          in docs/SOURCES.md, absent from the French one
#
# Normalization before comparing: a DOI is lowercased and loses its `doi:` /
# `https://doi.org/` prefix and its trailing `.` `)` `]` (and `,` `;` `:` `*`);
# an arXiv id is cut down to NNNN.NNNNN, the `vN` suffix dropped.
#
# shortcut: only DOI and arXiv ids are machine-checked, a source cited by name alone (e.g. "Tsirogiannis et al., SIGMOD 2010") is not, upgrade when the registry gains a key-based citation syntax.
#
# Exit codes:
#   0 - every cited id is registered, in both languages
#   1 - at least one id is missing
#   2 - bad usage, or docs/SOURCES.md / docs/FR/SOURCES-FR.md does not exist

set -euo pipefail
export LC_ALL=C

EN_REGISTRY=docs/SOURCES.md
FR_REGISTRY=docs/FR/SOURCES-FR.md

usage() {
  echo "usage: check-sources.sh [ROOT]" >&2
  exit 2
}

[ $# -le 1 ] || usage
ROOT="${1:-$(cd "$(dirname "$0")/.." && pwd)}"
[ -d "${ROOT}" ] || usage
cd "${ROOT}"

for registry in "${EN_REGISTRY}" "${FR_REGISTRY}"; do
  if [ ! -f "${registry}" ]; then
    echo "error: ${registry} not found under ${ROOT}" >&2
    usage
  fi
done

# A DOI runs to the next blank, quote, bracket or backtick, and must end on a
# character that is not closing punctuation. An arXiv id is `arXiv:NNNN.NNNNN`,
# `arXiv NNNN.NNNNN` or an arxiv.org/<abs|pdf|html|...> URL, with an optional version.
DOI_BODY="[^][:space:]<>\"'\`]"
ID_RE="10\\.[0-9]{4,9}/${DOI_BODY}*[^][:space:]<>\"'\`.,;:)*]"
ID_RE="${ID_RE}|arxiv(:[[:space:]]*|[[:space:]]+|\\.org/[a-z]+/)[0-9]{4}\\.[0-9]{4,5}(v[0-9]+)?"

# normalize: `file:line:match` lines in, `id file:line` lines out.
normalize() {
  sed -E \
    -e 's/^([^:]+:[0-9]+):(10\..*)$/\2 \1/' \
    -e t \
    -e 's/^([^:]+:[0-9]+):.*[^0-9]([0-9]{4}\.[0-9]{4,5})(v[0-9]+)?$/\2 \1/' |
    awk '{ print tolower($1), $2 }'
}

# cited: `file:line:match` lines for every id cited outside the registries.
cited() {
  if [ -d docs ]; then
    find docs -name '*.md' ! -path 'docs/superpowers/*' ! -path "${EN_REGISTRY}" ! -path "${FR_REGISTRY}" \
      -exec grep -nHoiE "${ID_RE}" {} + || true
  fi
  if [ -d crates ]; then
    find crates -name '*.rs' -exec grep -nHoiE "${ID_RE}" {} + || true
  fi
}

# registered FILE: the sorted unique ids of one registry.
registered() {
  { grep -nHoiE "${ID_RE}" "$1" || true; } | normalize | cut -d' ' -f1 | sort -u
}

tmp="$(mktemp -d)"
trap 'rm -rf "${tmp}"' EXIT

cited | normalize | sort > "${tmp}/cited"
registered "${EN_REGISTRY}" > "${tmp}/en"
registered "${FR_REGISTRY}" > "${tmp}/fr"

# Each missing id once, with its first citation. FILENAME rather than NR==FNR:
# an empty registry would otherwise swallow the first citations file.
awk -v registry="${tmp}/en" '
  FILENAME == registry { have[$1]; next }
  !($1 in have) && !seen[$1]++ { print "missing: " $1 " (" $2 ")" }
' "${tmp}/en" "${tmp}/cited" > "${tmp}/problems"
comm -23 "${tmp}/en" "${tmp}/fr" | sed 's/^/fr-mirror missing: /' >> "${tmp}/problems"

cat "${tmp}/problems"
if [ -s "${tmp}/problems" ]; then
  exit 1
fi
