# TypeScript Template Package

Generates typed attributes, metric instruments, and spans on the vanilla
`@opentelemetry/api` from a Weaver version 2 semantic convention registry. The
generated code does not depend on Effect or on any SDK package.

Stability: Development. Generated code is tested against `@opentelemetry/api`
1.9.1, `@opentelemetry/sdk-metrics` 2.12.0, and `@opentelemetry/sdk-trace` 2.12.0.
The generated module needs
`@opentelemetry/api` `>=1.9.0 <1.10.0`.

Events and entities are skipped. For Effect, see the
[Effect TypeScript metrics and spans](../typescript_effect/README.md) package.

## Generate and use a module

From a checkout of this repository:

```sh
weaver registry generate \
  --v2 \
  -r {your registry} \
  -t templates \
  code/typescript \
  {your app}/src/semconv
```

For a released package, replace `-t templates` with
`-t 'https://github.com/TrogonStack/trogonstack-weaver-packages.git@trogonstack-weaver-packages@v{version}[templates]'`.
The consuming application needs `@opentelemetry/api`. The generated code uses
only erasable TypeScript syntax and `.ts` import specifiers, so Node.js can run
it with type stripping and `tsc` accepts it with `allowImportingTsExtensions`.
Use the [regeneration wrapper](../../../regeneration/README.md) to remove
obsolete generated files after removing conventions.

```ts
import { metrics } from "@opentelemetry/api";
import { MyappTaskState } from "./semconv/attributes.ts";
import {
  getMeter,
  MyappTaskDuration,
  MyappTaskStarted,
} from "./semconv/metrics.ts";

const meter = getMeter(metrics.getMeterProvider());

const started = new MyappTaskStarted(meter);
started.add(1, { taskId: "task-1" });

const duration = new MyappTaskDuration(meter);
duration.record(0.42, { taskId: "task-1", taskState: MyappTaskState.Done });
```

## Output layout

| File            | Content                                                                          |
| --------------- | -------------------------------------------------------------------------------- |
| `schema.ts`     | `SCHEMA_URL`, the schema URL of the registry. Always generated.                  |
| `attributes.ts` | One constant and one type per attribute. Generated when attributes are rendered. |
| `metrics.ts`    | `getMeter`, and a class per metric. Generated when the registry holds a metric.  |
| `spans.ts`      | `getTracer` and typed span starters when spans remain after filtering.           |

The modules keep the dependencies one way. `metrics.ts` imports the
attribute types from `attributes.ts` with `import type`, so code that only
names an attribute does not load the OpenTelemetry API. `schema.ts` holds one
constant, so a tool that only needs the schema URL can import it alone. An
empty registry produces only `schema.ts`, and a registry without metrics
produces no `metrics.ts`.

Every top-level statement in the generated modules is free of side effects, so a
bundler drops each class, function, and constant that the application does not
import. The test suite holds that line for esbuild, which is stricter about it
than Rollup. The classes use no static fields or static blocks, because a
compiler that targets a release before ES2022 turns them into top-level
statements. `tsc` does the same with `#private` fields, so build for ES2022 or
later to keep the classes removable.

Each name starts with the registry name in PascalCase after the first vendor
prefix in `vendor_prefixes` is removed. For example, `myapp.task.id` becomes
`MyappTaskId`, and with `vendor_prefixes: [myapp]` it becomes `TaskId`.

## Generated API

### Attributes

Each attribute becomes a read-only object and a type of the same name. The type is
the value type of the attribute, a literal union for an enum, or `readonly T[]`
for an array. The object carries `KEY`, the wire name, and one member per enum
value:

```ts
export const AuthMethod = {
  KEY: "auth.method",
  Password: "password",
  Token: "token",
} as const;

export type AuthMethod = "password" | "token";
```

Supported types are `string`, `int`, `double`, `boolean`, their array forms, and
enums with string, integer, double, or boolean members. Attributes of type
`template` or `any` fail generation, because they have no fixed value type.

An attribute imported from a dependency registry is inlined as a type and has
no constant, because this package does not know where the dependency lives.
Enums from a dependency become literal unions.

