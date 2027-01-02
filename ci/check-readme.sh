#!/bin/bash
# Checks the documents of the repository: the two READMEs, the guide and the command
# reference, the policy files, the contents of the crate's docs/ and the front page of
# the library. Run from anywhere in the repository; prints every problem and exits 1 if
# there is one. CI runs it as the `repository_checks` job.
#
# Both READMEs:
#   - a link into this repository names a file that exists and, when it has a
#     fragment, a heading that exists;
#   - a reference link has a definition;
#   - the Rust badge names the rust-version of the workspace manifest.
#
# The crate README, which crates.io shows and which is written by hand:
#   - it has no relative link, which crates.io cannot follow.
#
# The guide and the command reference, which the crate README links to: a
# relative link names a file that exists and, when it has a fragment, a heading
# that exists.
#
# The documents of the crate, under docs/: only the files the checks below and
# the tests know. A document nothing checks goes stale unseen, as a copy of the
# command reference did, so a new one is added to the list here with its check.
#
# The policy files at the root, SECURITY.md and CONTRIBUTING.md: a link into this
# repository names a file that exists and, when it has a fragment, a heading
# that exists. Both READMEs link to both files.
#
# The library, which is internal to the command and has no documented API:
#   - building its documentation leaves nothing but the front page, so docs.rs
#     shows no item or module;
#   - a link of the front page into this repository names a file that exists
#     and, when it has a fragment, a heading that exists.
#
# The workspace README, which is written by hand:
#   - the crates table has a row, and a link to the README, for every member;
#   - a relative link names a file that exists;
#   - GitHub, raw GitHub and CircleCI links name this repository's organisation,
#     and a crates.io link names a crate of the workspace.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
crate="${root}/crates/gen-changelog"
failed=0

problem() {
    echo "error: $*" >&2
    failed=1
}

# The target of every link in a file: inline links and reference definitions.
link_targets() {
    local file="$1"
    {
        grep -oE '\]\([^)[:space:]]+' "${file}" | sed 's/^](//'
        sed -n 's/^\[[^]]*\]:[[:space:]]*\([^[:space:]]*\).*$/\1/p' "${file}"
    } | sort -u
}

