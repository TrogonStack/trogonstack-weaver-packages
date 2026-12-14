#!/usr/bin/env bash

set -euo pipefail

REPOSITORY_URL="https://github.com/TrogonStack/trogonstack-weaver-packages.git"
WEAVER="${WEAVER:-weaver}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FIXTURE="${ROOT}/buildscripts/release/registry"
INVALID_FIXTURE="${ROOT}/buildscripts/release/invalid-registry"
cd "${ROOT}"

usage() {
  echo "Usage: $0 trogonstack-weaver-packages@v{major}.{minor}.{patch}" >&2
}

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

if [[ $# -ne 1 ]]; then
  usage
  exit 2
fi

release_tag="$1"
if [[ ! "${release_tag}" =~ ^trogonstack-weaver-packages@v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?$ ]]; then
  echo "Invalid release tag: ${release_tag}" >&2
  echo "Expected the component-qualified form trogonstack-weaver-packages@v{major}.{minor}.{patch}." >&2
  usage
  exit 2
fi

if ! command -v "${WEAVER}" >/dev/null 2>&1; then
  fail "weaver not found. Set WEAVER or add weaver to PATH."
fi
if ! command -v git >/dev/null 2>&1; then
  fail "git is required to resolve the published release tag."
fi
if [[ ! -d "${FIXTURE}" ]]; then
  fail "release fixture not found: ${FIXTURE}"
fi
if [[ ! -d "${INVALID_FIXTURE}" ]]; then
  fail "invalid release fixture not found: ${INVALID_FIXTURE}"
fi

templates_url="${REPOSITORY_URL}@${release_tag}[templates]"
policy_url="${REPOSITORY_URL}@${release_tag}[policies/check/go_codegen]"
work_dir="$(mktemp -d)"
trap 'rm -rf "${work_dir}"' EXIT

echo "Release tag: ${release_tag}"
if ! tag_ref="$(git ls-remote --exit-code --tags "${REPOSITORY_URL}" "refs/tags/${release_tag}" "refs/tags/${release_tag}^{}")"; then
  fail "could not resolve published tag: ${release_tag}"
fi
tag_sha="$(awk 'NR == 1 { sha = $1 } /\^\{\}$/ { sha = $1 } END { print sha }' <<<"${tag_ref}")"
if [[ ! "${tag_sha}" =~ ^[0-9a-f]{40,64}$ ]]; then
  fail "could not resolve published tag: ${release_tag}"
fi
echo "Published commit: ${tag_sha}"

assert_file() {
  local target="$1"
  local file="$2"
  if [[ ! -s "${file}" ]]; then
    fail "${target} did not generate ${file#"${work_dir}/generated/"}"
  fi
}

assert_contains() {
  local target="$1"
  local file="$2"
  local text="$3"
  if ! grep -Fq -- "${text}" "${file}"; then
    fail "${target} output ${file#"${work_dir}/generated/"} does not contain ${text}"
  fi
}

echo "-> Checking ${policy_url}"
if ! NO_COLOR=1 "${WEAVER}" registry check \
  --v2 \
  --quiet \
  -r "${FIXTURE}" \
  -p "${policy_url}" \
  >"${work_dir}/policy.log" 2>&1; then
  cat "${work_dir}/policy.log" >&2
  fail "public policy rejected the synthetic registry"
fi
echo "  PASS: public policy accepts the synthetic registry."

echo "-> Checking that the public policy rejects an invalid registry"
if NO_COLOR=1 "${WEAVER}" registry check \
  --v2 \
  --quiet \
  -r "${INVALID_FIXTURE}" \
  -p "${policy_url}" \
  --diagnostic-format json \
  --diagnostic-stdout \
  >"${work_dir}/invalid-policy.json"; then
  fail "public policy accepted an invalid synthetic registry"
fi
if ! jq -e 'any(.[].error.violation;
    .type == "PolicyFinding" and .id == "go_codegen_metric_without_namespace" and
    .signal_type == "metric" and .signal_name == "duration" and .level == "violation"
  )' "${work_dir}/invalid-policy.json" >/dev/null; then
  cat "${work_dir}/invalid-policy.json" >&2
  fail "public policy failed without the expected namespace finding"
fi
echo "  PASS: public policy rejects the invalid synthetic registry with the expected finding."

generate_target() {
  local target="$1"
  local output="${work_dir}/generated/${target#code/}"
  local params=()
  mkdir -p "${output}"
  if [[ "${target}" == "code/go" ]]; then
    params=(--param import_path=example.com/release/smoke)
  fi

  echo "-> Generating ${target} from ${templates_url}"
  if ! NO_COLOR=1 "${WEAVER}" registry generate \
    --v2 \
    --quiet \
    -r "${FIXTURE}" \
    -p "${policy_url}" \
    -t "${templates_url}" \
    ${params[@]+"${params[@]}"} \
    "${target}" \
    "${output}" \
    >"${work_dir}/${target#code/}.log" 2>&1; then
    cat "${work_dir}/${target#code/}.log" >&2
    fail "${target} generation failed"
  fi
}

assert_common_metric() {
  local target="$1"
  local file="$2"
  assert_contains "${target}" "${file}" "release.smoke.task.duration"
}

check_go() {
  local output="${work_dir}/generated/go"
  assert_file code/go "${output}/doc.go"
  assert_file code/go "${output}/schema.go"
  assert_file code/go "${output}/releaseattr/attributes.go"
  assert_file code/go "${output}/releasemetric/metrics.go"
  assert_file code/go "${output}/smokemeter/meter.go"
  assert_file code/go "${output}/internal/scope/meter.go"
  assert_contains code/go "${output}/schema.go" "https://example.com/schemas/release-smoke/1.0.0"
  assert_contains code/go "${output}/releaseattr/attributes.go" "release.smoke.task.id"
  assert_common_metric code/go "${output}/releasemetric/metrics.go"
  echo "  PASS: Go generated schema, attributes, metrics, and meter output."
}

check_python() {
  local output="${work_dir}/generated/python"
  assert_file code/python "${output}/__init__.py"
  assert_file code/python "${output}/attributes.py"
  assert_file code/python "${output}/metrics.py"
  assert_contains code/python "${output}/attributes.py" "release.smoke.task.id"
  assert_common_metric code/python "${output}/metrics.py"
  echo "  PASS: Python generated schema, attributes, and metrics output."
}

check_rust() {
  local output="${work_dir}/generated/rust"
  assert_file code/rust "${output}/mod.rs"
  assert_file code/rust "${output}/attribute.rs"
  assert_file code/rust "${output}/metric.rs"
  assert_file code/rust "${output}/meter.rs"
  assert_file code/rust "${output}/scope.rs"
  assert_contains code/rust "${output}/attribute.rs" "release.smoke.task.id"
  assert_common_metric code/rust "${output}/metric.rs"
  echo "  PASS: Rust generated modules, attributes, metrics, and meter output."
}

check_typescript() {
  local output="${work_dir}/generated/typescript"
  assert_file code/typescript "${output}/schema.ts"
  assert_file code/typescript "${output}/attributes.ts"
  assert_file code/typescript "${output}/metrics.ts"
  assert_contains code/typescript "${output}/schema.ts" "https://example.com/schemas/release-smoke/1.0.0"
  assert_contains code/typescript "${output}/attributes.ts" "release.smoke.task.id"
  assert_common_metric code/typescript "${output}/metrics.ts"
  echo "  PASS: TypeScript generated schema, attributes, and metrics output."
}

check_typescript_effect() {
  local output="${work_dir}/generated/typescript_effect"
  assert_file code/typescript_effect "${output}/metrics.ts"
  assert_contains code/typescript_effect "${output}/metrics.ts" "release.smoke.task.id"
  assert_common_metric code/typescript_effect "${output}/metrics.ts"
  echo "  PASS: Effect TypeScript generated metrics output."
}

check_k6() {
  local output="${work_dir}/generated/k6"
  assert_file code/k6 "${output}/schema.ts"
  assert_file code/k6 "${output}/metrics.ts"
  assert_contains code/k6 "${output}/schema.ts" "https://example.com/schemas/release-smoke/1.0.0"
  assert_contains code/k6 "${output}/metrics.ts" "release.smoke.task.id"
  assert_contains code/k6 "${output}/metrics.ts" "release_smoke_task_duration"
  assert_contains code/k6 "${output}/metrics.ts" "release_smoke_task_started"
  echo "  PASS: k6 generated schema and native metrics output."
}

for target in code/go code/python code/rust code/typescript code/typescript_effect code/k6; do
  generate_target "${target}"
  "check_${target#code/}"
done

echo "PASS: ${release_tag} serves the public policy and all template packages."
