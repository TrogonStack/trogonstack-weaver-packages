// Generated from a semantic convention registry. Do not edit.
import * as Metric from "effect/Metric";

export type SampleImportedAttributes = {
  readonly remotePort?: number | undefined;
  readonly remotePriority?: 0 | 1 | undefined;
  readonly remoteStatus: "ready" | "done";
};

const sampleImported = Metric.counter("sample.imported", {
  description: "Synthetic metric.",
  attributes: { unit: "{item}" },
  incremental: true,
});

export function updateSampleImported(
  value: number,
  attributes: SampleImportedAttributes,
) {
  const labels: Record<string, string> = {
    "remote.status": attributes.remoteStatus,
  };
  if (attributes.remotePort !== undefined) {
    labels["remote.port"] = String(attributes.remotePort);
  }
  if (attributes.remotePriority !== undefined) {
    labels["remote.priority"] = String(attributes.remotePriority);
  }
  return Metric.update(
    Metric.withAttributes(sampleImported, labels),
    value,
  );
}
