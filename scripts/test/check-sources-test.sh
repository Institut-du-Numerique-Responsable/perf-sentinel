#!/usr/bin/env bash
#
# Self-test harness for scripts/check-sources.sh.
#
# Usage:
#   scripts/test/check-sources-test.sh
#   VERBOSE=1 scripts/test/check-sources-test.sh   # also print each stdout/stderr
#
# For each scenario: builds a throwaway repository tree under $(mktemp -d),
# runs the script under test on it and asserts the exit code, the exact
# standard output and, when given, a fragment of the standard error. Nothing
# touches the real repository. Prints one PASS/FAIL line per scenario and a
# summary. Exit 0 iff every scenario matches.

set -u

SCRIPT_UNDER_TEST="$(cd "$(dirname "$0")/../.." && pwd)/scripts/check-sources.sh"

PASS=0
FAIL=0

# --- Fixtures ---------------------------------------------------------------

# put PATH CONTENT: write one file of the throwaway tree, creating its folders.
put() {
  mkdir -p "$(dirname "$1")"
  printf '%s\n' "$2" > "$1"
}

# registries EN [FR]: write both registries, the French one defaults to the English text.
registries() {
  put docs/SOURCES.md "$1"
  put docs/FR/SOURCES-FR.md "${2-$1}"
}

s_all_present() {
  put docs/A.md 'See doi:10.1145/3177754 for the model.'
  registries '- doi:10.1145/3177754'
}
s_doi_missing() {
  put docs/X.md 'Cited in 10.1109/TPDS.2024.3492336 of the paper.'
  registries '- doi:10.1145/3177754'
}
s_doi_normalization() {
  put docs/A.md 'See (https://doi.org/10.1145/3177754).'
  registries '- doi:10.1145/3177754'
}
s_doi_case() {
  put docs/A.md 'See 10.1109/CCGRID57682.2023.00020 for the figures.'
  registries '- doi:10.1109/CCGrid57682.2023.00020'
}
s_arxiv_missing_in_rs() {
  put crates/a/src/lib.rs '//! See arXiv:2401.15985 for the method.'
  registries '- doi:10.1145/3177754'
}
s_arxiv_version_suffix() {
  put docs/A.md 'Read https://arxiv.org/abs/2401.15985v2 first.'
  registries '- arXiv:2401.15985'
}
s_arxiv_html() {
  put docs/A.md 'Read https://arxiv.org/html/2401.15985v2 first.'
  registries '- doi:10.1145/3177754'
}
s_superpowers_ignored() {
  put docs/superpowers/x.md 'Cites 10.1109/TPDS.2024.3492336.'
  registries '- doi:10.1145/3177754'
}
s_fr_mirror_missing() {
  put docs/A.md 'See doi:10.1145/3177754.'
  registries '- doi:10.1145/3177754' '- nothing yet'
}
s_no_registry() {
  put docs/A.md 'See doi:10.1145/3177754.'
}

# --- Harness ----------------------------------------------------------------

# run_scenario NAME EXPECTED_EXIT SETUP EXPECTED_STDOUT [STDERR_FRAGMENT]
run_scenario() {
  local name="$1" expected_exit="$2" setup_func="$3" expected_out="$4" err_fragment="${5-}"

  local tmpdir
  tmpdir=$(mktemp -d) || { echo "harness error: mktemp -d failed" >&2; exit 1; }
  mkdir "${tmpdir}/root"
  local actual_exit
  actual_exit=$(
    cd "${tmpdir}/root" || exit 1
    "${setup_func}"
    "${BASH}" "${SCRIPT_UNDER_TEST}" "${tmpdir}/root" > "${tmpdir}/stdout.txt" 2> "${tmpdir}/stderr.txt"
    echo "$?"
  )

  local problems="" actual_out
  actual_out="$(cat "${tmpdir}/stdout.txt" 2>/dev/null)"
  [ "${actual_exit}" = "${expected_exit}" ] || problems="expected exit ${expected_exit}, got ${actual_exit}; "
  [ "${actual_out}" = "${expected_out}" ] || problems="${problems}stdout is '${actual_out}', expected '${expected_out}'; "
  if [ -n "${err_fragment}" ]; then
    grep -qF -- "${err_fragment}" "${tmpdir}/stderr.txt" 2>/dev/null || problems="${problems}stderr lacks '${err_fragment}'; "
  fi

  if [ -z "${problems}" ]; then
    echo "PASS: ${name} (exit ${actual_exit})"
    PASS=$((PASS + 1))
  else
    echo "FAIL: ${name} (${problems%; })"
    FAIL=$((FAIL + 1))
  fi
  if [ -n "${VERBOSE-}" ]; then
    sed 's/^/    | /' "${tmpdir}/stdout.txt" "${tmpdir}/stderr.txt"
  fi
  rm -rf "${tmpdir}"
}

# --- Drive ------------------------------------------------------------------

run_scenario "all-present" 0 s_all_present ""
run_scenario "doi-missing" 1 s_doi_missing \
  "missing: 10.1109/tpds.2024.3492336 (docs/X.md:1)"
run_scenario "doi-normalization" 0 s_doi_normalization ""
run_scenario "doi-case" 0 s_doi_case ""
run_scenario "arxiv-missing-in-rs" 1 s_arxiv_missing_in_rs \
  "missing: 2401.15985 (crates/a/src/lib.rs:1)"
run_scenario "arxiv-version-suffix" 0 s_arxiv_version_suffix ""
run_scenario "arxiv-html" 1 s_arxiv_html \
  "missing: 2401.15985 (docs/A.md:1)"
run_scenario "superpowers-ignored" 0 s_superpowers_ignored ""
run_scenario "fr-mirror-missing" 1 s_fr_mirror_missing \
  "fr-mirror missing: 10.1145/3177754"
run_scenario "no-registry" 2 s_no_registry "" "usage:"

echo ""
echo "Summary: ${PASS} passed, ${FAIL} failed"
[ "${FAIL}" -eq 0 ]
