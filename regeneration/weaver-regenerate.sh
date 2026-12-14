#!/usr/bin/env bash

set -euo pipefail
unset CDPATH

PROGRAM="${0##*/}"
MANIFEST_NAME=".weaver-regeneration-files"
MANIFEST_HEADER="weaver-regeneration-v1"

usage() {
  cat <<'EOF'
Generate into a dedicated directory without leaving stale generated files.

Usage:
  weaver-regenerate.sh --output DIRECTORY -- [weaver registry generate arguments]

The arguments after -- are passed to `weaver registry generate`, which must
include the template target. The wrapper appends its staging directory as the
generation output, so do not pass an output directory after --.

Options:
  -o, --output DIRECTORY  Dedicated generated directory to replace.
  -h, --help              Show this help.

Set WEAVER to the Weaver executable when it is not named `weaver` on PATH.
EOF
}

die() {
  printf '%s: %s\n' "${PROGRAM}" "$*" >&2
  exit 1
}

validate_manifest() {
  local manifest="$1"
  local header
  [[ -f "${manifest}" && ! -L "${manifest}" ]] || die "invalid generation manifest: ${manifest}"
  IFS= read -r header <"${manifest}" || die "cannot read generation manifest: ${manifest}"
  [[ "${header}" == "${MANIFEST_HEADER}" ]] || die "unrecognized generation manifest: ${manifest}"
}

output=""
while [[ $# -gt 0 ]]; do
  case "$1" in
  -o | --output)
    [[ $# -ge 2 ]] || die "$1 requires a directory"
    output="$2"
    shift 2
    ;;
  -h | --help)
    usage
    exit 0
    ;;
  --)
    shift
    break
    ;;
  *)
    die "unknown option: $1"
    ;;
  esac
done

