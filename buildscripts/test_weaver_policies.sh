#!/usr/bin/env bash
# Adapted from opentelemetry-weaver-packages (Apache-2.0):
# https://github.com/open-telemetry/opentelemetry-weaver-packages/blob/main/buildscripts/test_weaver_policies.sh

set -uo pipefail

test_filter=()
test_filter_matched=()
DEBUG=false
COVERAGE=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --debug)
      DEBUG=true
      shift
      ;;
    --coverage)
      COVERAGE=true
      shift
      ;;
    --test)
      if [[ -n "${2:-}" && "$2" != --* ]]; then
        test_filter+=("$2")
        test_filter_matched+=(0)
        shift 2
      else
        echo "Error: --test requires an argument."
        exit 1
      fi
      ;;
    -h | --help)
      echo "Usage: test_weaver_policies.sh [--debug] [--coverage] [--test {name}]"
      exit 0
      ;;
    *)
      echo "Invalid option: $1" >&2
      exit 1
      ;;
  esac
done

[[ "${DEBUG}" == "true" ]] && set -x

WEAVER="${WEAVER:-weaver}"
UPDATE_EXPECTED="${UPDATE_EXPECTED:-}"
ROOT="$(pwd)"

if ! command -v "${WEAVER}" >/dev/null 2>&1; then
  echo "weaver not found. Set the WEAVER environment variable or add it to your PATH."
  exit 1
fi

log_err() {
  echo "$1"
  exit 1
}

