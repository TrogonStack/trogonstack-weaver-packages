use generated_semconv::{event, logger::Logger};
use opentelemetry::{logs::Severity, Context};

fn main() {
    event::emit_billing_invoice_delivery_delayed(
        &Context::new(),
        &Logger::default(),
        "invoice delivery delayed",
        [event::BillingInvoiceDeliveryDelayedOption::Severity(
            Severity::Debug,
        )],
    );
}
