import assert from "node:assert/strict";
import { test } from "node:test";
import * as Cause from "effect/Cause";
import * as Context from "effect/Context";
import * as Effect from "effect/Effect";
import * as Exit from "effect/Exit";
import * as Option from "effect/Option";
import * as Tracer from "effect/Tracer";

import * as Spans from "./spans.ts";

function recorder() {
  const spans: Tracer.NativeSpan[] = [];
  const tracer = Tracer.make({
    span(options) {
      const span = new Tracer.NativeSpan(options);
      spans.push(span);
      return span;
    },
  });
  return { spans, tracer };
}

test("spans preserve typed values, parentage, and the effect's result", async () => {
  const { spans, tracer } = recorder();
  const tags = ["priority"];
  const run = Effect.gen(function* () {
    const current = yield* Effect.currentSpan;
    assert.equal(current.status._tag, "Started");
    assert.equal(current.attributes.get("worker.task.attempt"), 0);
    assert.equal(current.attributes.has("remote.status"), false);
    yield* Spans.annotateWorkerTaskRunSpan({
      taskAttempt: 1,
      remoteStatus: "ready",
    });
    yield* Effect.void.pipe(Spans.withWorkerIdleSpan());
    assert.equal(yield* Effect.currentSpan, current);
    return 42;
  }).pipe(
    Spans.withWorkerTaskRunSpanByState({
      taskState: "queued",
      taskId: "task-1",
      taskAttempt: 0,
      tags,
      remoteStatus: undefined,
    }),
    Effect.withTracer(tracer),
  );
  tags.push("later");
  assert.equal(spans.length, 0);
  assert.equal(await Effect.runPromise(run), 42);
  assert.equal(spans.length, 2);
  const [parent, child] = spans;
  assert.equal(parent.name, "run queued");
  assert.equal(parent.kind, "client");
  assert.deepEqual(Object.fromEntries(parent.attributes), {
    "worker.task.state": "queued",
    "worker.task.id": "task-1",
    "worker.task.attempt": 1,
    "worker.tags": ["priority"],
    "remote.status": "ready",
  });
  assert.equal(child.name, "worker.idle");
  assert.equal(child.kind, "internal");
  assert.equal(Option.getOrUndefined(child.parent), parent);
  assert.equal(child.traceId, parent.traceId);
  for (const span of spans) {
    assert.equal(span.status._tag, "Ended");
    assert.ok(Exit.isSuccess(span.status.exit));
  }
});

test("a typed failure reaches both the caller and the finished span", async () => {
  const { spans, tracer } = recorder();
  const failure = { _tag: "Busy" } as const;
  const exit = await Effect.runPromiseExit(
    Effect.fail(failure).pipe(
      Spans.withWorkerTaskRunSpanByState({ taskState: "done" }),
      Effect.withTracer(tracer),
    ),
  );
  assert.equal(Option.getOrUndefined(Exit.findErrorOption(exit)), failure);
  assert.equal(spans.length, 1);
  const [span] = spans;
  assert.equal(span.name, "run done");
  assert.equal(span.status._tag, "Ended");
  assert.equal(Option.getOrUndefined(Exit.findErrorOption(span.status.exit)), failure);
});

test("interruption ends a span", async () => {
  const { spans, tracer } = recorder();
  await Effect.runPromiseExit(
    Effect.interrupt.pipe(Spans.withWorkerIdleSpan(), Effect.withTracer(tracer)),
  );
  const [span] = spans;
  assert.equal(span.status._tag, "Ended");
  assert.ok(Exit.isFailure(span.status.exit));
  assert.ok(Cause.hasInterruptsOnly(span.status.exit.cause));
});

