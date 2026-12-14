#!/usr/bin/env bash

set -euo pipefail

ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
WRAPPER="${ROOT}/regeneration/weaver-regenerate.sh"
GO_TESTS="${ROOT}/templates/code/go/tests"
RUST_TESTS="${ROOT}/templates/code/rust/tests"

scratch_root="$(cd -- "${TMPDIR:-/tmp}" && pwd -P)"
TEST_TMP="$(mktemp -d "${scratch_root}/weaver-regeneration-tests.XXXXXX")"
trap 'rm -rf -- "${TEST_TMP}"' EXIT

pass() {
  printf '  PASS: %s\n' "$1"
}

fail() {
  printf '  FAIL: %s\n' "$1" >&2
  exit 1
}

assert_file() {
  [[ -f "$1" ]] || fail "expected file is missing: $1"
}

assert_absent() {
  [[ ! -e "$1" && ! -L "$1" ]] || fail "expected path to be absent: $1"
}

assert_same_tree() {
  local expected="$1"
  local actual="$2"
  if ! diff -r "${expected}" "${actual}"; then
    fail "directory contents differ: ${actual}"
  fi
}

generate() {
  local output="$1"
  shift
  "${WRAPPER}" --output "${output}" -- "$@"
}

printf '%s\n' '-> Testing Go regeneration with real template fixtures ...'
go_case="${TEST_TMP}/go case"
go_output="${go_case}/generated output"
mkdir -p "${go_case}"
generate "${go_output}" \
  -r "${GO_TESTS}/metrics/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/go
assert_file "${go_output}/myappmetric/metrics.go"
assert_file "${go_output}/authmetric/metrics.go"
assert_file "${go_output}/.weaver-regeneration-files"

mkdir -p "${go_output}/notes"
printf 'keep me\n' >"${go_output}/notes/unrelated.txt"
printf 'keep me too\n' >"${go_case}/sibling.txt"
generate "${go_output}" \
  -r "${GO_TESTS}/attributes/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/go
assert_file "${go_output}/myappattr/attributes.go"
assert_file "${go_output}/authattr/attributes.go"
assert_absent "${go_output}/myappmetric"
assert_absent "${go_output}/authmetric"
assert_absent "${go_output}/semconvmeter"
assert_file "${go_output}/notes/unrelated.txt"
assert_file "${go_case}/sibling.txt"
if grep -Fqx 'notes/unrelated.txt' "${go_output}/.weaver-regeneration-files"; then
  fail 'the manifest claimed an unrelated file'
fi
pass 'Go output removes obsolete metrics and preserves unrelated files'

printf '%s\n' '-> Testing Rust regeneration with real template fixtures ...'
rust_case="${TEST_TMP}/rust case"
rust_output="${rust_case}/generated output"
mkdir -p "${rust_case}"
generate "${rust_output}" \
  -r "${RUST_TESTS}/metrics/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/rust
assert_file "${rust_output}/metric.rs"
assert_file "${rust_output}/meter.rs"

printf 'keep me\n' >"${rust_output}/unrelated.txt"
printf 'keep me too\n' >"${rust_case}/sibling.txt"
generate "${rust_output}" \
  -r "${RUST_TESTS}/attributes/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/rust
assert_file "${rust_output}/attribute.rs"
assert_file "${rust_output}/mod.rs"
assert_absent "${rust_output}/metric.rs"
assert_absent "${rust_output}/meter.rs"
assert_file "${rust_output}/unrelated.txt"
assert_file "${rust_case}/sibling.txt"
pass 'Rust output removes obsolete metrics and preserves unrelated files'

printf '%s\n' '-> Testing failed generation preserves existing output ...'
cp -R "${go_case}" "${TEST_TMP}/go-before-failed-generation"
if generate "${go_output}" \
  -r "${GO_TESTS}/error_span_name_templates_ambiguous/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/go >"${TEST_TMP}/go-ambiguous.log" 2>&1; then
  fail 'the ambiguous Go span-name registry unexpectedly generated output'
fi
grep -Fq 'has name templates that derive the same ID' "${TEST_TMP}/go-ambiguous.log" || {
  cat "${TEST_TMP}/go-ambiguous.log" >&2
  fail 'the Go failure did not come from error_span_name_templates_ambiguous'
}
assert_same_tree "${TEST_TMP}/go-before-failed-generation" "${go_case}"
pass 'Go ambiguity failure leaves output and unrelated files unchanged'

