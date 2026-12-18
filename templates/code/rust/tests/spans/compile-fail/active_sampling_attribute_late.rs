use generated_semconv::{attribute, trace};
fn main() {
    let parent = opentelemetry::Context::new();
    let span = trace::MyappTaskDispatch::default();
    drop(span.in_scope(&parent, async |active| {
        active.set_attributes([trace::MyappTaskDispatchStartAttr::TaskId(
            attribute::MyappTaskId::from("task-1"),
        )]);
    }));
}