test("the refinement uses the explicit fallback even when the state can name the span", async () => {
  const { spans, tracer } = recorder();
  for (const taskState of ["_OTHER", "queued"] as const) {
    await Effect.runPromise(
      Effect.void.pipe(
        Spans.withWorkerTaskRetrySpanFallback({ taskState, taskAttempt: 2 }),
        Effect.withTracer(tracer),
      ),
    );
  }
  assert.deepEqual(spans.map((span) => span.name), ["run", "run"]);
  assert.deepEqual(spans.map((span) => span.attributes.get("worker.task.state")), ["_OTHER", "queued"]);
  for (const span of spans) assert.equal(span.attributes.get("worker.task.attempt"), 2);
});

test("the tracer can sample from start attributes before it creates the span", async () => {
  const tracer = Tracer.make({
    span(options) {
      const start = Context.get(options.annotations, Spans.SpanStart);
      const sampled = start?.attributes["worker.task.state"] === "queued" &&
        start.attributes["worker.task.id"] === "task-1";
      return new Tracer.NativeSpan({ ...options, sampled });
    },
  });
  for (const taskId of ["task-1", "task-2"]) {
    const decision = await Effect.runPromise(
      Effect.map(Effect.currentSpan, (span) => span.sampled).pipe(
        Spans.withWorkerTaskRunSpanByState({ taskState: "queued", taskId }),
        Effect.withTracer(tracer),
      ),
    );
    assert.equal(decision, taskId === "task-1");
  }
});

test("base annotations respect the current refinement and restore the parent policy", async () => {
  const { spans, tracer } = recorder();
  const annotate = Spans.annotateWorkerTaskRunSpan({ taskAttempt: 3, remoteStatus: "done" });
  await Effect.runPromise(
    Effect.gen(function* () {
      yield* annotate.pipe(
        Spans.withWorkerTaskRetrySpanByState({ taskState: "queued", taskAttempt: 2 }),
      );
      yield* annotate;
    }).pipe(
      Spans.withWorkerTaskRunSpanByState({ taskState: "queued" }),
      Effect.withTracer(tracer),
    ),
  );
  const [parent, retry] = spans;
  assert.equal(retry.attributes.get("worker.task.attempt"), 2);
  assert.equal(retry.attributes.get("remote.status"), "done");
  assert.equal(parent.attributes.get("worker.task.attempt"), 3);
  await Effect.runPromise(annotate);
});

function checkConsumers() {
  // @ts-expect-error The refinement requires the attempt at start.
  Spans.withWorkerTaskRetrySpanByState({ taskState: "queued" });
  // @ts-expect-error Choosing the fallback does not relax the refinement.
  Spans.withWorkerTaskRetrySpanFallback({ taskState: "queued" });
  class Queue extends Context.Service<Queue, string>()("Queue") {}
  const fetch: Effect.Effect<number, "Busy", Queue> = Effect.gen(function* () {
    const value = yield* Queue;
    if (!value) return yield* Effect.fail("Busy" as const);
    return value.length;
  });
  const wrapped = fetch.pipe(Spans.withWorkerTaskRunSpanByState({ taskState: "queued" }));
  const sameType: typeof fetch = wrapped;
  void sameType;
  // @ts-expect-error The span does not supply the queue service.
  Effect.runPromise(wrapped);
  // @ts-expect-error The task state is required.
  Spans.withWorkerTaskRunSpanByState({});
  // @ts-expect-error Only the declared enum values are allowed.
  Spans.withWorkerTaskRunSpanByState({ taskState: "pending" });
  // @ts-expect-error Imported enum values remain constrained.
  Spans.annotateWorkerTaskRunSpan({ remoteStatus: "unknown" });
  const sampling = { taskAttempt: 1, taskId: "task-2" };
  // @ts-expect-error Mixed objects cannot overwrite sampling-relevant fields.
  Spans.annotateWorkerTaskRunSpan(sampling);
  const required = { taskAttempt: 1, taskState: "done" } as const;
  // @ts-expect-error Mixed objects cannot overwrite required fields.
  Spans.annotateWorkerTaskRunSpan(required);
  // @ts-expect-error This span has no attributes.
  Spans.withWorkerIdleSpan({ arbitrary: "value" });
}
void checkConsumers;
