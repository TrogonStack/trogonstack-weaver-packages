# TrogonStack Weaver Packages

**Reusable template and policy packages for
[OpenTelemetry Weaver](https://github.com/open-telemetry/weaver).** Each package
is versioned and released from this repository, ready to be referenced by tag.

**The packages turn a semantic convention registry into code and keep that
registry fit for generation.** Templates generate typed telemetry helpers, such
as typed attributes, metrics, and spans for Go, Rust, TypeScript, and Effect,
plus metrics for Python and k6.
Policies run during `weaver registry check` and reject conventions a template
cannot render, before any code is written.

**Telemetry written against hand-typed string keys drifts from the conventions
it is meant to follow.** Generating it from the registry makes the conventions
the single source of truth, and sharing the templates means every repository
gets the same generated shape instead of maintaining its own copy. The layout
and test harness follow
[opentelemetry-weaver-packages](https://github.com/open-telemetry/opentelemetry-weaver-packages),
so a package from either repository is consumed the same way.

**These packages are for teams that define their own semantic conventions and
instrument services with OpenTelemetry.** They suit platform and observability
engineers who own a registry, and service developers who want compile-time
checked telemetry instead of stringly typed calls.

## Packages

Templates live under [`templates`](templates) and policies under
[`policies`](policies). Each package directory has a README describing what it
does and the params it accepts.

- [Go code generation](templates/code/go/README.md)
- [Python metrics](templates/code/python/README.md)
- [Rust code generation](templates/code/rust/README.md)
- [TypeScript metrics and spans](templates/code/typescript/README.md)
- [Effect TypeScript metrics and spans](templates/code/typescript_effect/README.md)
- [Native k6 metrics](templates/code/k6/README.md)

### Why the generators omit span events

No generator exposes span event methods. OpenTelemetry is
[phasing out the span event API](https://opentelemetry.io/blog/2026/deprecating-span-events/)
so instrumentation can use one API for events. The Go and Rust generators
emit registry events as named log records. Pass the active span context to
the emitter to correlate the record with its trace. Set the span status
separately when the operation fails.

See the migration examples for [Go](templates/code/go/README.md#migrating-from-span-events)
and [Rust](templates/code/rust/README.md#migrating-from-span-events).

## Using a package

Weaver accepts a Git repository as a template or policy location, in the form
`{url}.git@{ref}[{path}]`. Pin the policy and templates to the same release.
Replace `{version}` with a version number such as `0.5.0`.

```bash
weaver registry generate \
  --v2 \
  -r {your registry} \
  -p 'https://github.com/TrogonStack/trogonstack-weaver-packages.git@trogonstack-weaver-packages@v{version}[policies/check/go_codegen]' \
  -t 'https://github.com/TrogonStack/trogonstack-weaver-packages.git@trogonstack-weaver-packages@v{version}[templates]' \
  --param import_path=example.com/myservice/internal/semconv \
  code/go \
  internal/semconv
```

The `-t` path is the `templates` directory and the positional `code/go` selects
the package inside it. Package params can be set with `--param key=value` or a
YAML file passed to `--params`. Each package README lists its params.

For repeated runs, use the [regeneration wrapper](regeneration/README.md).
It removes obsolete generated files and preserves the previous output if
generation fails.

The short tag `v0.5.0` still works for that release. Use
`trogonstack-weaver-packages@v{version}` for new references.

Releases and their tags are listed on the
[releases page](https://github.com/TrogonStack/trogonstack-weaver-packages/releases).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).
