# Generate and use metrics

From a checkout of this repository, generate a module into your application:

```sh
mise exec -- weaver registry generate \
  --v2 \
  -r path/to/registry \
  -t templates \
  code/typescript_effect \
  path/to/app/src/semconv
```

For a released package, replace `-t templates` with
`-t 'https://github.com/TrogonStack/trogonstack-weaver-packages.git@trogonstack-weaver-packages@v{version}[templates]'`.
The consuming application needs `effect`; the verified version is 4.0.5.

Define metrics in your application's registry. For example:

```yaml
file_format: definition/2
attributes:
  - key: worker.result
    type:
      members:
        - id: success
          value: success
          brief: The task succeeded.
          stability: stable
        - id: failure
          value: failure
          brief: The task failed.
          stability: stable
    brief: The task result.
    stability: stable
metrics:
  - name: worker.task.duration
    brief: Time spent running a task.
    instrument: histogram
    unit: s
    stability: stable
    requirement_level: recommended
    attributes:
      - ref: worker.result
        requirement_level: required
```

The registry also needs a `manifest.yaml` with its name and schema URL, such as:

```yaml
name: worker
schema_url: https://example.com/schemas/worker/1.0.0
```

Call the generated helper inside your Effect program:

```ts
import * as Duration from "effect/Duration";
import * as Effect from "effect/Effect";
import { updateWorkerTaskDuration, WorkerResult } from "./semconv/metrics.ts";

const program = Effect.gen(function* () {
  yield* updateWorkerTaskDuration(Duration.millis(250), {
    result: WorkerResult.Success,
  });
});
```

This records `0.25` in the seconds histogram. Run the program with your
application's existing Effect runtime and OTLP metrics layer.

To time an effect instead of passing a measured duration, use the tracking
wrapper. Reference `error.type` as conditionally required so failures carry
their error class:

```yaml
attributes:
  - key: error.type
    type: string
    brief: The class of error the task failed with.
    stability: stable
metrics:
  - name: worker.task.duration
    brief: Time spent running a task.
    instrument: histogram
    unit: s
    stability: stable
    requirement_level: recommended
    attributes:
      - ref: error.type
        requirement_level:
          conditionally_required: If the task failed.
```

```ts
import { trackDurationWorkerTaskDuration } from "./semconv/metrics.ts";

const tracked = runTask.pipe(trackDurationWorkerTaskDuration());
```

A successful run records no `error.type`. A run that fails with a tagged error,
such as one built with `Data.TaggedError("Timeout")`, records `Timeout`.

Keep application code outside the generated directory. Use the
[regeneration wrapper](../../../../../regeneration/README.md) to remove
obsolete generated files when the output layout changes.

## Use an OpenTelemetry constant

If your registry depends on OpenTelemetry semantic conventions, reference
`gen_ai.provider.name` on a metric in your registry. For example, add this
counter to the `metrics` list and regenerate the module.

```yaml
- name: worker.requests
  brief: Number of requests sent to a model provider.
  instrument: counter
  unit: "{request}"
  stability: development
  requirement_level: recommended
  attributes:
    - ref: gen_ai.provider.name
      requirement_level: required
```

Install `@opentelemetry/semantic-conventions` in your application. Import the
provider constant from its incubating entry point and the update helper from
the generated module.

```ts
import {
  GEN_AI_PROVIDER_NAME_VALUE_OPENAI,
} from "@opentelemetry/semantic-conventions/incubating";
import { updateWorkerRequests } from "./semconv/metrics.ts";

const program = updateWorkerRequests(1, {
  genAiProviderName: GEN_AI_PROVIDER_NAME_VALUE_OPENAI,
});
```

Running this Effect records `gen_ai.provider.name` as `"openai"`. The generated
field accepts the values in your registry dependency. If you previously used
a generated provider constant, replace it with the
imported constant.
