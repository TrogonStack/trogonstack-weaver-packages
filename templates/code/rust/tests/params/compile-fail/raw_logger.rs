use generated_semconv::{attribute::BillingInvoiceId, event};
use opentelemetry::{
    logs::{LoggerProvider, NoopLoggerProvider},
    Context,
};

fn main() {
    let logger = NoopLoggerProvider::new().logger("other");
    event::emit_billing_invoice_issued(
        &Context::new(),
        &logger,
        BillingInvoiceId::from("invoice-1"),
        [],
    );
}
