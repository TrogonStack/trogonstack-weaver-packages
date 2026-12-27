# Rust Template Package

Generates typed attributes, metric instruments, span starters, event emitters,
and entity values from a semantic convention registry using OpenTelemetry Rust.

Stability: Development. Generated code targets the `opentelemetry` 0.33.0
API. Generated spans use async closures, available since Rust 1.85.
The application configures the providers and passes generated handles to
libraries. The generated code uses the OpenTelemetry API and requires no SDK.

## Generate and use a module

From a checkout of this repository:

```sh
weaver registry generate \
  --v2 \
  -r {your registry} \
  -t templates \
  code/rust \
  {your crate}/src/semconv
```

For a released package, replace `-t templates` with
`-t 'https://github.com/TrogonStack/trogonstack-weaver-packages.git@trogonstack-weaver-packages@v{version}[templates]'`.
Declare `mod semconv;` in the consuming crate and add its dependencies:

```toml
[dependencies]
opentelemetry = "0.33.0"
smallvec = { version = "=1.16.2", features = ["const_generics"] }
```

Run `cargo fmt` after generation. Weaver writes only the files it produces, so
files for removed conventions stay behind unless the output is replaced. Use
the [safe regeneration wrapper](../../../regeneration/README.md) with a
dedicated generated directory to stage a complete generation, remove obsolete
generated files, preserve unrelated files, and keep the previous output when
generation fails. Keep the consuming crate's files outside that directory.

## Generated API

The root `mod.rs` carries `SCHEMA_URL` and declares the generated modules. The
layout mirrors the `opentelemetry-semantic-conventions` crate: one flat module
per signal, holding every namespace. Each generated type and function name
starts with its namespace, the first dotted segment of the registry name;
`vendor_prefixes` removes a leading vendor segment before choosing that
namespace. For example, `myapp.task.id` becomes `attribute::MyappTaskId`,
and the `myapp.task.run` span starter becomes `trace::start_myapp_task_run`.

| Module      | API                                                                                            |
| ----------- | ---------------------------------------------------------------------------------------------- |
| `attribute` | Attribute newtypes and enum variants, `KEY` and conversions into `KeyValue` or log `AnyValue`. |
| `options`   | Typed instrumentation options containing scope configuration.                                  |
| `scope`     | Scope attributes configuration; package identity is fixed.                                     |
| `meter`     | Schema-aware `Meter` built from a meter provider.                                              |
| `tracer`    | Schema-aware `Tracer<T>` built from a tracer provider.                                         |
| `logger`    | Schema-aware `Logger<L>` built from a logger provider.                                         |
| `metric`    | Synchronous instruments and observable counters, up-down counters, and gauges.                 |
| `trace`     | Span starters, typed names, start attributes, and attributes allowed after starting.           |
| `event`     | Typed log event emitters and options for attributes, severity, and timestamp.                  |
| `resource`  | Typed entity values with borrowed and consuming attribute iterators.                           |

Handle modules are emitted when the registry includes their corresponding
signals. Their `new(provider, options)` constructor takes the exact
`options::InstrumentationOptions` type, with metadata nested under `scope`:

```rust
let options = semconv::options::InstrumentationOptions {
    scope: semconv::scope::Scope {
        attributes: vec![opentelemetry::KeyValue::new("scope.kind", "worker")],
    },
};
let tracer = semconv::tracer::Tracer::new(&provider, options);
```

Use `InstrumentationOptions::default()` when no scope attributes are needed.

The generated meter, tracer and logger bind the registry's instrumentation
scope to the typed instruments, span starters and emitters. For example,
an invoice emitter requires the generated logger and a `BillingInvoiceId`.
Passing a raw logger or a `BillingCurrency` in place of the ID fails to
compile, even though both attribute types wrap strings.

Every generated struct and enum declares its representation. Wrappers
with one data field use `#[repr(transparent)]` to keep the layout of that
field. A `Logger<L>` stores just `L`. Aggregates with several data fields,
marker types and multi-variant enums use `#[repr(Rust)]` so Rust can choose
their layout. Preparing attributes and recording telemetry still have
their usual costs.

### Choose which signals other crates can record

**Migration.** Generate into the crate that records the signal. Event
emitters, span starters, metric instruments and their signal-specific types
now default to `pub(crate)`. A binary, example or integration test is a
separate crate even when it shares the library's Cargo package.