[[ -n "${output}" ]] || die "--output is required"
[[ $# -gt 0 ]] || die "pass the weaver registry generate arguments after --"

weaver="${WEAVER:-weaver}"
command -v "${weaver}" >/dev/null 2>&1 || die "weaver executable not found: ${weaver}"

while [[ "${output}" == */ && "${output}" != "/" ]]; do
  output="${output%/}"
done
[[ "${output}" != "/" ]] || die "refusing to replace the filesystem root"

[[ "${output}" != *$'\n'* ]] || die "output paths cannot contain newlines"
prefix="$(pwd -P)"
[[ "${output}" == /* ]] && prefix=""
path_without_leading_slash="${output#/}"
IFS='/' read -r -a output_parts <<<"${path_without_leading_slash}"
for part in "${output_parts[@]}"; do
  case "${part}" in
  "" | "." | "..")
    die "output must be a canonical path without '.', '..', or empty components: ${output}"
    ;;
  .[gG][iI][tT])
    die "refusing to use a .git directory as generation output: ${output}"
    ;;
  esac
  prefix="${prefix}/${part}"
  [[ ! -L "${prefix}" ]] || die "symlink in output path: ${prefix}"
done

if [[ "${output}" == */* ]]; then
  output_parent="${output%/*}"
  [[ -n "${output_parent}" ]] || output_parent="/"
else
  output_parent="."
fi
output_base="${output##*/}"

[[ -d "${output_parent}" ]] || die "output parent does not exist: ${output_parent}"
output_parent_physical="$(cd -P -- "${output_parent}" && pwd -P)" || die "cannot resolve output parent: ${output_parent}"
[[ "${output_parent_physical}" != "/" ]] || die "refusing to replace a top-level directory: ${output}"

output_physical="${output_parent_physical}/${output_base}"
[[ "${output_physical}/" != */.[gG][iI][tT]/* ]] || die "refusing to generate inside .git"
[[ ! -L "${output_physical}" ]] || die "output must not be a symlink: ${output}"
if [[ -e "${output_physical}" && ! -d "${output_physical}" ]]; then
  die "output exists but is not a directory: ${output}"
fi

cwd_physical="$(pwd -P)"
for protected in "${cwd_physical}" "${HOME:-}"; do
  [[ -n "${protected}" ]] || continue
  protected_physical="$(cd -P -- "${protected}" 2>/dev/null && pwd -P)" || continue
  if [[ "${output_physical}" == "${protected_physical}" || "${protected_physical}" == "${output_physical}"/* ]]; then
    die "output must not be the working directory, home directory, or one of their parents: ${output}"
  fi
done

# A private sibling holds the staged tree and rollback copy. Creating it also
# prevents two wrappers from swapping the same output concurrently.
work="${output_parent_physical}/.${output_base}.weaver-regeneration"
staging="${work}/generated"
backup="${work}/previous"
installed=false
cleanup() {
  local status=$?
  trap - EXIT
  trap '' HUP INT TERM
  if [[ -d "${backup}" && "${installed}" == false ]]; then
    if [[ ! -e "${output_physical}" && ! -L "${output_physical}" ]] && mv -- "${backup}" "${output_physical}"; then
      printf '%s: previous output was restored: %s\n' "${PROGRAM}" "${output}" >&2
    else
      printf '%s: previous output is preserved at %s\n' "${PROGRAM}" "${backup}" >&2
      exit 1
    fi
  fi
  rm -rf -- "${work}" || printf '%s: could not remove %s\n' "${PROGRAM}" "${work}" >&2
  exit "${status}"
}
mkdir -m 700 -- "${work}" || die "cannot create staging directory, check for another run or recovery files: ${work}"
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -- "${staging}"

check_tree() {
  local unexpected
  unexpected="$(find "$1" \( -iname .git -o ! -type d ! -type f \) -print -quit)" || die "cannot inspect $1"
  [[ -z "${unexpected}" ]] || die "unexpected .git entry, symlink or special file: ${unexpected}"
}

old_manifest="${output_physical}/${MANIFEST_NAME}"
if [[ -d "${output_physical}" ]]; then
  check_tree "${output_physical}"
  if [[ -e "${old_manifest}" ]]; then
    validate_manifest "${old_manifest}"
    tail -n +2 "${old_manifest}" >"${work}/owned"
  fi
fi

output_mode=""
if [[ -d "${output_physical}" ]]; then
  output_mode="$(stat -c '%a' "${output_physical}" 2>/dev/null || stat -f '%Lp' "${output_physical}")"
fi
if [[ -z "${output_mode}" ]]; then
  current_umask="$(umask)"
  output_mode="$(printf '%04o' "$((0777 & ~0${current_umask}))")"
fi

if ! NO_COLOR=1 "${weaver}" registry generate "$@" "${staging}"; then
  die "generation failed; previous output is unchanged: ${output}"
fi

check_tree "${staging}"
manifest_path="${staging}/${MANIFEST_NAME}"
[[ ! -e "${manifest_path}" ]] || die "generation produced the reserved manifest path: ${MANIFEST_NAME}"

find "${staging}" -type f -print0 >"${work}/files"
[[ -s "${work}/files" ]] || die "generation produced no files, leaving previous output unchanged"
while IFS= read -r -d '' file; do
  relative="${file#"${staging}/"}"
  [[ "${relative}" != *$'\n'* ]] || die "generated paths cannot contain newlines"
  printf '%s\n' "${relative}"
done <"${work}/files" >"${work}/paths"
{
  printf '%s\n' "${MANIFEST_HEADER}"
  LC_ALL=C sort "${work}/paths"
} >"${manifest_path}"

if [[ -d "${output_physical}" ]]; then
  find "${output_physical}" -type f -print0 >"${work}/old-files"
  while IFS= read -r -d '' old_file; do
    relative="${old_file#"${output_physical}/"}"
    [[ "${relative}" != *$'\n'* ]] || die "existing paths cannot contain newlines"
    [[ "${relative}" == "${MANIFEST_NAME}" ]] && continue
    if [[ -f "${work}/owned" ]] && grep -Fxq -- "${relative}" "${work}/owned"; then
      continue
    fi
    destination="${staging}/${relative}"
    [[ ! -e "${destination}" ]] || die "unrelated file collides with generated output: ${relative}"
    mkdir -p -- "${destination%/*}"
    cp -p -- "${old_file}" "${destination}"
  done <"${work}/old-files"
fi

chmod "${output_mode}" "${staging}"
if [[ -d "${output_physical}" ]]; then
  mv -- "${output_physical}" "${backup}" || die "could not move previous output aside: ${output}"
fi
mv -- "${staging}" "${output_physical}" || die "could not install generated output: ${output}"
installed=true
