fn invalid<S: opentelemetry::trace::Span>(
    span: &mut generated_semconv::trace::BillingInvoiceIssue<S>,
) {
    span.record_error(&std::io::Error::other("failed"));
}

fn main() {}