An application can still inject the library's `Logger`, `Tracer` and
`Meter`. Expose these types and `InstrumentationOptions` through a public
module or re-exports. Build private instruments inside the library from
the injected meter. Attributes, entities and provider setup types retain
their public visibility.

For a signal that is intentionally part of the public API, list its exact
registry identifier in the file passed to `--params`. For example, the
[visibility fixture](tests/visibility/params.yaml) exports these signals.

```yaml
params:
  vendor_prefixes: [acme]
  public_events: [acme.worker.tick]
  public_spans: [acme.probe.run]
  public_metrics: [acme.worker.count]
```

Use the full event name, span type, metric name or refinement ID before
removing vendor prefixes. Each entry exposes its associated options and
types, including observable instruments where supported. A base signal
and its refinements have separate entries. The containing module must
also be reachable from outside the crate. Wildcards, unknown IDs and
signals removed by generation filters fail generation.

### Supply the instruments at startup

Build each provider once in the application and pass the generated handles
into library constructors. The generated code never reads
OpenTelemetry globals. The constructors accept unsized providers, including
`&dyn MeterProvider`.

**Migration.** Replace `Logger::default()`, `Tracer::default()` and
`Meter::default()` with `new(&provider, options)` in application setup.
Use `Logger<L>` and `Tracer<T>` in type signatures with the corresponding
OpenTelemetry API trait bounds. Start spans through their typed starters.
Build metrics with `new(&meter)` and observables with `new(&meter, callback)`.
None of these types implements `Default`.

