import assert from "node:assert/strict";
import { test } from "node:test";
import {
  GEN_AI_PROVIDER_NAME_VALUE_OPENAI,
} from "@opentelemetry/semantic-conventions/incubating";
import * as Effect from "effect/Effect";
import * as Metric from "effect/Metric";
import * as Metrics from "./metrics.ts";

const REMOTE_STATUS_VALUE_READY = "ready";

test("dependency enums and friendly fields retain exact wire keys", async () => {
  await Effect.runPromise(
    Effect.gen(function* () {
      yield* Metrics.updateSampleImported(1, {
        remoteStatus: REMOTE_STATUS_VALUE_READY,
        remotePriority: 0,
        remotePort: 443,
      });
      const point = (yield* Metric.snapshot).find(
        (item) => item.id === "sample.imported",
      );
      assert.ok(point?.type === "Counter");
      assert.equal(point.state.count, 1);
      assert.equal(point.attributes?.["remote.status"], "ready");
      assert.equal(point.attributes?.["remote.priority"], "0");
      assert.equal(point.attributes?.["remote.port"], "443");
    }).pipe(Effect.provideService(Metric.MetricRegistry, new Map())),
  );
});

test("optional numeric labels omit undefined and preserve zero", async () => {
  for (const remotePort of [undefined, 0]) {
    await Effect.runPromise(
      Effect.gen(function* () {
        yield* Metrics.updateSampleImported(1, {
          remoteStatus: REMOTE_STATUS_VALUE_READY,
          remotePort,
        });
        const point = (yield* Metric.snapshot).find(
          (item) => item.id === "sample.imported",
        );
        assert.ok(point?.type === "Counter");
        assert.equal(
          point.attributes?.["remote.port"],
          remotePort === undefined ? undefined : "0",
        );
      }).pipe(Effect.provideService(Metric.MetricRegistry, new Map())),
    );
  }
});

test("an upstream provider constant records the expected wire value", async () => {
  await Effect.runPromise(
    Effect.gen(function* () {
      yield* Metrics.updateWorkerRequests(1, {
        genAiProviderName: GEN_AI_PROVIDER_NAME_VALUE_OPENAI,
      });
      const point = (yield* Metric.snapshot).find(
        (item) => item.id === "worker.requests",
      );
      assert.ok(point?.type === "Counter");
      assert.equal(point.state.count, 1);
      assert.equal(point.attributes?.["gen_ai.provider.name"], "openai");
    }).pipe(Effect.provideService(Metric.MetricRegistry, new Map())),
  );
});

function invalidConsumers() {
  Metrics.updateWorkerRequests(1, {
    // @ts-expect-error Only providers declared by the dependency are allowed.
    genAiProviderName: "unknown",
  });
  Metrics.updateSampleImported(1, {
    // @ts-expect-error Imported enum members remain constrained.
    remoteStatus: "unknown",
    // @ts-expect-error Only the declared numeric values are allowed.
    remotePriority: 2,
  });
}
void invalidConsumers;
