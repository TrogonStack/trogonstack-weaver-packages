use generated_semconv::{attribute, trace, tracer::Tracer};
use opentelemetry::trace::noop::NoopTracerProvider;

fn main() {
    let tracer = Tracer::new(&NoopTracerProvider::new(), Default::default());
    let parent = opentelemetry::Context::new();
    let span = trace::start_myapp_task_dispatch(
        &parent,
        &tracer,
        trace::MyappTaskDispatchName::ByWorker,
        attribute::WorkerHostName::from("worker-1"),
        attribute::WorkerHostPort::from(8080),
        [],
    );
    drop(span.in_scope(&parent, async |active| {
        active.set_attributes([trace::MyappTaskDispatchStartAttr::TaskId(
            attribute::MyappTaskId::from("task-1"),
        )]);
    }));
}
