#!/usr/bin/env bash
# Regression tests for false positives in the weaver package test harness.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT
LAST_LOG="${WORK_DIR}/last-command.log"

# The fixture directories are outside the checkout, where mise shims cannot
# discover the pinned versions from mise.toml.
if command -v mise >/dev/null 2>&1; then
  WEAVER="${WEAVER:-$(mise which weaver)}"
  jq_bin="$(mise which jq)"
  export WEAVER PATH="${jq_bin%/*}:${PATH}"
fi

in_dir() {
  local dir="$1"
  shift
  (cd "${dir}" && "$@")
}

run_expect_success() {
  local name="$1"
  shift
  if "$@" >"${LAST_LOG}" 2>&1; then
    echo "  PASS: ${name}"
  else
    cat "${LAST_LOG}" >&2
    echo "  FAIL: ${name} (expected success)" >&2
    exit 1
  fi
}

run_expect_failure() {
  local name="$1"
  shift
  if "$@" >"${LAST_LOG}" 2>&1; then
    cat "${LAST_LOG}" >&2
    echo "  FAIL: ${name} (expected failure)" >&2
    exit 1
  fi
  echo "  PASS: ${name}"
}

expect_last_log() {
  local name="$1"
  local pattern="$2"
  if grep -q -- "${pattern}" "${LAST_LOG}"; then
    echo "  PASS: ${name}"
  else
    cat "${LAST_LOG}" >&2
    echo "  FAIL: ${name} (missing: ${pattern})" >&2
    exit 1
  fi
}

