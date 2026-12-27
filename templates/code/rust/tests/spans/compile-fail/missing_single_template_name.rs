use generated_semconv::{attribute, trace, tracer};
use opentelemetry::trace::noop::NoopTracerProvider;

fn main() {
    trace::start_myapp_name_apostrophe(
        &opentelemetry::Context::new(),
        &tracer::Tracer::new(&NoopTracerProvider::new(), Default::default()),
        attribute::WorkerHostPort::from(8080),
    );
}
