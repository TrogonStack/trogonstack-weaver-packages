import assert from "node:assert/strict";
import { test } from "node:test";
import * as Effect from "effect/Effect";
import * as Spans from "./spans.ts";

test("filtering keeps the selected template ID and removes the unavailable wrapper", async () => {
  const span = await Effect.runPromise(
    Effect.currentSpan.pipe(Spans.withSampleWorkSpanByState({ state: "ready" })),
  );
  assert.equal(span.name, "enqueue ready");
});

function invalidConsumers() {
  // @ts-expect-error The selected template requires its optional registry attribute.
  Spans.withSampleWorkSpanByState({});
  // @ts-expect-error Filtering cannot create a wrapper that skips template selection.
  void Spans.withSampleWorkSpan;
  // @ts-expect-error The placeholder was filtered out by stable_only.
  void Spans.withSampleWorkSpanByOptional;
}
void invalidConsumers;
