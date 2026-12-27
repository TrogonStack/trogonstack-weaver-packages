import assert from "node:assert/strict";
import { test } from "node:test";
import {
  InMemorySpanExporter,
  SimpleSpanProcessor,
  TracerProvider,
} from "@opentelemetry/sdk-trace";
import * as Spans from "./spans.ts";

test("filtering keeps the selected template ID and removes the unavailable starter", async () => {
  const exporter = new InMemorySpanExporter();
  const provider = new TracerProvider({
    spanProcessors: [new SimpleSpanProcessor({ exporter })],
  });
  try {
    Spans.startSampleWorkSpanByState(Spans.getTracer(provider), { state: "ready" }).end();
    await provider.forceFlush();
    assert.equal(exporter.getFinishedSpans()[0].name, "enqueue ready");
  } finally {
    await provider.shutdown();
  }
});

function invalidConsumers(tracer: Spans.Tracer) {
  // @ts-expect-error The selected template requires its optional registry attribute.
  Spans.startSampleWorkSpanByState(tracer, {});
  // @ts-expect-error Filtering cannot create a starter that skips template selection.
  void Spans.startSampleWorkSpan;
  // @ts-expect-error The placeholder was filtered out by stable_only.
  void Spans.startSampleWorkSpanByOptional;
}
void invalidConsumers;
