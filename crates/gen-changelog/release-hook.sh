#!/bin/bash
set -exo pipefail

# Release hook for gen-changelog crate
# Called by cargo release via pre-release-hook
# Runs from: crates/gen-changelog/

NAME="CHANGELOG.md"
PACKAGE="gen-changelog"
REPO_DIR="../.."

# NEW_VERSION is set by cargo release
VERSION="${NEW_VERSION:-${1}}"

if [[ -z "${VERSION}" ]]; then
    echo "Error: No version specified (set NEW_VERSION or pass as argument)" >&2
    exit 1
fi

# Build README from docs components
cat docs/readme/head.md > README.md
# shellcheck disable=SC2129
cat docs/readme/lib.md >> README.md
cat docs/main.md >> README.md
cat docs/readme/tail.md >> README.md

echo "Rebuilt README.md from docs components"

# The versions the shipped (committed) change log lists. The new file must list
# them all, whichever `gen-changelog` the release runs. The committed file is
# the baseline, not the working tree, which may hold the output of a failed
# attempt. A file that is not committed, as before a first release, gives none.
previous_versions="$(git show "HEAD:./${NAME}" 2>/dev/null \
    | sed -n 's/^## \[\([0-9][^]]*\)\].*/\1/p' | sort -u || true)"

# The versions the shipped file marks `[YANKED]`. A generator older than the
# release ignores the file of yanked versions, so the marks are checked too.
previous_yanked="$(git show "HEAD:./${NAME}" 2>/dev/null \
    | sed -n 's/^## \[\([0-9][^]]*\)\].* \[YANKED\]$/\1/p' | sort -u || true)"

# Generate CHANGELOG.md. Remove any file left by an earlier attempt, so that
# the checks below see only what this run wrote.
rm -f "${NAME}"

# The releases before the crate's own tags are releases of the crate, whose
# files were at the repository root then, so no commit of theirs relates to it.
# `--keep-earlier-releases` writes them. The generator may be older than the
# release and not know the option, so pass it only when the help lists it.
generate_help="$(gen-changelog generate --help 2>/dev/null || true)"
options=()
if [[ "${generate_help}" == *"--keep-earlier-releases"* ]]; then
    options+=(--keep-earlier-releases)
fi

gen-changelog generate \
    --package "${PACKAGE}" \
    --display-summaries \
    "${options[@]}" \
    --name "${NAME}" \
    --repository-dir "${REPO_DIR}" \
    --next-version "${VERSION}"

echo "Generated ${NAME} for ${PACKAGE}@${VERSION}"

# Fail the release, before it is committed or tagged, if the generated file is
# not the one to ship: missing, without the new version, with a version heading
# that appears twice, or without a version that the previous file listed. The
# duplicate check covers the whole file, so a repeated heading in older history
# also blocks the release until it is fixed.
if [[ ! -s "${NAME}" ]]; then
    echo "Error: ${NAME} was not written" >&2
    exit 1
fi

if ! grep -q -F "## [${VERSION}]" "${NAME}"; then
    echo "Error: ${NAME} has no section for ${VERSION}" >&2
    exit 1
fi

duplicates="$(sed -n 's/^## \[\([^]]*\)\].*/\1/p' "${NAME}" | sort | uniq -d)"
if [[ -n "${duplicates}" ]]; then
    echo "Error: ${NAME} has duplicate version headings:" >&2
    echo "${duplicates}" >&2
    exit 1
fi

new_versions="$(sed -n 's/^## \[\([0-9][^]]*\)\].*/\1/p' "${NAME}" | sort -u)"
lost="$(comm -23 <(echo "${previous_versions}") <(echo "${new_versions}") | sed '/^$/d')"
if [[ -n "${lost}" ]]; then
    echo "Error: ${NAME} has lost versions the previous file listed:" >&2
    echo "${lost}" >&2
    echo "If a version is meant to go, remove its heading from the committed ${NAME} first, in its own commit, and release again." >&2
    exit 1
fi

new_yanked="$(sed -n 's/^## \[\([0-9][^]]*\)\].* \[YANKED\]$/\1/p' "${NAME}" | sort -u)"
lost_marks="$(comm -23 <(echo "${previous_yanked}") <(echo "${new_yanked}") | sed '/^$/d')"
if [[ -n "${lost_marks}" ]]; then
    echo "Error: ${NAME} has lost [YANKED] marks the previous file had:" >&2
    echo "${lost_marks}" >&2
    echo "Check that the generator reads the file of yanked versions. If a mark is meant to go, remove the mark from the committed ${NAME} first, in its own commit, and release again." >&2
    exit 1
fi

echo "Checked ${NAME}: ${VERSION} present, no duplicate headings, no version or [YANKED] mark lost"
