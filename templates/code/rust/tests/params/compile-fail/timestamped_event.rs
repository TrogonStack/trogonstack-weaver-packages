fn invalid<S: opentelemetry::trace::Span>(
    span: &mut generated_semconv::trace::BillingInvoiceIssue<S>,
) {
    span.add_event_with_timestamp("retry", std::time::SystemTime::now());
}

fn main() {}