### Spans

Call `getTracer(provider)` to bind a tracer to the registry schema and
instrumentation scope. Start a span with the generated function and end it in
`finally`. The [worker registry](tests/spans/registry/model.yaml) defines
`worker.task.run` and its `worker.task.retry` refinement.

```ts
import * as api from "@opentelemetry/api";
import { WorkerTaskState } from "./semconv/attributes.ts";
import { getTracer, startWorkerTaskRunSpanByState } from "./semconv/spans.ts";

const tracer = getTracer(api.trace.getTracerProvider());
const span = startWorkerTaskRunSpanByState(tracer, {
  taskState: WorkerTaskState.Queued,
  taskId: "task-1",
});
try {
  await api.context.with(span.context, runTask);
  span.setAttributes({ taskAttempt: 1 });
} catch (error) {
  span.setStatus({ code: api.SpanStatusCode.ERROR });
  throw error;
} finally {
  span.end();
}
```

The starter uses the active context unless you pass a parent context as the
last argument. Starting a span does not activate it. Pass `span.context` to
child starters or use `api.context.with` with an installed context manager.
The handle also exposes `spanContext()`, `isRecording()`, and
`addLink(spanContext)`.

The sampler sees the registry kind and all supplied attributes at start.
Required and sampling-relevant fields are start-only. A span with other
fields exposes `setAttributes` for those fields. Imported enums accept
matching literal values, including upstream constants. Each refinement has
its own starter and enforces its additional requirements.

Every entry in `name.templates` requires an explicit lower snake case ID in
`annotations.code_generation.name_templates`, even for a single template.
Map each ID to the exact pattern.

```yaml
name:
  templates:
    - "run {worker.task.state}"
    - run
annotations:
  code_generation:
    name_templates:
      by_state: "run {worker.task.state}"
      fallback: run
```

`startWorkerTaskRunSpanByState` records `run queued` in the example.
`startWorkerTaskRunSpanFallback` always records `run`. Each function requires
all placeholders in its pattern plus the span's required attributes.
Callers choose the pattern explicitly. A span without templates uses its
registry type as the name.

Generation fails on missing, duplicate, unknown, or invalid mappings.
Filtering can remove a template but cannot rename a surviving function.
If filtering removes every template of a retained span, generation fails.

Use the span context to correlate named log events.

### Metrics

`getMeter` returns the `Meter` that creates the instruments. It calls the
`getMeter` of the provider with `instrumentation_name`, the optional
`instrumentation_version`, and the registry schema URL. The provider argument
defaults to the global meter provider. `Meter` is an OpenTelemetry meter with a
type-only brand, so an instrument does not accept a meter of another scope.

Each metric becomes a `METRIC_` constant that holds the name it records under,
and a class that records it. The constant is a separate export, so code that
needs only the name, such as an SDK view, does not bundle the class. A histogram
has `record(value, attributes, context?)`. A counter and an up-down counter have
`add(value, attributes, context?)`. A gauge has `record(value, attributes, context?)`.

```ts
export const METRIC_AUTH_ATTEMPTS = "auth.attempts";

export class AuthAttempts {
  constructor(meter: Meter);
  add(
    value: number,
    attributes: AuthAttemptsAttributes,
    context?: Context,
  ): void;
}
```

Each metric has its own attribute type. A required attribute is a required
property, and any other attribute is an optional property, which also accepts
`undefined`. A metric without a required attribute defaults the argument to
`{}`, so `queueDepth.record(3)` is valid. Attributes are copied into a plain
object, including array values, so later changes by the caller do not reach the
SDK.

The optional final argument is an OpenTelemetry `Context`. It passes unchanged
to the SDK. Without it, the SDK uses the active context. A metric without
attributes accepts only `undefined` in the attribute position, so
`queueDepth.record(3, undefined, context)` supplies an explicit context without
adding undeclared attributes. Required attributes remain required when a
context is supplied.

Every metric except a histogram also gets an observable form: a class named
like the metric with an `Observable` suffix. Its constructor takes the `Meter`
and a callback that receives an `observe` function. The callback may be asynchronous.
`stop()` removes the callback from the SDK.

