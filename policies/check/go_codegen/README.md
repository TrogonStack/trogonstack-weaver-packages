# Go Codegen Policy Package

Rejects registries that the [Go template package](../../../templates/code/go/README.md)
cannot render, so the problem is reported against the convention instead of as
Go that does not compile.

Stability: Development

## Usage

Run it on its own:

```bash
weaver registry check \
  --v2 \
  -r {your registry} \
  -p 'https://github.com/TrogonStack/trogonstack-weaver-packages.git@trogonstack-weaver-packages@v{version}[policies/check/go_codegen]'
```

Or pass the same `-p` to `weaver registry generate`, which stops before writing
any file when a policy finds a violation.

## Rules

| ID                                                     | Signal    | Fails when                                                                                                                                                                                                                                                                                                |
| ------------------------------------------------------ | --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `go_codegen_invalid_schema_url`                        | Registry  | The manifest declares no `schema_url`, or it does not end in the schema version, such as `https://example.com/schemas/1.0.0`.                                                                                                                                                                             |
| `go_codegen_unsupported_attribute_type`                | Attribute | The type is not a string, int, double, or boolean, an array of one, or an enum.                                                                                                                                                                                                                           |
| `go_codegen_mixed_enum_members`                        | Attribute | The enum's members are not all strings, all numbers, or all booleans, so no single Go type can hold them.                                                                                                                                                                                                 |
| `go_codegen_attribute_without_namespace`               | Attribute | The key has a single segment, so there is no package to put it in.                                                                                                                                                                                                                                        |
| `go_codegen_metric_without_namespace`                  | Metric    | The name has a single segment, so there is no package to put it in.                                                                                                                                                                                                                                       |
| `go_codegen_span_without_namespace`                    | Span      | The type has a single segment, so there is no package to put it in.                                                                                                                                                                                                                                       |
| `go_codegen_span_name_template_map_on_single_template` | Span      | The span has at most one name template and sets `annotations.code_generation.name_templates`.                                                                                                                                                                                                             |
| `go_codegen_invalid_span_name_template_map`            | Span      | `annotations.code_generation.name_templates` is not a map from an ID to a template pattern.                                                                                                                                                                                                               |
| `go_codegen_invalid_span_name_template_id`             | Span      | An ID in the map does not match `^[a-z][a-z0-9]*(_[a-z0-9]+)*$`.                                                                                                                                                                                                                                          |
| `go_codegen_unknown_span_name_template_pattern`        | Span      | An ID in the map points at a pattern that is not one of the span's name templates.                                                                                                                                                                                                                        |
| `go_codegen_shared_span_name_template_pattern`         | Span      | Two IDs in the map point at the same template pattern.                                                                                                                                                                                                                                                    |
| `go_codegen_unnamed_span_name_template`                | Span      | A name template has no ID in the map.                                                                                                                                                                                                                                                                     |
| `go_codegen_span_name_template_id_collision`           | Span      | Without an explicit map, two templates use the same placeholder attributes in the same order, so they derive the same ID for every `vendor_prefixes` value.                                                                                                                                               |
| `go_codegen_event_without_namespace`                   | Event     | The name has a single segment, so there is no package to put it in.                                                                                                                                                                                                                                       |
| `go_codegen_invalid_metric_value_type`                 | Metric    | `annotations.code_generation.metric_value_type` is missing or is not `int` or `double`.                                                                                                                                                                                                                   |
| `go_codegen_invalid_aggregation`                       | Metric    | `annotations.aggregation` is set on a non-histogram, uses anything but `method: explicithistogram` with `parameters.boundaries`, or the boundaries are not a non-empty list of numbers in strictly increasing order. Experimental, see [weaver#844](https://github.com/open-telemetry/weaver/issues/844). |
| `go_codegen_refinement_changes_instrument`             | Metric    | A metric refinement sets a different `code_generation.metric_value_type` or `annotations.aggregation` than the metric it refines.                                                                                                                                                                         |

Every finding is a `violation`. Metric, span, and event findings set `signal_type`
and `signal_name`. The span name template findings also cover span refinements
whose ID differs from the type they refine.

The template checks what depends on its params, such as identifier collisions
after `vendor_prefixes` is applied, at generation time, since a policy cannot
read template params. Name template collisions are reported here only when
they are guaranteed for every parameter value. For example, `run
{myapp.task.id}` and `run {other.id}` derive different IDs by default but both
derive `by_id` when `myapp` is a vendor prefix, so that collision stays in the
generator. Weaver reports malformed templates during registry resolution,
before policies run.

## Tests

Run them with `mise run weaver:test:policies`, or a single case with
`mise run weaver:test:policies -- --test {name}`.
