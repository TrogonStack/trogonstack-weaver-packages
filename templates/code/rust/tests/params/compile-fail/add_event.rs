fn invalid<S: opentelemetry::trace::Span>(
    span: &mut generated_semconv::trace::BillingInvoiceIssue<S>,
) {
    span.add_event("retry");
}

fn main() {}