# The anchors GitHub gives to the headings of a document: fenced code is not a
# heading, and a repeated heading gets -1, -2, and so on.
anchors() {
    local file="$1"
    awk '
        /^```/ { fenced = !fenced; next }
        fenced || !/^#+ / { next }
        {
            sub(/^#+ +/, "")
            slug = tolower($0)
            gsub(/[^a-z0-9 _-]/, "", slug)
            gsub(/ /, "-", slug)
            n = seen[slug]++
            print (n ? slug "-" n : slug)
        }
    ' "${file}"
}

# Links into this repository, counted in `repo_links`.
repo_links=0
check_repo_links() {
    local file="$1" name="$2" target path fragment
    local repo_link='^https://(github\.com/jerus-org/gen-changelog/(blob|tree)|raw\.githubusercontent\.com/jerus-org/gen-changelog)/main/'
    repo_links=0
    while IFS= read -r target; do
        [[ "${target}" =~ ${repo_link} ]] || continue
        path="${target#"${BASH_REMATCH[0]}"}"
        fragment=""
        if [[ "${path}" == *'#'* ]]; then
            fragment="${path#*#}"
            path="${path%%#*}"
        fi
        repo_links=$((repo_links + 1))
        if [[ ! -e "${root}/${path}" ]]; then
            problem "${name} links to ${path}, which is not there"
        elif [[ -n "${fragment}" ]] && ! anchors "${root}/${path}" | grep -qxF -- "${fragment}"; then
            problem "${name}: ${path} has no heading for #${fragment}"
        fi
    done <<<"$(link_targets "${file}")"
}

check_references() {
    local file="$1" name="$2" defined used
    defined="$(sed -n 's/^\[\([^]]*\)\]:.*$/\1/p' "${file}" | tr '[:upper:]' '[:lower:]')"
    while IFS= read -r used; do
        [[ -z "${used}" ]] && continue
        grep -qxF -- "${used}" <<<"${defined}" ||
            problem "${name}: the reference link [${used}] has no definition"
    done < <(grep -oE '\]\[[^]]+\]' "${file}" | sed 's/^\]\[//; s/\]$//' | tr '[:upper:]' '[:lower:]' | sort -u)
}

# A relative link of a document names a file that exists and, with a fragment,
# a heading that exists in it. A link with a scheme is not checked here.
check_doc_links() {
    local file="$1" name="$2" target path fragment dest
    while IFS= read -r target; do
        [[ -z "${target}" ]] && continue
        case "${target}" in
            *://* | mailto:*) continue ;;
            *) ;;
        esac
        path="${target%%#*}"
        fragment=""
        [[ "${target}" == *'#'* ]] && fragment="${target#*#}"
        if [[ -z "${path}" ]]; then
            dest="${file}"
        else
            dest="$(dirname "${file}")/${path}"
        fi
        if [[ ! -e "${dest}" ]]; then
            problem "${name} links to ${target}, which is not there"
        elif [[ -n "${fragment}" ]] && ! anchors "${dest}" | grep -qxF -- "${fragment}"; then
            problem "${name}: ${target} has no heading for #${fragment}"
        fi
    done <<<"$(link_targets "${file}")"
}

# The documents under docs/ are the ones that are checked: the guide and the
# command reference and the front page of the library. Only files in the
# repository count, so a backup or a .DS_Store on a contributor's machine does
# not fail the script.
check_docs_files() {
    local known=" guide.md lib.md reference.md " file name
    while IFS= read -r file; do
        name="${file#crates/gen-changelog/docs/}"
        case "${known}" in
            *" ${name} "*) ;;
            *) problem "docs/${name} is a document that no check covers: check it and add it to check_docs_files, or remove it" ;;
        esac
    done < <(git -C "${root}" ls-files -- crates/gen-changelog/docs | sort)
    for name in ${known}; do
        [[ -f "${crate}/docs/${name}" ]] || problem "docs/${name} is listed in check_docs_files but is not there"
    done
}

# The documentation of the library is its front page and nothing else: any other
# file is the page of an item or of a module.
check_library_hidden() {
    local target="${CARGO_TARGET_DIR:-${root}/target}" dir entry name extra=""
    if ! cargo doc --quiet --no-deps --lib -p gen-changelog --manifest-path "${root}/Cargo.toml"; then
        problem "cargo doc failed for the library"
        return
    fi
    dir="${target}/doc/gen_changelog"
    if [[ ! -d "${dir}" ]]; then
        problem "cargo doc wrote no documentation for the library in ${dir}"
        return
    fi
    for entry in "${dir}"/*; do
        name="${entry##*/}"
        case "${name}" in
            index.html | all.html | sidebar-items.js) ;;
            *) extra="${extra}${name} " ;;
        esac
    done
    if [[ -n "${extra}" ]]; then
        problem "the library documents more than its front page: ${extra}"
    fi
}

rust_version="$(sed -n 's/^rust-version = "\([0-9.]*\)"$/\1/p' "${root}/Cargo.toml")"
check_badge() {
    local file="$1" name="$2"
    if [[ -z "${rust_version}" ]]; then
        problem "no rust-version in the workspace Cargo.toml"
        return
    fi
    grep -qF "img.shields.io/badge/rust-${rust_version}+-" "${file}" ||
        problem "${name}: the badge image does not name Rust ${rust_version}, the rust-version of the workspace"
    grep -qF "[![Rust ${rust_version}+]" "${file}" ||
        problem "${name}: the badge text does not name Rust ${rust_version}, the rust-version of the workspace"
}

# --- The crate README --------------------------------------------------------

readme="${crate}/README.md"

while IFS= read -r target; do
    [[ -z "${target}" ]] && continue
    case "${target}" in
        *://* | '#'* | mailto:*) ;;
        *) problem "crate README: ${target} is a relative link, so it breaks off GitHub: use the full URL" ;;
    esac
done <<<"$(link_targets "${readme}")"

check_repo_links "${readme}" "the crate README"
crate_links="${repo_links}"
if [[ ${crate_links} -lt 3 ]]; then
    problem "the crate README links into the repository only ${crate_links} times; it should point to the guide"
fi
check_references "${readme}" "crate README"
check_badge "${readme}" "crate README"

# --- The guide ---------------------------------------------------------------

check_doc_links "${crate}/docs/guide.md" "the guide"
check_doc_links "${crate}/docs/reference.md" "the command reference"

# --- The policy files --------------------------------------------------------

for policy in SECURITY.md CONTRIBUTING.md; do
    if [[ ! -f "${root}/${policy}" ]]; then
        problem "${policy} is not there"
        continue
    fi
    check_doc_links "${root}/${policy}" "${policy}"
    check_repo_links "${root}/${policy}" "${policy}"
done
for readme_file in "${readme}" "${root}/README.md"; do
    for policy in SECURITY.md CONTRIBUTING.md; do
        link_targets "${readme_file}" | grep -qE "(^|/)${policy//./\\.}(#.*)?$" ||
            problem "${readme_file#"${root}"/} does not link to ${policy}"
    done
done

# --- The documents -----------------------------------------------------------

check_docs_files

# --- The library -------------------------------------------------------------

check_library_hidden
check_repo_links "${crate}/docs/lib.md" "the library notice"

# --- The workspace README ----------------------------------------------------

workspace_readme="${root}/README.md"

# The members, as the paths of the crate directories.
members="$(
    sed -n 's/^members = \[\(.*\)\]$/\1/p' "${root}/Cargo.toml" | tr ',' '\n' | tr -d ' "' | sed '/^$/d'
)"
crate_names=""
if [[ -z "${members}" ]]; then
    problem "no members = [...] on one line in the workspace Cargo.toml"
fi
while IFS= read -r dir; do
    [[ -z "${dir}" ]] && continue
    if [[ "${dir}" == *'*'* ]]; then
        problem "${dir}: list each workspace member by path"
        continue
    fi
    name="$(sed -n '/^\[package\]/,/^\[/s/^name = "\([^"]*\)"$/\1/p' "${root}/${dir}/Cargo.toml")"
    if [[ -z "${name}" ]]; then
        problem "${dir}/Cargo.toml has no package name"
        continue
    fi
    crate_names+="${name}"$'\n'
    grep -qE "^\|.*\*\*${name}\*\*" "${workspace_readme}" ||
        problem "the workspace README crates table has no row for ${name}"
    grep -qxF "${dir}/README.md" <<<"$(link_targets "${workspace_readme}")" ||
        problem "the workspace README has no link to the README of ${name} (${dir}/README.md)"
done <<<"${members}"

while IFS= read -r target; do
    [[ -z "${target}" ]] && continue
    case "${target}" in
        *://* | '#'* | mailto:*) continue ;;
        *) ;;
    esac
    [[ -e "${root}/${target%%#*}" ]] ||
        problem "the workspace README links to ${target}, which does not exist"
done <<<"$(link_targets "${workspace_readme}")"

# The CircleCI badge names the repository as gh/<owner>/<repository>.
while IFS= read -r found; do
    [[ -z "${found}" ]] && continue
    owner="${found%/gen-changelog}"
    owner="${owner##*/}"
    [[ "${owner}" == "jerus-org" ]] ||
        problem "the workspace README: ${found} is not this repository's organisation"
done < <(grep -oE '(github\.com|raw\.githubusercontent\.com|circleci\.com/([A-Za-z0-9_-]+/)*gh)/[^/ )]+/gen-changelog' "${workspace_readme}")

while IFS= read -r found; do
    [[ -z "${found}" ]] && continue
    grep -qxF -- "${found#crates.io/crates/}" <<<"${crate_names}" ||
        problem "the workspace README: ${found} is not a crate of this workspace"
done < <(grep -oE 'crates\.io/crates/[A-Za-z0-9_-]+' "${workspace_readme}")

check_repo_links "${workspace_readme}" "the workspace README"
workspace_links="${repo_links}"
check_references "${workspace_readme}" "workspace README"
check_badge "${workspace_readme}" "workspace README"

if [[ ${failed} -eq 0 ]]; then
    echo "crate README: ${crate_links} links into the repository resolve, no relative links, badge names Rust ${rust_version}"
    echo "guide and command reference: every relative link and heading resolves"
    echo "documents: docs/ holds only the documents that are checked"
    echo "policy files: SECURITY.md and CONTRIBUTING.md links resolve, both READMEs link to both"
    echo "library: its documentation is the front page only, and its links resolve"
    echo "workspace README: every crate listed, ${workspace_links} links into the repository resolve, links name this repository, badge names Rust ${rust_version}"
fi
exit "${failed}"
