// Generated from a semantic convention registry. Do not edit.
import * as Context from "effect/Context";
import * as Effect from "effect/Effect";

// Effect passes annotations to the tracer before applying span attributes.
export const SpanStart = Context.Reference<{
  readonly attributes: Readonly<Record<string, unknown>>;
  readonly lateKeys: readonly string[];
} | undefined>("trogonstack/weaver/SpanStart", { defaultValue: () => undefined });

function annotateCurrentSpan(values: Record<string, unknown>) {
  return Effect.match(Effect.currentSpan, {
    onFailure: () => undefined,
    onSuccess: (span) => {
      const start = Context.get(span.annotations, SpanStart);
      for (const [key, value] of Object.entries(values)) {
        if (!start || start.lateKeys.includes(key)) span.attribute(key, value);
      }
    },
  });
}

export type SampleWorkSpanByStateAttributes = {
  readonly state: "ready";
};

export function withSampleWorkSpanByState(attributes: SampleWorkSpanByStateAttributes) {
  const values: Record<string, unknown> = {};
  values["sample.state"] = attributes.state;
  return Effect.withSpan<[]>("enqueue " + String(attributes.state), {
    kind: "producer",
    annotations: Context.make(SpanStart, {
      attributes: values,
      lateKeys: ["sample.state"],
    }),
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
  return annotateCurrentSpan(values);
}
