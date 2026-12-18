#!/usr/bin/env python3
"""Generate one synthetic registry with every code generator and compare facts.

The registry is deliberately small. It covers metric names, units, explicit
histogram boundaries, required attributes, optional attributes, and the
stable_only/exclude_deprecated filters. k6 is a native metrics target, so its
checks use the native wire name and skip unit and histogram buckets, which
native k6 cannot represent.
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = Path(__file__).resolve().parent
WEAVER = os.environ.get("WEAVER", "weaver")


@dataclass(frozen=True)
class Metric:
    unit: str | None
    boundaries: tuple[float, ...] | None
    required: frozenset[str]
    optional: frozenset[str]


def parse_float_list(text: str, *, strip_suffix: bool = False) -> tuple[float, ...]:
    values = []
    for part in text.split(","):
        part = part.strip()
        if not part:
            continue
        if strip_suffix:
            part = re.sub(r"_(?:f32|f64|i32|i64|u32|u64)$", "", part)
        values.append(float(part))
    return tuple(values)


def parse_python(out: Path) -> dict[str, Metric]:
    text = (out / "metrics.py").read_text()
    attributes = {}
    for constant, key in re.findall(
        r'^([A-Z0-9_]+_KEY): Final = "([^"]+)"',
        (out / "attributes.py").read_text(),
        re.M,
    ):
        attributes[constant] = key

    metrics = {}
    for match in re.finditer(r"^class (\w+):\n", text, re.M):
        start = match.end()
        following = re.search(r"^class \w+:\n", text[start:], re.M)
        body = text[start : start + following.start() if following else len(text)]
        name_match = re.search(r'NAME: Final = "([^"]+)"', body)
        if not name_match:
            continue
        unit = re.search(r'\bunit="([^"]*)"', body)
        boundaries = re.search(
            r"explicit_bucket_boundaries_advisory=\(\s*(.*?)\s*\)", body, re.S
        )
        required: set[str] = set()
        optional: set[str] = set()
        method = re.search(
            r"    def (?:add|record|set)\(\n(.*?)\n    \) ->", body, re.S
        )
        if method:
            required_fields = set()
            for line in method.group(1).splitlines():
                line = line.strip().rstrip(",")
                if (
                    not line
                    or line in {"self", "/", "*"}
                    or line.startswith("context:")
                ):
                    continue
                if "| None" in line or "=" in line:
                    continue
                if ":" in line:
                    field = line.split(":", 1)[0].strip()
                    if field != "amount":
                        required_fields.add(field)
            for constant, field in re.findall(
                r"attributes\.([A-Z0-9_]+_KEY): (\w+),", body
            ):
                if field in required_fields and constant in attributes:
                    required.add(attributes[constant])
            for constant in re.findall(
                r"_attributes\[attributes\.([A-Z0-9_]+_KEY)\] = \w+", body
            ):
                if constant in attributes:
                    optional.add(attributes[constant])
        metrics[name_match.group(1)] = Metric(
            unit=unit.group(1) if unit else None,
            boundaries=parse_float_list(boundaries.group(1)) if boundaries else None,
            required=frozenset(required),
            optional=frozenset(optional),
        )
    return metrics


def parse_go(out: Path) -> dict[str, Metric]:
    attribute_types = {}
    for attributes_file in out.glob("*attr/attributes.go"):
        text = attributes_file.read_text()
        constants = dict(re.findall(r'const (\w+) = attribute\.Key\("([^"]+)"\)', text))
        for type_name, constant in re.findall(
            r"func \((\w+)\) Key\(\) attribute\.Key \{\s*return (\w+)\s*\}", text
        ):
            if constant in constants:
                attribute_types[type_name] = constants[constant]

    metrics = {}
    for metrics_file in out.glob("*metric/metrics.go"):
        text = metrics_file.read_text()
        for match in re.finditer(
            r'func \((\w+)\) Name\(\) string \{\s*return "([^"]+)"\s*\}', text
        ):
            type_name, name = match.groups()
            constructor = re.search(
                rf"func New{re.escape(type_name)}\(meter semconvmeter\.Meter\)"
                rf" \([^)]*\) \{{\n(.*?)\n\}}",
                text,
                re.S,
            )
            if not constructor:
                continue
            body = constructor.group(1)
            unit = re.search(r'metric\.WithUnit\("([^"]*)"\)', body)
            boundaries = re.search(
                r"metric\.WithExplicitBucketBoundaries\(([^)]*)\)", body
            )
            optional: set[str] = set()
            recording = re.search(
                rf"func \(\w+ {type_name}\) (?:Add|Record)\(([^)]*)\)", text
            )
            if not recording:
                raise ValueError(f"{name}: no recording method")

            def required_keys(parameters: str) -> set[str]:
                return {
                    attribute_types[key]
                    for key in re.findall(r"\b\w+attr\.(\w+)", parameters)
                }

            required = required_keys(recording.group(1))
            attribute_set = re.search(rf"func New{type_name}Set\(([^)]*)\)", text)
            if attribute_set and required != required_keys(attribute_set.group(1)):
                raise ValueError(f"{name}: recording and set arguments disagree")
            for attribute_type in re.findall(
                rf"func With{re.escape(type_name)}\w+\(v [\w.]*\.(\w+)\)", text
            ):
                if attribute_type in attribute_types:
                    optional.add(attribute_types[attribute_type])
            metrics[name] = Metric(
                unit=unit.group(1) if unit else None,
                boundaries=parse_float_list(boundaries.group(1))
                if boundaries
                else None,
                required=frozenset(required),
                optional=frozenset(optional),
            )
    return metrics


def parse_rust(out: Path) -> dict[str, Metric]:
    attribute_types = {}
    attributes_file = out / "attribute.rs"
    if attributes_file.exists():
        text = attributes_file.read_text()
        for match in re.finditer(
            r"pub struct (\w+)\([^)]*\);\n\n(?:#\[[^\n]*\]\n)*impl \w+ \{\n"
            r'    pub const KEY: &\'static str = "([^"]+)";',
            text,
        ):
            attribute_types[match.group(1)] = match.group(2)

    text = (out / "metric.rs").read_text()
    metrics = {}
    for match in re.finditer(
        r"pub(?:\(crate\))? struct (\w+) \{\n    instrument: [^\n]+\n\}\n\n"
        r"(?:#\[[^\n]*\]\n)*impl \1 \{\n"
        r'    pub const NAME: &\'static str = "([^"]+)";',
        text,
    ):
        type_name, name = match.groups()
        start = match.end()
        end = text.find("\n}\n", start)
        body = text[start:end]
        unit = re.search(r'\.with_unit\("([^"]*)"\)', body)
        boundaries = re.search(r"\.with_boundaries\(vec!\[([^\]]*)\]\)", body)
        required: set[str] = set()
        function = re.search(
            r"pub fn (?:add|record)\(&self, value: [^,]+, ([^)]*)\)", body
        )
        if function:
            for attribute_type in re.findall(
                r": super::attribute::(\w+)", function.group(1)
            ):
                if attribute_type in attribute_types:
                    required.add(attribute_types[attribute_type])
        optional: set[str] = set()
        enum = re.search(
            rf"pub(?:\(crate\))? enum {re.escape(type_name)}Attr \{{(.*?)\n\}}", text, re.S
        )
        if enum:
            for attribute_type in re.findall(r"super::attribute::(\w+)", enum.group(1)):
                if attribute_type in attribute_types:
                    optional.add(attribute_types[attribute_type])
        metrics[name] = Metric(
            unit=unit.group(1) if unit else None,
            boundaries=(
                parse_float_list(boundaries.group(1), strip_suffix=True)
                if boundaries
                else None
            ),
            required=frozenset(required),
            optional=frozenset(optional),
        )
    return metrics


def typescript_attributes(
    text: str, type_name: str, body: str
) -> tuple[frozenset[str], frozenset[str]]:
    declaration = re.search(rf"export type {type_name} = \{{(.*?)\n\}};", text, re.S)
    if not declaration:
        raise ValueError(f"missing attribute declaration {type_name}")
    fields = dict(re.findall(r"readonly (\w+)(\??):", declaration.group(1)))
    required = dict(re.findall(r'"([^"]+)": attributes\.(\w+)', body))
    optional = dict(
        re.findall(r'(?:result|labels)\["([^"]+)"\] = attributes\.(\w+)', body)
    )
    if set(required.values()) != {k for k, marker in fields.items() if not marker}:
        raise ValueError(f"{type_name}: required fields and wire keys disagree")
    if set(optional.values()) != {k for k, marker in fields.items() if marker}:
        raise ValueError(f"{type_name}: optional fields and wire keys disagree")
    return frozenset(required), frozenset(optional)


def parse_typescript(out: Path) -> dict[str, Metric]:
    text = (out / "metrics.ts").read_text()
    constants = dict(re.findall(r'export const (METRIC_\w+) = "([^"]+)";', text))
    metrics = {}
    for match in re.finditer(r"export class (\w+) \{", text):
        type_name = match.group(1)
        if type_name.endswith("Observable"):
            continue
        start = match.end()
        end = text.find("\n}\n", start)
        body = text[start:end]
        constructor = re.search(
            r"meter\.create(?:Counter|Histogram|Gauge|UpDownCounter)"
            r"\((METRIC_\w+), \{(.*?)\n    \}\);",
            body,
            re.S,
        )
        if not constructor:
            continue
        constant, options = constructor.groups()
        unit = re.search(r'unit: "([^"]*)"', options)
        boundaries = re.search(r"explicitBucketBoundaries: \[([^\]]*)\]", options)
        required = optional = frozenset()
        attributes_type = re.search(
            r"(?:add|record)\(value: number, attributes: (\w+)[,)]", body
        )
        if attributes_type:
            converter = re.search(
                rf"function to{type_name}Attributes\([^)]*\)[^{{]*\{{(.*?)\n\}}",
                text,
                re.S,
            )
            if not converter:
                raise ValueError(f"{type_name}: missing attribute converter")
            required, optional = typescript_attributes(
                text, attributes_type.group(1), converter.group(1)
            )
        metrics[constants[constant]] = Metric(
            unit=unit.group(1) if unit else None,
            boundaries=parse_float_list(boundaries.group(1)) if boundaries else None,
            required=frozenset(required),
            optional=frozenset(optional),
        )
    return metrics


def parse_effect(out: Path) -> dict[str, Metric]:
    text = (out / "metrics.ts").read_text()
    metrics = {}
    for match in re.finditer(
        r"const (\w+) = (?:Metric\.mapInput\(\s*)?"
        r"Metric\.(?:counter|gauge|histogram)\(\"([^\"]+)\", \{(.*?)\n\s*\}\)",
        text,
        re.S,
    ):
        identifier, name, body = match.groups()
        unit = re.search(r'attributes: \{ unit: "([^"]*)" \}', body)
        boundaries = re.search(r"boundaries: \[([^\]]*)\]", body)
        update_name = identifier[0].upper() + identifier[1:]
        update = re.search(
            rf"export function update{update_name}\(([^)]*)\)\s*\{{(.*?)\n\}}",
            text,
            re.S,
        )
        if not update or not re.search(rf"\b{identifier}\b", update.group(2)):
            raise ValueError(f"{name}: missing update for {identifier}")
        required = optional = frozenset()
        attributes_type = re.search(r"attributes: (\w+)", update.group(1))
        if attributes_type:
            required, optional = typescript_attributes(
                text, attributes_type.group(1), update.group(2)
            )
        metrics[name] = Metric(
            unit=unit.group(1) if unit else None,
            boundaries=parse_float_list(boundaries.group(1)) if boundaries else None,
            required=required,
            optional=optional,
        )
    return metrics


def parse_k6(out: Path) -> dict[str, Metric]:
    metrics_file = out / "metrics.ts"
    if not metrics_file.exists():
        return {}
    text = metrics_file.read_text()
    constants = list(re.finditer(r'export const (METRIC_\w+) = "([^"]+)";', text))
    metrics = {}
    for index, match in enumerate(constants):
        name = match.group(2)
        end = constants[index + 1].start() if index + 1 < len(constants) else len(text)
        block = text[match.end() : end]
        required: set[str] = set()
        optional: set[str] = set()
        definitions = re.search(
            r"const definitions: readonly TagDefinition\[\] = (.*);", block
        )
        if definitions:
            for definition in json.loads(definitions.group(1)):
                target = required if definition.get("required") else optional
                target.add(definition["key"])
        fields = dict(re.findall(r'readonly "([^"]+)"(\??):', block))
        if required != {k for k, marker in fields.items() if not marker} or (
            optional != {k for k, marker in fields.items() if marker}
        ):
            raise ValueError(f"{name}: tag interface and runtime definitions disagree")
        metrics[name] = Metric(
            unit=None,
            boundaries=None,
            required=frozenset(required),
            optional=frozenset(optional),
        )
    return metrics


TARGETS = {
    "go": ("code/go", parse_go),
    "rust": ("code/rust", parse_rust),
    "python": ("code/python", parse_python),
    "typescript": ("code/typescript", parse_typescript),
    "typescript_effect": ("code/typescript_effect", parse_effect),
    "k6": ("code/k6", parse_k6),
}

MODES = {
    "default": {},
    "stable_only": {"stable_only": True},
    "exclude_deprecated": {"exclude_deprecated": True},
    "stable_only_exclude_deprecated": {
        "stable_only": True,
        "exclude_deprecated": True,
    },
}


def active(item: dict, mode: dict) -> bool:
    if mode.get("stable_only") and item.get("stability") != "stable":
        return False
    return not (mode.get("exclude_deprecated") and item.get("deprecated", False))


def expected_metrics(spec: dict, target: str, mode: dict) -> dict[str, Metric]:
    attributes = spec["attributes"]
    expected = {}
    for metric in spec["metrics"]:
        if not active(metric, mode):
            continue
        name = metric["k6_name"] if target == "k6" else metric["name"]
        boundaries = None
        if target != "k6" and metric["instrument"] == "histogram":
            boundaries = (
                tuple(spec["histogram_boundaries_by_unit"].get(metric["unit"], ()))
                or None
            )
            if boundaries and target == "typescript_effect":
                boundaries += (float("inf"),)
        required = {
            key for key in metric.get("required", []) if active(attributes[key], mode)
        }
        optional = {
            key for key in metric.get("optional", []) if active(attributes[key], mode)
        }
        expected[name] = Metric(
            unit=None if target == "k6" else metric["unit"],
            boundaries=boundaries,
            required=frozenset(required),
            optional=frozenset(optional),
        )
    return expected


def describe_difference(label: str, actual: set[str], expected: set[str]) -> list[str]:
    problems = []
    missing = sorted(expected - actual)
    unexpected = sorted(actual - expected)
    if missing:
        problems.append(f"missing {label}: {', '.join(missing)}")
    if unexpected:
        problems.append(f"unexpected {label}: {', '.join(unexpected)}")
    return problems


def compare(actual: dict[str, Metric], expected: dict[str, Metric]) -> list[str]:
    problems = []
    if set(actual) != set(expected):
        problems.extend(describe_difference("metrics", set(actual), set(expected)))
    for name in sorted(set(actual) & set(expected)):
        observed = actual[name]
        wanted = expected[name]
        if observed.unit != wanted.unit:
            problems.append(f"{name}: unit {observed.unit!r}, expected {wanted.unit!r}")
        if observed.boundaries != wanted.boundaries:
            problems.append(
                f"{name}: boundaries {observed.boundaries!r}, "
                f"expected {wanted.boundaries!r}"
            )
        problems.extend(
            f"{name}: {problem}"
            for problem in describe_difference(
                "required attributes", set(observed.required), set(wanted.required)
            )
        )
        problems.extend(
            f"{name}: {problem}"
            for problem in describe_difference(
                "optional attributes", set(observed.optional), set(wanted.optional)
            )
        )
    return problems


def params_for(spec: dict, mode: dict) -> str:
    return json.dumps(
        {
            "params": {
                "histogram_boundaries_by_unit": spec["histogram_boundaries_by_unit"],
                **mode,
            }
        }
    )


def generate(target: str, params: Path, out: Path) -> None:
    out.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env["NO_COLOR"] = "1"
    subprocess.run(
        [
            WEAVER,
            "registry",
            "generate",
            "-r",
            "registry",
            "--v2",
            "--quiet",
            "--params",
            str(params),
            "--templates",
            os.path.relpath(ROOT / "templates", FIXTURE),
            target,
            str(out),
        ],
        cwd=FIXTURE,
        env=env,
        check=True,
        capture_output=True,
        text=True,
    )


def main() -> int:
    spec = json.loads((FIXTURE / "expected.json").read_text())
    failures = []
    checks = 0
    with tempfile.TemporaryDirectory(prefix="weaver-conformance-") as work:
        work_dir = Path(work)
        for mode_name, mode in MODES.items():
            params = work_dir / f"{mode_name}.yaml"
            params.write_text(params_for(spec, mode))
            for target, (template, parser) in TARGETS.items():
                out = work_dir / mode_name / target
                try:
                    generate(template, params, out)
                except subprocess.CalledProcessError as error:
                    failures.append(
                        f"{target} {mode_name}: generation failed:\n"
                        f"{error.stdout}{error.stderr}"
                    )
                    continue
                expected = expected_metrics(spec, target, mode)
                try:
                    actual = parser(out)
                except (KeyError, ValueError, OSError) as error:
                    failures.append(f"{target} {mode_name}: {error}")
                    continue
                problems = compare(actual, expected)
                checks += len(expected)
                if problems:
                    failures.extend(
                        f"{target} {mode_name}: {problem}" for problem in problems
                    )
                else:
                    print(f"PASS {target:16} {mode_name:30} {len(expected)} metrics")
    if failures:
        print("\nFAILURES:", file=sys.stderr)
        for failure in failures:
            print(f"  {failure}", file=sys.stderr)
        return 1
    print(
        f"PASS: {checks} metric checks across {len(TARGETS)} generators "
        f"and {len(MODES)} filter modes"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
