use generated_semconv::{trace, tracer};
use opentelemetry::trace::noop::NoopTracerProvider;

fn main() {
    trace::start_myapp_task_dispatch(
        &opentelemetry::Context::new(),
        &tracer::Tracer::new(&NoopTracerProvider::new(), Default::default()),
        trace::MyappTaskDispatchName::ByWorker,
        [],
    );
}