```ts
const depth = new MyappQueueDepthObservable(meter, (observe) => {
  observe(queue.length);
});
depth.stop();
```

A metric refinement gets its own class and attribute type, and it records into
the instrument of its base metric. Both classes therefore write one time
series, and the refinement only narrows the attributes. A refinement must keep
the value type and the aggregation of its base.

`metric_value_type` is optional in the registry. When it is set, the generator
passes `valueType` to the instrument. When it is unset, the SDK default applies.
The generator does not check that an `int` metric receives an integer, and it
does not reject a negative counter value. The OpenTelemetry SDK does both.

### Histogram boundaries

A histogram with the `annotations.aggregation` annotation passes its boundaries
to the instrument as `advice.explicitBucketBoundaries`:

```yaml
annotations:
  aggregation:
    method: explicithistogram
    parameters:
      boundaries: [0.1, 1, 10]
```

Boundaries must be a non-empty list of finite numbers in strictly increasing order.
The annotation is valid only on a histogram, and `method` and `parameters` are
the only fields it accepts. A histogram without the annotation takes the
boundaries that `histogram_boundaries_by_unit` lists for its unit. A unit
missing from that map leaves the SDK default.

## Parameters

Set parameters with `--param key=value` or with `--params {file}`.

| Parameter                      | Default             | Purpose                                                                                     |
| ------------------------------ | ------------------- | ------------------------------------------------------------------------------------------- |
| `instrumentation_name`         | `generated-semconv` | Scope name for meters and tracers. Must be a nonempty string.                               |
| `instrumentation_version`      | `""`                | Instrumentation scope version. An empty value passes no version.                            |
| `header_source`                | `""`                | Names what the code was generated from, in a `// Source:` header line. Omitted when empty.  |
| `regenerate_command`           | `""`                | The command that refreshes the code, in a `// Regenerate:` header line. Omitted when empty. |
| `vendor_prefixes`              | `[]`                | Leading name segments that are a vendor and not a namespace.                                |
| `exclude_deprecated`           | `false`             | Leaves out deprecated attributes, metrics, and spans.                                       |
| `stable_only`                  | `false`             | Renders only stable attributes, metrics, and spans.                                         |
| `histogram_boundaries_by_unit` | boundaries for `s`  | Maps a unit to default boundaries for histograms without the aggregation annotation.        |

The default boundaries for `s` are the ones the OpenTelemetry semantic
conventions advise for a duration histogram in seconds. Set
`histogram_boundaries_by_unit` to `{}` to leave every histogram on the SDK
default.

## Generation errors

Generation fails with a message that names the convention, and it never emits
code that does not compile. The failures are:

- an `instrumentation_name`, `instrumentation_version`, or `vendor_prefixes`
  value of the wrong type
- a registry schema URL that does not name a version
- an unsupported attribute type or instrument, or an unusable `metric_value_type`
- two attributes, metrics, or spans that render to one name, one object field, or one
  identifier, and a name that clashes with a generated name such as `Meter`
- an attribute key that is `__proto__` or a field of `Object.prototype`
- an enum with colliding members, members that cannot be identifiers, mixed
  value types, or no members left after filtering
- a required attribute that filtering removed
- a span name template that refers to an undeclared attribute
- an invalid aggregation annotation, or a refinement whose value type or
  aggregation differs from its base

## Tests

Each directory under `tests/` holds a registry, optional `params.yaml`, and the
expected output, or an `expected-error.txt` for a failing case. `mise run
weaver:test:update` regenerates the expected files.

`mise run weaver:test:typescript` installs the locked dependencies from
`buildscripts/typescript/` in a temporary directory. It type-checks every
expected module with strict compiler options, including the `@ts-expect-error`
lines that prove the types reject wrong input. It then runs each
`consumer.test.ts` with `node --test` with an in-memory metric reader or span exporter. The
tests assert the names, units, scope, schema URL, attributes, boundaries, and
observable callbacks that the SDK exports. Span tests also check sampling, parent
context, links, status, and naming.