if generate "${go_output}" --help >"${TEST_TMP}/empty.log" 2>&1; then
  fail 'a successful command that wrote no files replaced the output'
fi
assert_same_tree "${TEST_TMP}/go-before-failed-generation" "${go_case}"
pass 'an empty generation leaves the previous output unchanged'

cp -R "${rust_case}" "${TEST_TMP}/rust-before-failed-generation"
if generate "${rust_output}" \
  -r "${RUST_TESTS}/error_span_name_templates_ambiguous/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/rust >"${TEST_TMP}/rust-ambiguous.log" 2>&1; then
  fail 'the ambiguous Rust span-name registry unexpectedly generated output'
fi
grep -Fq 'has name templates that derive the same ID' "${TEST_TMP}/rust-ambiguous.log" || {
  cat "${TEST_TMP}/rust-ambiguous.log" >&2
  fail 'the Rust failure did not come from error_span_name_templates_ambiguous'
}
assert_same_tree "${TEST_TMP}/rust-before-failed-generation" "${rust_case}"
pass 'Rust ambiguity failure leaves output and unrelated files unchanged'

printf '%s\n' '-> Testing a first run into an existing directory ...'
existing_case="${TEST_TMP}/existing directory"
existing_output="${existing_case}/generated"
mkdir -p "${existing_output}/notes"
printf 'handwritten content\n' >"${existing_output}/schema.go"
printf 'keep me\n' >"${existing_output}/notes/unrelated.txt"
cp -R "${existing_output}" "${TEST_TMP}/unmanaged-before"
if generate "${existing_output}" -r "${GO_TESTS}/attributes/registry" --v2 --quiet -t "${ROOT}/templates" code/go >"${TEST_TMP}/collision.log" 2>&1; then
  fail 'the first generation overwrote a file it did not own'
fi
grep -Fq 'collides with generated output' "${TEST_TMP}/collision.log" || fail 'the collision was not reported'
assert_same_tree "${TEST_TMP}/unmanaged-before" "${existing_output}"
mv "${existing_output}/schema.go" "${existing_case}/handwritten.go"
generate "${existing_output}" \
  -r "${GO_TESTS}/attributes/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/go
assert_file "${existing_output}/schema.go"
if ! grep -Fq 'SchemaURL' "${existing_output}/schema.go"; then
  fail 'the new generation did not produce schema.go'
fi
assert_file "${existing_output}/notes/unrelated.txt"
pass 'an existing directory keeps unrelated files and receives new output'

printf '%s\n' '-> Testing rollback after a failed replacement ...'
rollback_case="${TEST_TMP}/rollback case"
rollback_output="${rollback_case}/generated output"
mkdir -p "${rollback_case}"
generate "${rollback_output}" \
  -r "${GO_TESTS}/metrics/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/go
printf 'keep me\n' >"${rollback_output}/unrelated.txt"
cp -R "${rollback_case}" "${TEST_TMP}/rollback-before"

fake_bin="${TEST_TMP}/fake-bin"
mkdir -p "${fake_bin}"
real_mv="$(command -v mv)"
rollback_output_physical="$(cd -- "${rollback_output}" && pwd -P)"
cat >"${fake_bin}/mv" <<'EOF'
#!/usr/bin/env bash
if [[ "${3:-}" == "${FAIL_MV_TARGET}" && ( ! -e "${FAIL_MV_MARKER}" || "${FAIL_MV_ALWAYS:-}" == 1 ) ]]; then
  : >"${FAIL_MV_MARKER}"
  exit 75
fi
exec "${REAL_MV}" "$@"
EOF
chmod +x "${fake_bin}/mv"

if PATH="${fake_bin}:${PATH}" \
  REAL_MV="${real_mv}" \
  FAIL_MV_TARGET="${rollback_output_physical}" \
  FAIL_MV_MARKER="${TEST_TMP}/mv-failed-once" \
  generate "${rollback_output}" \
  -r "${GO_TESTS}/attributes/registry" \
  --v2 \
  --quiet \
  -t "${ROOT}/templates" \
  code/go >"${TEST_TMP}/rollback.log" 2>&1; then
  fail 'the injected replacement failure unexpectedly succeeded'