copy_policy_fixture() {
  local dest="$1"
  local src="${ROOT}/policies/check/go_codegen"
  local package="${dest}/policies/check/go_codegen"
  mkdir -p "${package}/tests"
  cp "${src}"/*.rego "${src}/README.md" "${package}/"
  cp -R "${src}/tests/all_valid" "${src}/tests/invalid_aggregation" "${package}/tests/"
  cp -R "${ROOT}/diagnostic_templates" "${dest}/"
}

copy_go_template_fixture() {
  local dest="$1"
  local src="${ROOT}/templates/code/go"
  local package="${dest}/templates/code/go"
  mkdir -p "${package}/tests"
  cp "${src}"/*.j2 "${src}/weaver.yaml" "${src}/README.md" "${package}/"
  cp -R "${src}/tests/attributes" "${src}/tests/error_aggregation_counter" "${package}/tests/"
}

POLICIES_SCRIPT="${ROOT}/buildscripts/test_weaver_policies.sh"
TEMPLATES_SCRIPT="${ROOT}/buildscripts/test_weaver_templates.sh"
GO_CHECK_SCRIPT="${ROOT}/buildscripts/check_go_output.sh"

empty_fixture="${WORK_DIR}/empty"
mkdir -p "${empty_fixture}/policies/check" "${empty_fixture}/templates/code"
run_expect_failure "an empty policy suite fails" \
  in_dir "${empty_fixture}" "${POLICIES_SCRIPT}"
expect_last_log "the empty policy suite is reported" "no policy packages"
run_expect_failure "an empty template suite fails" \
  in_dir "${empty_fixture}" "${TEMPLATES_SCRIPT}"
expect_last_log "the empty template suite is reported" "no template packages"

echo "Policy harness:"
filter_fixture="${WORK_DIR}/policy-filter"
copy_policy_fixture "${filter_fixture}"
run_expect_success "a known --test name runs" \
  in_dir "${filter_fixture}" "${POLICIES_SCRIPT}" --test all_valid
run_expect_success "a list of known --test names runs" \
  in_dir "${filter_fixture}" "${POLICIES_SCRIPT}" --test all_valid --test invalid_aggregation
run_expect_success "a repeated known --test name matches" \
  in_dir "${filter_fixture}" "${POLICIES_SCRIPT}" --test all_valid --test all_valid
run_expect_failure "a single unknown --test name fails" \
  in_dir "${filter_fixture}" "${POLICIES_SCRIPT}" --test intentionally_nonexistent_case
expect_last_log "the unknown --test name is reported" "matched no test"
run_expect_failure "an unknown --test name fails in a mixed list" \
  in_dir "${filter_fixture}" "${POLICIES_SCRIPT}" --test all_valid --test intentionally_nonexistent_case
expect_last_log "the mixed-list failure names the unknown test" "intentionally_nonexistent_case"
run_expect_success "package-local policy tests still run" \
  in_dir "${filter_fixture}/policies/check/go_codegen" "${POLICIES_SCRIPT}" --test all_valid
run_expect_failure "package-local policy tests reject an unknown name" \
  in_dir "${filter_fixture}/policies/check/go_codegen" "${POLICIES_SCRIPT}" --test all_valid --test intentionally_nonexistent_case
expect_last_log "the package-local unknown name is reported" "matched no test"

engine_fixture="${WORK_DIR}/policy-engine"
copy_policy_fixture "${engine_fixture}"
printf 'package go_codegen\n\nthis is not valid rego !!!\n' \
  >"${engine_fixture}/policies/check/go_codegen/broken.rego"
run_expect_failure "a policy engine error fails a test expecting no findings" \
  in_dir "${engine_fixture}" "${POLICIES_SCRIPT}" --test all_valid
expect_last_log "the engine failure is reported" "policy engine errors"
expect_last_log "the engine failure details are shown" "Invalid policy file"

policy_expected_fixture="${WORK_DIR}/policy-expected"
copy_policy_fixture "${policy_expected_fixture}"
policy_expected="${policy_expected_fixture}/policies/check/go_codegen/tests/all_valid/expected-diagnostic-output.json"
cp "${policy_expected}" "${WORK_DIR}/all_valid-expected-diagnostic-output.json"
rm "${policy_expected}"
run_expect_failure "a missing policy expected file fails" \
  in_dir "${policy_expected_fixture}" "${POLICIES_SCRIPT}" --test all_valid
expect_last_log "the missing policy expected file is reported" "Missing expected file"
run_expect_success "the policy update flow recreates a missing expected file" \
  in_dir "${policy_expected_fixture}" env UPDATE_EXPECTED=1 "${POLICIES_SCRIPT}" --test all_valid
if [[ -f "${policy_expected}" ]]; then
  echo "  PASS: the policy update flow wrote expected diagnostics"
else
  echo "  FAIL: the policy update flow did not write expected diagnostics" >&2
  exit 1
fi
diff -u "${WORK_DIR}/all_valid-expected-diagnostic-output.json" "${policy_expected}" >/dev/null || {
  echo "  FAIL: regenerated policy expected output differs from the original" >&2
  exit 1
}
echo "  PASS: regenerated policy expected output matches the original"
printf '{}\n' >"${policy_expected}"
run_expect_failure "an object cannot stand in for an empty diagnostic array" \
  in_dir "${policy_expected_fixture}" "${POLICIES_SCRIPT}" --test all_valid
expect_last_log "the invalid diagnostic fixture is reported" "expected a single JSON array"

echo "Template harness:"
template_fixture="${WORK_DIR}/template-expected"
copy_go_template_fixture "${template_fixture}"
template_expected="${template_fixture}/templates/code/go/tests/attributes/expected"
cp -R "${template_expected}" "${WORK_DIR}/attributes-expected"
rm -rf "${template_expected}"
run_expect_failure "a missing template expected directory fails" \
  in_dir "${template_fixture}" "${TEMPLATES_SCRIPT}"
expect_last_log "the missing template expected directory is reported" "Missing expected directory"
run_expect_success "the template update flow recreates a missing expected directory" \
  in_dir "${template_fixture}" env UPDATE_EXPECTED=1 "${TEMPLATES_SCRIPT}"
if [[ -d "${template_expected}" ]]; then
  echo "  PASS: the template update flow wrote expected output"
else
  echo "  FAIL: the template update flow did not write expected output" >&2
  exit 1
fi
diff -r "${WORK_DIR}/attributes-expected" "${template_expected}" >/dev/null || {
  echo "  FAIL: regenerated template expected output differs from the original" >&2
  exit 1
}
echo "  PASS: regenerated template expected output matches the original"
run_expect_success "intentional expected-error.txt cases still pass" \
  in_dir "${template_fixture}" "${TEMPLATES_SCRIPT}"
expect_last_log "the expected-error case ran" "fails with the expected error"
run_expect_success "package-local template tests still run" \
  in_dir "${template_fixture}/templates/code/go" "${TEMPLATES_SCRIPT}"
printf '\n' >"${template_fixture}/templates/code/go/tests/error_aggregation_counter/expected-error.txt"
run_expect_failure "a blank expected diagnostic fails" \
  in_dir "${template_fixture}" "${TEMPLATES_SCRIPT}"
expect_last_log "the blank diagnostic is reported" "empty expected-error.txt"

echo "Go output harness:"
go_fixture="${WORK_DIR}/go-output"
mkdir -p "${go_fixture}/templates/code/go/tests/missing_expected/registry"
mkdir -p "${go_fixture}/templates/code/go/tests/error_case"
cp "${ROOT}/templates/code/go/weaver.yaml" "${go_fixture}/templates/code/go/"
printf 'expected error\n' >"${go_fixture}/templates/code/go/tests/error_case/expected-error.txt"
run_expect_failure "a missing Go expected directory fails" \
  in_dir "${go_fixture}" "${GO_CHECK_SCRIPT}"
expect_last_log "the missing Go expected directory is reported" "Missing expected directory"

echo "All harness regression tests passed."
