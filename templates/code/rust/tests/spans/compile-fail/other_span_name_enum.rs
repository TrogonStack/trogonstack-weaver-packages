use generated_semconv::{attribute, trace, tracer};
use opentelemetry::trace::noop::NoopTracerProvider;

fn main() {
    trace::start_myapp_task_retry(
        &opentelemetry::Context::new(),
        &tracer::Tracer::new(&NoopTracerProvider::new(), Default::default()),
        trace::MyappTaskRunName::ByState,
        attribute::MyappTaskState::Queued,
        [],
    );
}