fi
[[ -e "${TEST_TMP}/mv-failed-once" ]] || fail 'the replacement failure was not injected'
grep -Fq 'previous output was restored' "${TEST_TMP}/rollback.log" || {
  cat "${TEST_TMP}/rollback.log" >&2
  fail 'the wrapper did not report a successful rollback'
}
assert_same_tree "${TEST_TMP}/rollback-before" "${rollback_case}"
pass 'a failed directory swap restores the previous output'

work="${rollback_case}/.generated output.weaver-regeneration"
if PATH="${fake_bin}:${PATH}" \
  REAL_MV="${real_mv}" \
  FAIL_MV_TARGET="${rollback_output_physical}" \
  FAIL_MV_MARKER="${TEST_TMP}/mv-failed-twice" \
  FAIL_MV_ALWAYS=1 \
  generate "${rollback_output}" \
  -r "${GO_TESTS}/attributes/registry" \
  --v2 --quiet -t "${ROOT}/templates" code/go >"${TEST_TMP}/recovery.log" 2>&1; then
  fail 'the injected rollback failure unexpectedly succeeded'
fi
grep -Fq "previous output is preserved at ${work}/previous" "${TEST_TMP}/recovery.log" || fail 'the recovery location was not reported'
assert_absent "${rollback_output}"
assert_same_tree "${TEST_TMP}/rollback-before/generated output" "${work}/previous"
pass 'a failed rollback retains the complete previous output for recovery'

cp -R "${work}/previous" "${rollback_output}"
if generate "${rollback_output}" -r "${GO_TESTS}/attributes/registry" --v2 --quiet -t "${ROOT}/templates" code/go >"${TEST_TMP}/busy.log" 2>&1; then
  fail 'the wrapper reused a staging directory from another run'
fi
grep -Fq 'cannot create staging directory' "${TEST_TMP}/busy.log" || fail 'the existing staging directory was not reported'
assert_same_tree "${TEST_TMP}/rollback-before/generated output" "${rollback_output}"
assert_same_tree "${TEST_TMP}/rollback-before/generated output" "${work}/previous"
pass 'a second run cannot replace the output or overwrite recovery files'

printf '%s\n' '-> Testing dangerous paths and symlinks are rejected ...'
real_output="${TEST_TMP}/real-output"
mkdir -p "${real_output}"
printf 'keep me\n' >"${real_output}/keep.txt"
ln -s "${real_output}" "${TEST_TMP}/output-link"
if generate "${TEST_TMP}/output-link" -r "${GO_TESTS}/attributes/registry" --v2 --quiet -t "${ROOT}/templates" code/go >"${TEST_TMP}/symlink.log" 2>&1; then
  fail 'a symlinked output directory was accepted'
fi
assert_file "${real_output}/keep.txt"

real_parent="${TEST_TMP}/real-parent"
mkdir -p "${real_parent}"
ln -s "${real_parent}" "${TEST_TMP}/parent-link"
if generate "${TEST_TMP}/parent-link/generated" -r "${GO_TESTS}/attributes/registry" --v2 --quiet -t "${ROOT}/templates" code/go >"${TEST_TMP}/parent-symlink.log" 2>&1; then
  fail 'a symlinked output parent was accepted'
fi
mkdir -p "${real_parent}/nested"
if generate "${TEST_TMP}/parent-link/nested/generated" -r "${GO_TESTS}/attributes/registry" --v2 --quiet -t "${ROOT}/templates" code/go >"${TEST_TMP}/ancestor.log" 2>&1; then
  fail 'a symlinked ancestor was accepted'
fi
assert_absent "${real_parent}/nested/generated"

mkdir "${real_parent}/.git"
if generate "${real_parent}/.git/generated" -r "${GO_TESTS}/attributes/registry" --v2 --quiet -t "${ROOT}/templates" code/go >"${TEST_TMP}/git.log" 2>&1; then
  fail 'generation inside .git was accepted'
fi
assert_absent "${real_parent}/.git/generated"

if (cd "${real_output}" && "${WRAPPER}" --output . -- -r "${GO_TESTS}/attributes/registry" --v2 --quiet -t "${ROOT}/templates" code/go) >"${TEST_TMP}/cwd.log" 2>&1; then
  fail 'the working directory was accepted as output'
fi
assert_file "${real_output}/keep.txt"
pass 'dangerous paths and symlinks leave existing content untouched'

printf '%s\n' 'All safe regeneration tests passed.'
