use generated_semconv::{event, logger::Logger};
use opentelemetry::{
    logs::{NoopLoggerProvider, Severity},
    Context,
};

fn main() {
    event::emit_billing_invoice_delivery_delayed(
        &Context::new(),
        &Logger::new(&NoopLoggerProvider::new(), Default::default()),
        "invoice delivery delayed",
        [event::BillingInvoiceDeliveryDelayedOption::Severity(
            Severity::Debug,
        )],
    );
}
