#![allow(deprecated)]
use ::opentelemetry::logs::LogRecord;
use ::opentelemetry::trace::TraceContextExt;

/// Delivery of an issued invoice was delayed.
/// Opt-in: record only when the user requests it.
#[repr(Rust)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BillingInvoiceDeliveryDelayed;

impl BillingInvoiceDeliveryDelayed {
    pub const NAME: &'static str = "acme.billing.invoice.delivery_delayed";
}

#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum BillingInvoiceDeliveryDelayedOption {
    Severity(::opentelemetry::logs::Severity),
    Timestamp(::std::time::SystemTime),
}
/// Delivery of an issued invoice was delayed.
/// Opt-in: record only when the user requests it.
pub fn r#emit_billing_invoice_delivery_delayed<L: ::opentelemetry::logs::Logger>(context: &::opentelemetry::Context, logger: &super::logger::Logger<L>, r#billing_invoice_id: super::attribute::BillingInvoiceId, options: impl IntoIterator<Item = BillingInvoiceDeliveryDelayedOption>) {
    let mut severity = ::opentelemetry::logs::Severity::Info;
    let mut timestamp = None;
    for option in options {
        match option {
            BillingInvoiceDeliveryDelayedOption::Severity(value) => severity = value,
            BillingInvoiceDeliveryDelayedOption::Timestamp(value) => timestamp = Some(value),
        }
    }
    let logger = logger.inner();
    if !logger.event_enabled(severity, "", Some(BillingInvoiceDeliveryDelayed::NAME)) { return; }
    let _context_guard = context.clone().attach();
    let mut record = logger.create_log_record();
    record.set_event_name(BillingInvoiceDeliveryDelayed::NAME);
    record.set_severity_number(severity);
    record.set_observed_timestamp(::std::time::SystemTime::now());
    if let Some(timestamp) = timestamp { record.set_timestamp(timestamp); }
    let span = context.span();
    let span_context = span.span_context();
    if span_context.is_valid() { record.set_trace_context(span_context.trace_id(), span_context.span_id(), Some(span_context.trace_flags())); }
    record.add_attribute(super::attribute::BillingInvoiceId::KEY, r#billing_invoice_id);
    logger.emit(record);
}
/// An invoice was issued.
#[repr(Rust)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BillingInvoiceIssued;

impl BillingInvoiceIssued {
    pub const NAME: &'static str = "acme.billing.invoice.issued";
}

#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum BillingInvoiceIssuedOption {
    Severity(::opentelemetry::logs::Severity),
    Timestamp(::std::time::SystemTime),
}
/// An invoice was issued.
pub fn r#emit_billing_invoice_issued<L: ::opentelemetry::logs::Logger>(context: &::opentelemetry::Context, logger: &super::logger::Logger<L>, r#billing_invoice_id: super::attribute::BillingInvoiceId, options: impl IntoIterator<Item = BillingInvoiceIssuedOption>) {
    let mut severity = ::opentelemetry::logs::Severity::Info;
    let mut timestamp = None;
    for option in options {
        match option {
            BillingInvoiceIssuedOption::Severity(value) => severity = value,
            BillingInvoiceIssuedOption::Timestamp(value) => timestamp = Some(value),
        }
    }
    let logger = logger.inner();
    if !logger.event_enabled(severity, "", Some(BillingInvoiceIssued::NAME)) { return; }
    let _context_guard = context.clone().attach();
    let mut record = logger.create_log_record();
    record.set_event_name(BillingInvoiceIssued::NAME);
    record.set_severity_number(severity);
    record.set_observed_timestamp(::std::time::SystemTime::now());
    if let Some(timestamp) = timestamp { record.set_timestamp(timestamp); }
    let span = context.span();
    let span_context = span.span_context();
    if span_context.is_valid() { record.set_trace_context(span_context.trace_id(), span_context.span_id(), Some(span_context.trace_flags())); }
    record.add_attribute(super::attribute::BillingInvoiceId::KEY, r#billing_invoice_id);
    logger.emit(record);
}
