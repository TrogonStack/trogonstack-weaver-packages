use generated_semconv::{attribute::BillingCurrency, event, logger::Logger};
use opentelemetry::{logs::NoopLoggerProvider, Context};

fn main() {
    let logger = Logger::new(&NoopLoggerProvider::new(), Default::default());
    event::emit_billing_invoice_delivery_delayed(
        &Context::new(),
        &logger,
        BillingCurrency::from("USD"),
        [],
    );
}