matches_test_filter() {
  local name="$1"
  [[ ${#test_filter[@]} -eq 0 ]] && return 0
  local i matched=false
  for i in "${!test_filter[@]}"; do
    if [[ "${test_filter[$i]}" == "$name" ]]; then
      test_filter_matched[i]=1
      matched=true
    fi
  done
  [[ "${matched}" == true ]]
}

check_test_filters_matched() {
  local i
  for i in "${!test_filter[@]}"; do
    if [[ "${test_filter_matched[$i]}" != "1" ]]; then
      echo "Error: --test '${test_filter[$i]}' matched no test." >&2
      return 1
    fi
  done
  return 0
}

# With UPDATE_EXPECTED=1 the observed output replaces the expected one instead
# of being diffed against it. Weaver's unstable-format warnings are dropped from the observed output, and
# an empty or missing context is normalized away, so expected files stay terse.
check_output() {
  local observed="$1"
  local expected="$2"
  local test_name="$3"
  local version_filter='map(select(.diagnostic.message | contains("is not yet stable") | not))'
  if [[ -n "${UPDATE_EXPECTED}" ]]; then
    jq -S "${version_filter} | sort_by(.diagnostic.message)" "${observed}" >"${expected}" ||
      log_err "  FAIL: could not update ${expected}"
    echo "  UPDATED: ${test_name} expected output."
    return
  fi
  if [[ ! -f "${expected}" ]]; then
    echo "  FAIL: Missing expected file: ${expected}"
    exit 1
  fi
  local normalize_filter='
    map(
      if (.error.violation | (has("context") | not))
          or .error.violation.context == {}
          or .error.violation.context == null
      then
        del(.error.violation.context) |
        .diagnostic.message |= gsub(", context=\\{}"; "")
      else . end
    )
  '
  local tmp_observed tmp_expected
  tmp_observed="$(mktemp)"
  tmp_expected="$(mktemp)"
  if ! jq -eS "${version_filter} | ${normalize_filter} | sort_by(.diagnostic.message)" "${observed}" >"${tmp_observed}"; then
    rm -f "${tmp_observed}" "${tmp_expected}"
    log_err "  FAIL: could not normalize ${observed}"
  fi
  if ! jq -esS "select(length == 1) | .[0] | arrays | ${normalize_filter} | sort_by(.diagnostic.message)" "${expected}" >"${tmp_expected}"; then
    rm -f "${tmp_observed}" "${tmp_expected}"
    log_err "  FAIL: expected a single JSON array of diagnostics in ${expected}"
  fi
  if diff "${tmp_observed}" "${tmp_expected}" >/dev/null; then
    echo "  PASS: ${test_name} matches expected output."
    rm -f "${tmp_observed}" "${tmp_expected}"
  else
    echo "  FAIL: ${test_name} differences found!"
    diff -u "${tmp_expected}" "${tmp_observed}"
    rm -f "${tmp_observed}" "${tmp_expected}"
    exit 1
  fi
}

# Signal identity belongs in the top-level signal_type and signal_name fields,
# never in context.
validate_signal_conventions() {
  local observed="$1"
  local test_name="$2"
  if [[ ! -f "${observed}" ]]; then
    echo "  FAIL: ${test_name} - missing observed diagnostics: ${observed}"
    exit 1
  fi

  local violations
  violations="$(jq -r --arg pattern '^(metric|event|span|entity)[_.](name|type)$' '
    [.[] |
      select(.error.violation.context != null) |
      . as $finding |
      (.error.violation.context | keys | map(select(test($pattern)))) as $bad_keys |
      select($bad_keys | length > 0) |
      "  - id=\($finding.error.violation.id), forbidden context keys=\($bad_keys)"
    ] | .[]
  ' "${observed}")"
  if [[ -n "${violations}" ]]; then
    echo "  FAIL: ${test_name} - signal identifiers found in context (use top-level signal_type/signal_name instead):"
    echo "${violations}"
    exit 1
  fi

  local missing
  missing="$(jq -r '
    [.[] |
      select(.error.violation.signal_type != null and .error.violation.signal_name == null) |
      "  - id=\(.error.violation.id), signal_type=\(.error.violation.signal_type)"
    ] | .[]
  ' "${observed}")"
  if [[ -n "${missing}" ]]; then
    echo "  FAIL: ${test_name} - findings have signal_type set but signal_name is missing:"
    echo "${missing}"
    exit 1
  fi

  echo "  PASS: ${test_name} - signal conventions."
}

run_policy_test() {
  local test_dir="$1"
  local package_dir="$2"
  local test_name="${test_dir#"${package_dir}"/}"
  matches_test_filter "${test_name#tests/}" || return 0

  local diagnostic_templates="${ROOT}/diagnostic_templates"
  local coverage_flag=()
  [[ "${COVERAGE}" == "true" ]] && coverage_flag=(--display-policy-coverage)

  echo "-> Running test [${test_name}] ..."
  local observed_dir="${package_dir}/observed-output/${test_name}"
  rm -rf "${observed_dir}"
  mkdir -p "${observed_dir}"

  local baseline_flag=()
  [[ -d "${test_dir}/base" ]] && baseline_flag=(--baseline-registry base)

  # The test directory is the working directory so that file provenance stays
  # relative. The model is checked without the policy first, so a broken model
  # is reported as such instead of as a policy mismatch.
  (
    cd "${test_dir}" || exit 1
    if ! "${WEAVER}" registry check -r current ${baseline_flag[@]+"${baseline_flag[@]}"} --quiet --v2 >"${observed_dir}/model-check.stdout" 2>&1; then
      echo "Test model in \"base\" or \"current\" is incorrect. Invalid test configuration."
      cat "${observed_dir}/model-check.stdout"
      exit 1
    fi
    NO_COLOR=1 "${WEAVER}" registry check \
      -r current \
      ${baseline_flag[@]+"${baseline_flag[@]}"} \
      -p "${package_dir}" \
      --v2 \
      --quiet \
      ${coverage_flag[@]+"${coverage_flag[@]}"} \
      --diagnostic-template="${diagnostic_templates}" \
      --diagnostic-format json \
      --diagnostic-stdout \
      >"${observed_dir}/diagnostic-output.raw" \
      2>"${observed_dir}/stderr"
    echo "$?" >"${observed_dir}/exit-status"
  ) || exit 1

  local all_diagnostics="${observed_dir}/diagnostic-output.all.json"
  if ! sed -n '/^\[/,$p' "${observed_dir}/diagnostic-output.raw" |
    jq -es 'select(length == 1) | .[0] | arrays' >"${all_diagnostics}"; then
    echo "  FAIL: ${test_name} - weaver did not produce a diagnostic JSON array."
    cat "${observed_dir}/stderr"
    cat "${observed_dir}/diagnostic-output.raw"
    exit 1
  fi

  # Policy findings and warnings are expected diagnostics. Anything else is an
  # engine failure, and must not be filtered out as if the policy found nothing.
  local engine_errors
  engine_errors="$(jq -r '
    [.[] |
      select(
        (.diagnostic.severity // "") != "Warning"
        and (.error.violation.type // "") != "PolicyFinding"
      ) |
      .diagnostic.message
    ] | .[]
  ' "${all_diagnostics}")" || {
    echo "  FAIL: ${test_name} - could not inspect weaver diagnostics."
    exit 1
  }
  if [[ -n "${engine_errors}" ]]; then
    echo "  FAIL: ${test_name} - policy engine errors:"
    echo "${engine_errors}"
    cat "${observed_dir}/stderr"
    exit 1
  fi

  local check_status finding_count
  check_status="$(cat "${observed_dir}/exit-status")"
  finding_count="$(jq '[.[] | select(.error.violation.type == "PolicyFinding")] | length' "${all_diagnostics}")"
  if [[ "${check_status}" != 0 && "${check_status}" != 1 ]]; then
    cat "${observed_dir}/stderr"
    log_err "  FAIL: ${test_name} - unexpected weaver exit status ${check_status}."
  fi
  if [[ "${check_status}" -ne 0 && "${finding_count}" -eq 0 ]]; then
    echo "  FAIL: ${test_name} - weaver exited with status ${check_status} but reported no policy findings."
    cat "${observed_dir}/stderr"
    exit 1
  fi

  jq -S 'map(select(.error.violation.type == "PolicyFinding"))' \
    "${all_diagnostics}" >"${observed_dir}/diagnostic-output.json" || log_err "  FAIL: could not extract policy findings for ${test_name}"
  check_output "${observed_dir}/diagnostic-output.json" "${test_dir}/expected-diagnostic-output.json" "${test_name} - Diagnostic Output"
  validate_signal_conventions "${observed_dir}/diagnostic-output.json" "${test_name}"
}

run_tests() {
  local package_dir="$1"
  local tests_dir="${package_dir}/tests"
  [[ -d "${tests_dir}" ]] || log_err "Error: Tests not found in '${tests_dir}' for policy package: ${package_dir}"
  local found=false
  for dir in "${tests_dir}"/*; do
    [[ -d "${dir}" ]] || continue
    found=true
    run_policy_test "${dir}" "${package_dir}"
  done
  [[ "${found}" == true ]] || log_err "  FAIL: no test cases in ${tests_dir}"
}

run_all_policy_package_tests() {
  local found=false
  for package in "${ROOT}"/policies/check/*; do
    [[ -d "${package}" ]] || continue
    found=true
    echo "---==== Policy Package - ${package#"${ROOT}"/policies/check/} ====---"
    [[ -f "${package}/README.md" ]] || echo "Missing README"
    run_tests "${package}"
  done
  [[ "${found}" == true ]] || log_err "  FAIL: no policy packages in ${ROOT}/policies/check"
}

# Run from inside a package to test only that package.
if [[ -d "tests" ]]; then
  echo "Running tests for ${PWD}..."
  ROOT="$(realpath "${PWD}/../../..")"
  run_tests "${PWD}"
else
  run_all_policy_package_tests
fi
check_test_filters_matched || exit 1
