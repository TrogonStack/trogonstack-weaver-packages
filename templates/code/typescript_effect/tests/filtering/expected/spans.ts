// Generated from a semantic convention registry. Do not edit.
import * as Effect from "effect/Effect";

export type SampleWorkSpanByStateAttributes = {
  readonly state: "ready";
};

export function withSampleWorkSpanByState(attributes: SampleWorkSpanByStateAttributes) {
  const values: Record<string, unknown> = {};
  values["sample.state"] = attributes.state;
  return Effect.withSpan<[]>("enqueue " + String(attributes.state), {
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
