import assert from "node:assert/strict";
import { test } from "node:test";
import * as api from "@opentelemetry/api";
import {
  InMemorySpanExporter,
  SamplingDecision,
  SimpleSpanProcessor,
  TracerProvider,
} from "@opentelemetry/sdk-trace";
import { WorkerTaskState } from "./attributes.ts";
import {
  getTracer,
  startWorkerIdleSpan,
  startWorkerTaskRunSpanByState,
  startWorkerTaskRetrySpanByState,
  startWorkerTaskRetrySpanFallback,
  type Tracer,
  type WorkerTaskRunSpan,
  type WorkerTaskRunSpanByStateAttributes,
} from "./spans.ts";

test("the sampler sees the derived name and wire attributes before late updates", async () => {
  const exporter = new InMemorySpanExporter();
  const sampled: api.Attributes[] = [];
  const provider = new TracerProvider({
    spanProcessors: [new SimpleSpanProcessor({ exporter })],
    sampler: {
      shouldSample(_context, _traceId, name, _kind, attributes) {
        if (name === "run queued") sampled.push({ ...attributes });
        return { decision: SamplingDecision.RECORD_AND_SAMPLED };
      },
      toString: () => "capture",
    },
  });
  try {
    const tracer = getTracer(provider);
    const key = api.createContextKey("request");
    const parent = startWorkerIdleSpan(tracer, api.ROOT_CONTEXT.setValue(key, "root"));
    const tags = ["priority"];
    const span = startWorkerTaskRunSpanByState(tracer, {
      taskState: WorkerTaskState.Queued,
      taskId: "task-1",
      taskAttempt: 0,
      remoteStatus: undefined,
      tags,
    }, parent.context);
    tags.push("changed");
    assert.deepEqual(sampled, [{
      "worker.task.state": "queued",
      "worker.task.id": "task-1",
      "worker.task.attempt": 0,
      "worker.tags": ["priority"],
    }]);
    assert.equal(span.isRecording(), true);
    assert.equal(span.context.getValue(key), "root");
    assert.deepEqual(api.trace.getSpanContext(span.context), span.spanContext());
    span.setAttributes({ taskAttempt: 1, remoteStatus: "ready", tags: undefined });
    span.addLink(parent.spanContext());
    span.setStatus({ code: api.SpanStatusCode.ERROR, message: "failed" });
    span.end();
    parent.end();
    assert.equal(span.isRecording(), false);

    await provider.forceFlush();
    const finished = exporter.getFinishedSpans();
    assert.equal(finished.length, 2);
    const child = finished.find((s) => s.name === "run queued");
    const root = finished.find((s) => s.name === "worker.idle");
    assert.ok(child && root);
    assert.equal(root.kind, api.SpanKind.INTERNAL);
    assert.equal(child.kind, api.SpanKind.CLIENT);
    assert.equal(child.instrumentationScope.name, "generated-semconv");
    assert.equal(child.instrumentationScope.schemaUrl, "https://example.com/schemas/synthetic/1.0.0");
    assert.equal(child.parentSpanContext?.spanId, root.spanContext().spanId);
    assert.equal(child.spanContext().traceId, root.spanContext().traceId);
    assert.equal(child.links[0].context.spanId, root.spanContext().spanId);
    assert.deepEqual(child.status, { code: api.SpanStatusCode.ERROR, message: "failed" });
    assert.deepEqual(child.attributes, {
      "worker.task.state": "queued",
      "worker.task.id": "task-1",
      "worker.task.attempt": 1,
      "worker.tags": ["priority"],
      "remote.status": "ready",
    });
    assert.deepEqual(child.events, []);
  } finally {
    await provider.shutdown();
  }
});

test("the refinement uses the explicit fallback even when the state can name the span", async () => {
  const exporter = new InMemorySpanExporter();
  const provider = new TracerProvider({
    spanProcessors: [new SimpleSpanProcessor({ exporter })],
  });
  try {
    const tracer = getTracer(provider);
    for (const taskState of [WorkerTaskState.Other, WorkerTaskState.Queued]) {
      startWorkerTaskRetrySpanFallback(tracer, { taskState, taskAttempt: 2 }).end();
    }
    await provider.forceFlush();
    const retries = exporter.getFinishedSpans();
    assert.deepEqual(retries.map((retry) => retry.name), ["run", "run"]);
    assert.deepEqual(retries.map((retry) => retry.attributes["worker.task.state"]), ["_OTHER", "queued"]);
    for (const retry of retries) assert.equal(retry.attributes["worker.task.attempt"], 2);
  } finally {
    await provider.shutdown();
  }
});

function invalidConsumers(tracer: Tracer, raw: api.Tracer, initial: WorkerTaskRunSpanByStateAttributes) {
  const updateAttempt = (span: WorkerTaskRunSpan) => span.setAttributes({ taskAttempt: 3 });
  const retry = startWorkerTaskRetrySpanByState(tracer, { taskState: "queued", taskAttempt: 2 });
  // @ts-expect-error A retry cannot accept the base span's late attempt update.
  updateAttempt(retry);
  // @ts-expect-error The refinement requires the attempt at start.
  startWorkerTaskRetrySpanByState(tracer, { taskState: "queued" });
  // @ts-expect-error Choosing the fallback does not relax the refinement.
  startWorkerTaskRetrySpanFallback(tracer, { taskState: "queued" });
  // @ts-expect-error The tracer must carry the generated scope.
  startWorkerIdleSpan(raw);
  // @ts-expect-error This span has no late attributes.
  startWorkerIdleSpan(tracer).setAttributes({});
  // @ts-expect-error The required task state must be present before sampling.
  startWorkerTaskRunSpanByState(tracer, {});
  // @ts-expect-error Only registry enum values are accepted.
  startWorkerTaskRunSpanByState(tracer, { taskState: "unknown" });
  const span = startWorkerTaskRunSpanByState(tracer, initial);
  // @ts-expect-error Required fields cannot be passed again in an update.
  span.setAttributes(initial);
  // @ts-expect-error Sampling-relevant fields can only be supplied at start.
  span.setAttributes({ taskId: "replacement" });
  // @ts-expect-error Dependency enum values are constrained.
  span.setAttributes({ remoteStatus: "unknown" });
  // @ts-expect-error No untyped span event escape hatch.
  span.addEvent("retry");
  // @ts-expect-error Exception events use the Logs API.
  span.recordException(new Error());
}
void invalidConsumers;
