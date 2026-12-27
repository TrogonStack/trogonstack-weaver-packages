// Generated from a semantic convention registry. Do not edit.
import * as Effect from "effect/Effect";

export function withWorkerIdleSpan() {
  return Effect.withSpan<[]>("worker.idle", {
    kind: "internal",
  });
}

export type WorkerTaskRetrySpanByStateAttributes = {
  readonly remoteStatus?: "ready" | "done" | undefined;
  readonly tags?: readonly string[] | undefined;
  readonly taskAttempt: number;
  readonly taskId?: string | undefined;
  readonly taskState: "queued" | "done" | "_OTHER";
};

export function withWorkerTaskRetrySpanByState(attributes: WorkerTaskRetrySpanByStateAttributes) {
  const values: Record<string, unknown> = {};
  if (attributes.remoteStatus !== undefined) {
    values["remote.status"] = attributes.remoteStatus;
  }
  if (attributes.tags !== undefined) {
    values["worker.tags"] = [...attributes.tags];
  }
  values["worker.task.attempt"] = attributes.taskAttempt;
  if (attributes.taskId !== undefined) {
    values["worker.task.id"] = attributes.taskId;
  }
  values["worker.task.state"] = attributes.taskState;
  return Effect.withSpan<[]>("run " + String(attributes.taskState), {
    kind: "client",
    attributes: values,
  });
}

export type WorkerTaskRetrySpanFallbackAttributes = {
  readonly remoteStatus?: "ready" | "done" | undefined;
  readonly tags?: readonly string[] | undefined;
  readonly taskAttempt: number;
  readonly taskId?: string | undefined;
  readonly taskState: "queued" | "done" | "_OTHER";
};

export function withWorkerTaskRetrySpanFallback(attributes: WorkerTaskRetrySpanFallbackAttributes) {
  const values: Record<string, unknown> = {};
  if (attributes.remoteStatus !== undefined) {
    values["remote.status"] = attributes.remoteStatus;
  }
  if (attributes.tags !== undefined) {
    values["worker.tags"] = [...attributes.tags];
  }
  values["worker.task.attempt"] = attributes.taskAttempt;
  if (attributes.taskId !== undefined) {
    values["worker.task.id"] = attributes.taskId;
  }
  values["worker.task.state"] = attributes.taskState;
  return Effect.withSpan<[]>("run", {
    kind: "client",
    attributes: values,
  });
}

export type WorkerTaskRetrySpanLateAttributes = {
  readonly remoteStatus?: "ready" | "done" | undefined;
  readonly tags?: readonly string[] | undefined;
  readonly taskAttempt?: never;
  readonly taskId?: never;
  readonly taskState?: never;
};

export function annotateWorkerTaskRetrySpan(attributes: WorkerTaskRetrySpanLateAttributes) {
  const values: Record<string, unknown> = {};
  if (attributes.remoteStatus !== undefined) {
    values["remote.status"] = attributes.remoteStatus;
  }
  if (attributes.tags !== undefined) {
    values["worker.tags"] = [...attributes.tags];
  }
  return Effect.annotateCurrentSpan(values);
}

export type WorkerTaskRunSpanByStateAttributes = {
  readonly remoteStatus?: "ready" | "done" | undefined;
  readonly tags?: readonly string[] | undefined;
  readonly taskAttempt?: number | undefined;
  readonly taskId?: string | undefined;
  readonly taskState: "queued" | "done" | "_OTHER";
};

export function withWorkerTaskRunSpanByState(attributes: WorkerTaskRunSpanByStateAttributes) {
  const values: Record<string, unknown> = {};
  if (attributes.remoteStatus !== undefined) {
    values["remote.status"] = attributes.remoteStatus;
  }
  if (attributes.tags !== undefined) {
    values["worker.tags"] = [...attributes.tags];
  }
  if (attributes.taskAttempt !== undefined) {
    values["worker.task.attempt"] = attributes.taskAttempt;
  }
  if (attributes.taskId !== undefined) {
    values["worker.task.id"] = attributes.taskId;
  }
  values["worker.task.state"] = attributes.taskState;
  return Effect.withSpan<[]>("run " + String(attributes.taskState), {
    kind: "client",
    attributes: values,
  });
}

export type WorkerTaskRunSpanFallbackAttributes = {
  readonly remoteStatus?: "ready" | "done" | undefined;
  readonly tags?: readonly string[] | undefined;
  readonly taskAttempt?: number | undefined;
  readonly taskId?: string | undefined;
  readonly taskState: "queued" | "done" | "_OTHER";
};

export function withWorkerTaskRunSpanFallback(attributes: WorkerTaskRunSpanFallbackAttributes) {
  const values: Record<string, unknown> = {};
  if (attributes.remoteStatus !== undefined) {
    values["remote.status"] = attributes.remoteStatus;
  }
  if (attributes.tags !== undefined) {
    values["worker.tags"] = [...attributes.tags];
  }
  if (attributes.taskAttempt !== undefined) {
    values["worker.task.attempt"] = attributes.taskAttempt;
  }
  if (attributes.taskId !== undefined) {
    values["worker.task.id"] = attributes.taskId;
  }
  values["worker.task.state"] = attributes.taskState;
  return Effect.withSpan<[]>("run", {
    kind: "client",
    attributes: values,
  });
}

export type WorkerTaskRunSpanLateAttributes = {
  readonly remoteStatus?: "ready" | "done" | undefined;
  readonly tags?: readonly string[] | undefined;
  readonly taskAttempt?: number | undefined;
  readonly taskId?: never;
  readonly taskState?: never;
};

export function annotateWorkerTaskRunSpan(attributes: WorkerTaskRunSpanLateAttributes) {
  const values: Record<string, unknown> = {};
  if (attributes.remoteStatus !== undefined) {
    values["remote.status"] = attributes.remoteStatus;
  }
  if (attributes.tags !== undefined) {
    values["worker.tags"] = [...attributes.tags];
  }
  if (attributes.taskAttempt !== undefined) {
    values["worker.task.attempt"] = attributes.taskAttempt;
  }
  return Effect.annotateCurrentSpan(values);
}
