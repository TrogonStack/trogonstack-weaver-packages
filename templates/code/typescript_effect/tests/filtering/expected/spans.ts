// Generated from a semantic convention registry. Do not edit.
import * as Effect from "effect/Effect";

export type SampleWorkSpanAttributes = {
  readonly state?: "ready" | undefined;
};

function nameSampleWorkSpan(attributes: SampleWorkSpanAttributes): string {
  if (
    attributes.state !== undefined && String(attributes.state) !== "" && String(attributes.state) !== "_OTHER"
  ) {
    return "enqueue " + String(attributes.state);
  }
  return "sample.work";
}

export function withSampleWorkSpan(attributes: SampleWorkSpanAttributes = {}) {
  const values: Record<string, unknown> = {};
  if (attributes.state !== undefined) {
    values["sample.state"] = attributes.state;
  }
  return Effect.withSpan<[]>(nameSampleWorkSpan(attributes), {
    kind: "producer",
    attributes: values,
  });
}

export type SampleWorkSpanLateAttributes = {
  readonly state?: "ready" | undefined;
};

export function annotateSampleWorkSpan(attributes: SampleWorkSpanLateAttributes) {
  const values: Record<string, unknown> = {};
  if (attributes.state !== undefined) {
    values["sample.state"] = attributes.state;
  }
  return Effect.annotateCurrentSpan(values);
}