To disable logging in a test, explicitly choose the API's no-op provider
and pass the resulting handle to the same [worker constructor](#events).

```rust
use semconv::{logger::Logger, options::InstrumentationOptions};

let provider = opentelemetry::logs::NoopLoggerProvider::new();
let logger = Logger::new(&provider, InstrumentationOptions::default());
let worker = Worker::new(logger);
```

The [invoice operation](tests/params/tests/operation.rs) shows explicit
providers for all signals, including the no-op case.

The instrumentation identity is fixed during generation. Set
`instrumentation_name` and `instrumentation_version` in the Weaver params to
choose its name and version. The name defaults to `generated-semconv`; an empty
version omits SDK version metadata. The registry supplies the schema URL.
Runtime options cannot override these values.

Configured scope attributes move into OpenTelemetry without rebuilding their
storage. The shared scope and options modules are emitted when a handle is
needed.
Attribute keys, metric names, and event names retain their full registry names.

### Typed attributes

An attribute such as `myapp.task.id` becomes
`attribute::MyappTaskId::from("task-1")`. Convert the attribute into an OpenTelemetry `KeyValue` with
`KeyValue::from(attribute)` or `attribute.into()`. String attributes implement
`From<String>`, `From<&'static str>`, and `From<opentelemetry::StringValue>`.
Static strings retain their static storage. Own a dynamic borrowed string
explicitly, such as `MyappTaskId::from(text.to_owned())`. Scalar and array attributes
implement `From` for their backing types; string arrays accept `Vec<String>`
and native `Vec<opentelemetry::StringValue>`. Native storage moves into the SDK
without rebuilding the vector. Use `MyappTaskId::from(value)` or `value.into()` when
the attribute type is known. Enums expose named variants,
such as `attribute::MyappTaskState::Running`, rather than arbitrary constructors.

Supported backing types are `StringValue`, `i64`, `f64`, `bool`, and their `Vec`
forms. Enums can have string, integer, fractional, or boolean values.
String attributes implement `AsRef<str>`; arrays expose their borrowed slices
through `AsRef<[T]>`. Attributes implement `Display`
without building a temporary `KeyValue`; arrays follow OpenTelemetry's array
formatting. Boolean, integer, floating-point and enum attributes are `Copy`.
Deprecation metadata becomes Rust deprecation annotations.

Attributes also convert directly into `opentelemetry::logs::AnyValue` through
`From`. Generated event emitters pass the attribute type's `KEY` and the typed attribute to
the SDK log record.

### Metrics

Each metric becomes a typed instrument with a `new(&meter)` constructor and
an `add` or `record` method. Required attributes are typed arguments. Other
attributes are variants of the metric's `Attr` enum, such as `metric::MyappTaskDurationAttr`, passed as an iterator.
Observable constructors register a callback whose typed observer has the same
required arguments and optional attribute contract.

Recording required attributes uses a stack array. Optional attributes use an
inline buffer sized for the required attributes and the lesser of the declared
optional attributes or eight. Larger inputs spill to the heap; duplicate
attributes retain their order. This avoids generated buffer allocations for
ordinary attribute sets while preserving iterator input. Attribute values and
the SDK may still require ownership or aggregation allocations.

Set `annotations.code_generation.metric_value_type` to `int` or `double`.
Rust's integer counters and histograms use `u64`; integer up-down counters and
gauges use `i64`. Double instruments use `f64`. Constructors follow the Rust
API and return instruments directly. Observable callbacks return `()`.

Histograms accept `annotations.aggregation` with `method: explicithistogram`
and `parameters.boundaries`. Boundaries must be a nonempty, strictly increasing
list of numbers. Without explicit aggregation, `histogram_boundaries_by_unit`
provides unit-specific boundaries; units absent from that map use SDK defaults.

### Spans

A span starter takes a parent `&Context` or a `tracer::SpanStart`, a generated
tracer, required typed attributes, and optional start attributes. A span with `name.templates` is
named from the first template whose attributes the starter received, each set,
not empty, and, for an enum, not `_OTHER`. A placeholder may name a required or
an optional attribute. A template without placeholders ends the list and is the
fallback; without one, the fallback is the span's registry type. A placeholder
for an attribute the span does not declare fails generation, and Weaver rejects
a template it cannot parse. A template whose attribute `stable_only` or
`exclude_deprecated` leaves out is dropped. The starter doc comment quotes the
templates, and the name is set once, when the span starts.

Each span has one starter, `start_<name>`. A span with one template takes no
name argument. A span with more than one template takes a
`name: <Name>Name` argument before its required attributes. That enum has one
variant for each template that the package keeps, and the variant chooses the
template that names the span first. A variant holds, as named fields, the placeholder attributes of its
template that the span does not require. A variant for a template without such
attributes is a unit variant. With the templates above, the span
`myapp.task.run` gets this enum:

```rust
pub enum MyappTaskRunName {
    /// `run {myapp.task.id}`
    ByTaskId { myapp_task_id: attribute::MyappTaskId },
    /// `run {myapp.task.state}`
    ByState,
}
```

The state is a required attribute, so `ByState` holds no field and the starter
takes the state as a parameter. A named-field variant without its field does
not compile, and the starter of one span does not accept the name enum of
another span. A call site that has an optional value chooses the variant with
`match` or `if let` and makes one call:

```rust
let name = match task_id {
    Some(task_id) => trace::MyappTaskRunName::ByTaskId { myapp_task_id: task_id },
    None => trace::MyappTaskRunName::ByState,
};
let span = trace::start_myapp_task_run(&context, &tracer, name, state, []);
```

The enum exists whenever the span declares more than one template, also when
`stable_only` or `exclude_deprecated` leaves only one of them.

A span with optional attributes has one start attribute enum,
`<Name>StartAttr`, such as `trace::MyappTaskRunStartAttr`. The starter takes
`options` only when the span has optional attributes. A start attribute can
give the same attribute as a field of the chosen variant. The value in the
variant wins, and the starter drops the matching start attribute, so the span
records the key once.

The starter names the span from the template of the variant first. If a value
of that template is empty, `_OTHER`, or an empty array, the name falls back
through the other templates of the span, in their declared order, and then to
the fallback. A start attribute can fill a later template. For example,
`ByState` with the state `_OTHER` and the start attribute
`MyappTaskRunStartAttr::TaskId(attribute::MyappTaskId::from("task_0001"))`
names the span `run task_0001`.

Each template needs an ID, which becomes the variant name in PascalCase. Weaver
gives a template no ID of its own
([open-telemetry/weaver#1916](https://github.com/open-telemetry/weaver/issues/1916)),
so the package derives one. A template with placeholders gets `by_` and the
short names of its distinct placeholder attributes, in order of first use, in
lower snake case and joined with `_and_`. A template without placeholders gets
`fallback`. The package derives the IDs before `stable_only` or
`exclude_deprecated` drops a template, so the variant names do not change with
those parameters. For example:

| Template                                         | Derived ID                   | Variant                 |
| ------------------------------------------------ | ---------------------------- | ----------------------- |
| `run {myapp.task.id}`                            | `by_task_id`                 | `ByTaskId`              |
| `dispatch {worker.host.name}:{worker.host.port}` | `by_host_name_and_host_port` | `ByHostNameAndHostPort` |
| `retry`                                          | `fallback`                   | `Fallback`              |

Two templates that use the same attributes derive the same ID, and generation
fails. Set `annotations.code_generation.name_templates` on that span. It is a
map from an ID to the exact pattern of one template, and it replaces the
derived IDs for every template of the span:

```yaml
name:
  templates:
    - "run {myapp.task.id}"
    - "run {myapp.task.state}"
annotations:
  code_generation:
    name_templates:
      by_task_id: "run {myapp.task.id}"
      by_state: "run {myapp.task.state}"
```

The map names a template by its pattern, not by its position, so a change to
the order of the templates keeps every variant name. Use the map also to keep
a variant name when you rename an attribute. Change the pattern in the map to
the new template, and keep its ID.

A span without `name.templates` takes a typed `Name`, since `name.note` is
prose. Construct it with `From` for a static string, owned `String`, or
`Cow<'static, str>`. An empty name borrows the span's registry type; static
names stay borrowed and owned names move into the span.

All starter attributes are present before sampling. Sampling-relevant
attributes appear only in the start attribute enum. The separate late attribute
enum is accepted by `set_attributes`. The wrapper exposes `end`,
`end_with_timestamp`, `set_status`, `span_context`, and `is_recording`.
The `add_link` method accepts only declared late attributes.
A span with no late attributes takes none. `update_name` is emitted
for spans with a typed `Name` and is absent when the name is derived from
templates. The generated tracer and span wrappers retain the provider's
concrete types. In type signatures, supply the span type parameter, for
example `trace::MyappTaskRun<T::Span>` for a tracer `T`. Reading
`trace::MyappTaskRun::NAME` requires no tracer.

A span named from templates collects its start attributes into a `Vec`, which
the span builder takes without copying, and reads the template values from it.
A template that matches writes into a `String` preallocated from known literal
and string lengths plus space for other values, so it allocates once. A literal
fallback is borrowed. Other spans use a stack array for required attributes and
chain the optional iterator.

#### Running an async operation

Pass the same parent used to start the span to `in_scope`. It consumes the
span and returns a future that activates its OpenTelemetry context on each
poll. The closure borrows a typed handle for recording the result after an
await. This example uses the [spans fixture](tests/spans/tests/lifetime.rs).

```rust
let parent = opentelemetry::Context::current();
let span = trace::start_myapp_task_run(
    &parent,
    &tracer,
    trace::MyappTaskRunName::ByState,
    attribute::MyappTaskState::Queued,
    [],
);
span.in_scope(&parent, async |active| {
    let id = run_task().await;
    active.set_attributes([trace::MyappTaskRunAttr::TaskId(id)]);
    active.set_status(opentelemetry::trace::Status::Ok);
}).await;
```

The active handle accepts only that span's late attributes and exposes
`set_status`. Completing or dropping the future ends the
span even if another task retains a context clone. For related tasks, capture
the current context before spawning with
`opentelemetry::context::FutureExt::with_current_context`. See the
[invoice operation](tests/params/tests/operation.rs) for log correlation.

For manual ownership, `into_context` transfers the span to an OpenTelemetry
`Context`. Its `SpanRef` then governs updates and completion. Both paths use
OpenTelemetry's type erasure and synchronization when placing a span in a
context.

#### Sampling links and replaying spans

Use `tracer::SpanStart` in place of the parent argument when the sampler needs
to see message links or the start time comes from a recording.

```rust
let start = tracer::SpanStart::new(&parent)
    .with_link(message_context)
    .with_start_time(recorded_start);
let mut span = trace::start_myapp_name_static(start, &tracer, "replay".into());
span.end_with_timestamp(recorded_end);
```

Each `with_link` adds a `SpanContext` without attributes. Invalid contexts
are filtered before sampling. A later `add_link` cannot affect an earlier
sampling decision. The [consumer test](tests/spans/tests/start.rs) checks
the sampler inputs and both exported timestamps.

#### Migrating from span events

OpenTelemetry is phasing out the span event API. Generated spans do not
support `add_event`, `add_event_with_timestamp`, or `record_error`. The active
handle in `in_scope` also omits `record_error`.

[OpenTelemetry recommends named log events](https://opentelemetry.io/blog/2026/deprecating-span-events/)
for new instrumentation. Declare the event in your registry and call its
[generated emitter](#events) with the span's context. Inside `in_scope`, pass
`&Context::current()` to correlate the log with the active span. Use the
emitter's timestamp option to preserve an explicit event time.

For an exception, emit a registered exception event through your logger.
If the operation failed, also call `set_status` with
`opentelemetry::trace::Status::error("operation failed")`. Logging an
exception alone does not change the span status.

### Events

Emitters produce log records with the event name and no body. Required
attributes are typed parameters. Options accept declared attributes, severity,
and timestamp. Event severity defaults to Info. The emitter sets the observed
timestamp and copies a valid trace context from the supplied `Context`.

Define diagnostics as registry events, including those used only during an
investigation. The application builds a typed logger from its OpenTelemetry
provider and passes it to the worker.

```rust
use semconv::{logger::Logger, options::InstrumentationOptions};

let logger = Logger::new(&provider, InstrumentationOptions::default());
let worker = Worker::new(logger);
```

The worker supplies the severity of the event.

```rust
use opentelemetry::{logs::Severity, Context};
use semconv::{attribute::BillingInvoiceId, event, logger::Logger};

pub struct Worker<L: opentelemetry::logs::Logger> {
    logger: Logger<L>,
}

impl<L: opentelemetry::logs::Logger> Worker<L> {
    pub fn new(logger: Logger<L>) -> Self {
        Self { logger }
    }

    fn delivery_delayed(&self, invoice: BillingInvoiceId) {
        event::emit_billing_invoice_delivery_delayed(
            &Context::current(),
            &self.logger,
            invoice,
            [event::BillingInvoiceDeliveryDelayedOption::Severity(Severity::Debug)],
        );
    }
}
```

The emitter calls the underlying OpenTelemetry logger's `event_enabled`
with the severity and registered name before creating a record. The
[invoice operation](tests/params/tests/operation.rs) sends both Info and
Debug events to the SDK exporter. An OpenTelemetry Collector can select
which records to forward. The generated logger has no threshold setting.
An `opt_in` requirement in the registry documents intent and sets no filter.

The last severity and timestamp options win. Declared attribute options remain
typed until the enabled check succeeds, so disabled events avoid attribute
conversion and context attachment. Optional attributes use inline storage for
the lesser of the declared optional attributes or eight, with heap overflow
for larger inputs. Enabled emitters add required attributes and then optional
attributes directly to the record, preserving duplicates and their order.

### Entities

Entity constructors take required identity attributes before required
description attributes, followed by optional attributes. Required attributes
remain typed fields, and optional attributes remain variants of the entity's
attribute enum. Optional storage uses a bounded inline buffer and supports
heap overflow when the caller supplies more values.

`attributes()` borrows the entity and clones values as needed to yield owned
`KeyValue` items. `into_attributes()` consumes the entity and moves its fields
and options into the iterator. Neither builds an intermediate attribute vector.
`Default` is available only when the entity has no required attributes.

**Migration.** The generated module no longer implements conversion into
`opentelemetry_sdk::Resource`. Replace `Resource::from(entity)` and
`entity.into()` in application startup with the following to preserve the
registry schema URL and the previous behavior without default detectors.

```rust
let resource = opentelemetry_sdk::Resource::builder_empty()
    .with_schema_url(entity.into_attributes(), semconv::SCHEMA_URL)
    .build();
```

Use `Resource::builder()` if the application also needs the SDK's default
detectors. Only the application or a test needs the SDK dependency.

### Refinements and dependencies

Metric, span, and entity refinements receive separate APIs and are emitted only
when their base convention is emitted. Metric refinements retain their base
instrument's name, description, unit, value type, and boundaries. Event
refinements follow Weaver's resolved event name, which is the refinement id.

Imported attributes use their plain Rust backing type by default. Set
`imported_crate_paths` to use types from a separately generated dependency:

```yaml
params:
  imported_crate_paths:
    error: upstream
```

That mapping refers to `upstream::attribute` in the consuming crate, so
`error.type` becomes `upstream::attribute::ErrorType`. Both
registries must use compatible namespace and vendor-prefix settings.
Plain imported strings use `opentelemetry::StringValue`, and string arrays use
`Vec<opentelemetry::StringValue>`, preserving their SDK storage. Convert a static
string with `.into()` or `StringValue::from` at the call site.

### Signal metadata

Signal types carry their registry name as an associated constant, usable in
`const` contexts. The generated code reads these constants, so each name
appears once. Metric units and descriptions are not exposed; they reach the SDK
when the instrument is built and appear on the exported metric.

| Type                                | Constants                                 |
| ----------------------------------- | ----------------------------------------- |
| `metric::MyappTaskDuration`         | `NAME`                                    |
| `metric::MyappQueueDepthObservable` | `NAME`, defined as the synchronous type's |
| `trace::MyappTaskRun`               | `NAME`, the span type                     |
| `event::MyappTaskFinished`          | `NAME`, the event name                    |
| `resource::MyappHost`               | `NAME`, the entity type                   |

Refinements report the type they refine. Each event has a unit struct that
holds its `NAME`; emitting still goes through its `emit_` function.

```rust
const DURATION: &str = metric::MyappTaskDuration::NAME;
```

## Parameters

| Parameter                      | Default                     | Purpose                                                                   |
| ------------------------------ | --------------------------- | ------------------------------------------------------------------------- |
| `instrumentation_name`         | `generated-semconv`         | Name baked into every generated instrumentation scope.                    |
| `instrumentation_version`      | `""`                        | Version baked into generated scopes; empty omits SDK version metadata.    |
| `vendor_prefixes`              | `[]`                        | Leading vendor segments removed when deriving namespaces and identifiers. |
| `public_events`                | `[]`                        | Event names or refinement IDs callable from other crates.                 |
| `public_spans`                 | `[]`                        | Span types or refinement IDs callable from other crates.                  |
| `public_metrics`               | `[]`                        | Metric names or refinement IDs usable from other crates.                  |
| `exclude_deprecated`           | `false`                     | Exclude deprecated conventions and enum members.                          |
| `stable_only`                  | `false`                     | Include only stable conventions and enum members.                         |
| `imported_crate_paths`         | `{}`                        | Namespace to Rust path for a separately generated dependency.             |
| `histogram_boundaries_by_unit` | Duration boundaries for `s` | Default histogram boundaries by unit; `{}` disables them.                 |
| `header_source`                | `""`                        | Source description in the generated header.                               |
| `module_description`           | `""`                        | Additional root module documentation.                                     |
| `regenerate_command`           | `""`                        | Regeneration instruction in the generated header.                         |

## Generation errors and limits

The manifest must provide a schema URL ending in a schema version. Naming
collisions, unusable enums, invalid aggregation, conflicting refinements, and
filtering away required signal attributes fail generation. A span fails when it
has one name template and sets `annotations.code_generation.name_templates`.
It fails when it has more than one, does not set the annotation, and two of
its templates derive the same ID. With the annotation, it also fails when a
template has no ID, an ID names a pattern that matches no template, two IDs
name the same pattern, an ID does not match `^[a-z][a-z0-9]*(_[a-z0-9]+)*$`,
or an ID is `self`, because the variant `Self` is a reserved Rust identifier.
Attribute names use
ASCII letter-led dotted segments containing letters, digits, and underscores.
Namespace segments must be lowercase and may contain digits and underscores.

Conditional requirements remain options because Rust cannot prove registry
conditions. An event body has no registry form, so events are emitted without
one. Span links have no registry form either, so `add_link` accepts only
the span's declared late attributes. Template and `any` attribute types are not generated.

## Validate a change

```sh
mise run weaver:test:templates
mise run weaver:test:rust
```

The Rust check formats generated fixture code in temporary crates, checks each
library without an SDK dependency, runs consumer and documentation tests,
verifies compile-fail examples, and runs Clippy with
warnings denied. It also checks for a representation on every generated
struct and enum. The visibility fixtures exercise calls from the defining
crate and from external consumers. Snapshot checks compare the original
Weaver output.
The allocation fixture runs in release mode with a thread-local counting
allocator and custom providers that do not allocate while recording. It checks
generated buffer costs separately from SDK storage costs and verifies duplicate
attributes beyond inline capacity.
