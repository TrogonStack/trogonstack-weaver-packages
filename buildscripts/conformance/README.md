# Cross-language conformance

Run `mise run weaver:test:conformance` to generate code from the same
[synthetic registry](registry/model.yaml) with Go, Rust, Python, TypeScript,
Effect TypeScript and k6. The check compares the generated source with
[`expected.json`](expected.json).

Each run checks the default output, `stable_only`,
`exclude_deprecated`, and both together. A mode fails when a metric is missing
or unexpected, or when a metric's name, unit, explicit histogram boundaries,
required attributes, or optional attributes differ from the common registry.

The comparison reads the synchronous recording APIs. The separate language
tasks compile and run their own consumer fixtures. Effect adds an `Infinity`
boundary for overflow after the finite boundaries specified in the fixture.

## Native k6 exceptions

- The check uses the native metric names from `annotations.k6.name`.
- Native k6 does not transport units. The check does not compare units for k6.
- Native Trend cannot preserve histogram buckets. The common registry gives
  `conformance.duration` no aggregation annotation, and the other generators
  receive explicit boundaries through `histogram_boundaries_by_unit`. k6 has no
  boundary check.
- The common registry uses counter, gauge, and histogram instruments only, so
  k6 never sees its unsupported up-down counter.

## Maintaining the fixture

Keep `registry/model.yaml` and `expected.json` in sync when changing the
contract. The checker derives the expected metrics and attributes for each
mode from the stability and deprecation fields in `expected.json`. When a
template changes the generated syntax, update its parser and verify that a
deliberate change to a unit or required attribute still fails.
