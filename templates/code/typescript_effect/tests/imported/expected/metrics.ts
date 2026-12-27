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

export type WorkerRequestsAttributes = {
  readonly genAiProviderName: "openai" | "other";
};

const workerRequests = Metric.counter("worker.requests", {
  description: "Number of requests sent to a model provider.",
  attributes: { unit: "{request}" },
  incremental: true,
});

export function updateWorkerRequests(
  value: number,
  attributes: WorkerRequestsAttributes,
) {
  return Metric.update(
    Metric.withAttributes(workerRequests, {
      "gen_ai.provider.name": attributes.genAiProviderName,
    }),
    value,
  );
}
