fn invalid<A>(span: &generated_semconv::trace::active::ActiveSpan<A>) {
    span.record_error(&std::io::Error::other("failed"));
}

fn main() {}
