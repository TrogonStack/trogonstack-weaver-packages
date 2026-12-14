import assert from "node:assert/strict";
import { test } from "node:test";
import * as Data from "effect/Data";
import * as Duration from "effect/Duration";
import * as Effect from "effect/Effect";
import * as Fiber from "effect/Fiber";
import * as Metric from "effect/Metric";
import { TestClock } from "effect/testing";

import * as Metrics from "./metrics.ts";

class Timeout extends Data.TaggedError("Timeout")<{}> {}

function recorded(id: string) {
  return Effect.map(Metric.snapshot, (snapshot) =>
    snapshot.flatMap((point) =>
      point.id === id && point.type === "Histogram" ? [point] : [],
    ),
  );
}

function run(effect: Effect.Effect<void>) {
  return Effect.runPromise(
    effect.pipe(
      Effect.provideService(Metric.MetricRegistry, new Map()),
      Effect.provide(TestClock.layer()),
    ),
  );
}

test("trackDuration records the elapsed time and omits error.type on success", () =>
  run(
    Effect.gen(function* () {
      const fiber = yield* Effect.sleep("2 seconds").pipe(
        Metrics.trackDurationMyappJobDuration({ jobName: "sync" }),
        Effect.forkChild,
      );
      yield* TestClock.adjust("2 seconds");
      yield* Fiber.join(fiber);
      const [point, ...rest] = yield* recorded("myapp.job.duration");
      assert.equal(rest.length, 0);
      assert.equal(point?.state.count, 1);
      assert.equal(point?.state.sum, 2);
      assert.equal(point?.attributes?.["myapp.job.name"], "sync");
      assert.equal(point?.attributes?.["error.type"], undefined);
    }),
  ));

for (const [name, effect, errorType] of [
  ["a tagged failure", Effect.fail(new Timeout()), "Timeout"],
  ["an untagged failure", Effect.fail("boom"), "_OTHER"],
  ["a defect", Effect.die(new Error("boom")), "_OTHER"],
  ["an interruption", Effect.interrupt, "interrupted"],
] as const) {
  test(`trackDuration fills error.type from ${name}`, () =>
    run(
      Effect.gen(function* () {
        yield* Effect.exit(
          (effect as Effect.Effect<never, unknown>).pipe(
            Metrics.trackDurationMyappJobDuration({ jobName: "sync" }),
          ),
        );
        const [point, ...rest] = yield* recorded("myapp.job.duration");
        assert.equal(rest.length, 0);
        assert.equal(point?.state.count, 1);
        assert.equal(point?.attributes?.["myapp.job.name"], "sync");
        assert.equal(point?.attributes?.["error.type"], errorType);
      }),
    ));
}

test("trackDuration drops a caller-supplied error.type on success", () =>
  run(
    Effect.gen(function* () {
      const attributes: Metrics.MyappJobDurationAttributes = {
        jobName: "sync",
        errorType: "stale",
      };
      yield* Effect.void.pipe(Metrics.trackDurationMyappJobDuration(attributes));
      const [point] = yield* recorded("myapp.job.duration");
      assert.equal(point?.attributes?.["error.type"], undefined);
    }),
  ));

test("trackDuration reads attributes exposed through getters", () =>
  run(
    Effect.gen(function* () {
      class Job {
        get jobName() {
          return "sync";
        }
      }
      yield* Effect.void.pipe(Metrics.trackDurationMyappJobDuration(new Job()));
      const [point] = yield* recorded("myapp.job.duration");
      assert.equal(point?.attributes?.["myapp.job.name"], "sync");
    }),
  ));

test("trackDuration leaves a required error.type to the caller", () =>
  run(
    Effect.gen(function* () {
      yield* Effect.exit(
        Effect.fail(new Timeout()).pipe(
          Metrics.trackDurationMyappJobRequiredErrorDuration({ errorType: "custom" }),
        ),
      );
      const [point] = yield* recorded("myapp.job.required_error.duration");
      assert.equal(point?.attributes?.["error.type"], "custom");
    }),
  ));

test("trackDuration works for metrics without attributes", () =>
  run(
    Effect.gen(function* () {
      const value = yield* Effect.succeed(42).pipe(
        Metrics.trackDurationMyappJobUntaggedDuration(),
      );
      assert.equal(value, 42);
      const [point] = yield* recorded("myapp.job.untagged.duration");
      assert.equal(point?.state.count, 1);
    }),
  ));

const untaggedReference = Metric.mapInput(
  Metric.histogram("myapp.job.untagged.duration", {
    description: "Synthetic duration without attributes.",
    attributes: { unit: "ms" },
    boundaries: [5, 10, 25, 50, 75, 100, 250, 500, 750, 1000, 2500, 5000, 7500, 10000, Infinity],
  }),
  Duration.toMillis,
);

function histogramState(
  track: <A, E, R>(effect: Effect.Effect<A, E, R>) => Effect.Effect<A, E, R>,
  scenario: Effect.Effect<void, unknown>,
) {
  return Effect.runPromise(
    Effect.gen(function* () {
      const fiber = yield* scenario.pipe(track, Effect.exit, Effect.forkChild);
      yield* TestClock.adjust("1500 millis");
      yield* Fiber.interrupt(fiber);
      const [point, ...rest] = yield* recorded("myapp.job.untagged.duration");
      assert.equal(rest.length, 0);
      return point?.state;
    }).pipe(
      Effect.provideService(Metric.MetricRegistry, new Map()),
      Effect.provide(TestClock.layer()),
    ),
  );
}

for (const [name, scenario] of [
  ["success", Effect.sleep("1500 millis")],
  ["failure", Effect.sleep("1 second").pipe(Effect.andThen(Effect.fail(new Timeout())))],
  ["defect", Effect.sleep("1 second").pipe(Effect.andThen(Effect.die("boom")))],
  ["interruption", Effect.never],
] as const) {
  test(`trackDuration records the same histogram as Effect.trackDuration on ${name}`, async () => {
    const expected = await histogramState(Effect.trackDuration(untaggedReference), scenario);
    const actual = await histogramState(Metrics.trackDurationMyappJobUntaggedDuration(), scenario);
    assert.equal(expected?.count, 1);
    assert.deepEqual(actual, expected);
  });
}

function invalidConsumers() {
  // @ts-expect-error error.type is filled from the exit.
  Metrics.trackDurationMyappJobDuration({ jobName: "sync", errorType: "Timeout" });
  // @ts-expect-error Required attributes stay required.
  Metrics.trackDurationMyappJobDuration({});
}
void invalidConsumers;
