#![allow(deprecated)]
use ::opentelemetry::logs::LogRecord;
use ::opentelemetry::trace::TraceContextExt;

/// The probe ticked.
#[repr(Rust)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct ProbeTick;

impl ProbeTick {
    pub const NAME: &'static str = "acme.probe.tick";
}

#[repr(Rust)]
#[derive(Clone, Debug)]
pub(crate) enum ProbeTickOption {
    Severity(::opentelemetry::logs::Severity),
    Timestamp(::std::time::SystemTime),
}
/// The probe ticked.
pub(crate) fn r#emit_probe_tick<L: ::opentelemetry::logs::Logger>(context: &::opentelemetry::Context, logger: &super::logger::Logger<L>, options: impl IntoIterator<Item = ProbeTickOption>) {
    let mut severity = ::opentelemetry::logs::Severity::Info;
    let mut timestamp = None;
    for option in options {
        match option {
            ProbeTickOption::Severity(value) => severity = value,
            ProbeTickOption::Timestamp(value) => timestamp = Some(value),
        }
    }
    let logger = logger.inner();
    if !logger.event_enabled(severity, "", Some(ProbeTick::NAME)) { return; }
    let _context_guard = context.clone().attach();
    let mut record = logger.create_log_record();
    record.set_event_name(ProbeTick::NAME);
    record.set_severity_number(severity);
    record.set_observed_timestamp(::std::time::SystemTime::now());
    if let Some(timestamp) = timestamp { record.set_timestamp(timestamp); }
    let span = context.span();
    let span_context = span.span_context();
    if span_context.is_valid() { record.set_trace_context(span_context.trace_id(), span_context.span_id(), Some(span_context.trace_flags())); }
    logger.emit(record);
}
/// A worker received a tick.
#[repr(Rust)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WorkerTick;

impl WorkerTick {
    pub const NAME: &'static str = "acme.worker.tick";
}

#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum WorkerTickOption {
    Severity(::opentelemetry::logs::Severity),
    Timestamp(::std::time::SystemTime),
}
/// A worker received a tick.
pub fn r#emit_worker_tick<L: ::opentelemetry::logs::Logger>(context: &::opentelemetry::Context, logger: &super::logger::Logger<L>, r#worker_id: super::attribute::WorkerId, options: impl IntoIterator<Item = WorkerTickOption>) {
    let mut severity = ::opentelemetry::logs::Severity::Info;
    let mut timestamp = None;
    for option in options {
        match option {
            WorkerTickOption::Severity(value) => severity = value,
            WorkerTickOption::Timestamp(value) => timestamp = Some(value),
        }
    }
    let logger = logger.inner();
    if !logger.event_enabled(severity, "", Some(WorkerTick::NAME)) { return; }
    let _context_guard = context.clone().attach();
    let mut record = logger.create_log_record();
    record.set_event_name(WorkerTick::NAME);
    record.set_severity_number(severity);
    record.set_observed_timestamp(::std::time::SystemTime::now());
    if let Some(timestamp) = timestamp { record.set_timestamp(timestamp); }
    let span = context.span();
    let span_context = span.span_context();
    if span_context.is_valid() { record.set_trace_context(span_context.trace_id(), span_context.span_id(), Some(span_context.trace_flags())); }
    record.add_attribute(super::attribute::WorkerId::KEY, r#worker_id);
    logger.emit(record);
}
