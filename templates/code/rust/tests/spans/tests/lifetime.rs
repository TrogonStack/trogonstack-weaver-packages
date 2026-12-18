use generated_semconv::{attribute, trace, tracer::Tracer};
use opentelemetry::{
    trace::{Status, TraceContextExt},
    Context, KeyValue,
};
use opentelemetry_sdk::trace::{InMemorySpanExporter, SdkTracerProvider};
use std::{
    future::{pending, poll_fn, Future},
    panic::{catch_unwind, AssertUnwindSafe},
    pin::Pin,
    task::{Context as TaskContext, Poll, Waker},
};

fn poll<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut TaskContext::from_waker(Waker::noop()))
}

fn assert_spawnable<T: Future + Send + 'static>(_: &T) {}

#[test]
fn each_poll_activates_the_span_and_completion_exports_late_attributes_once() {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let tracer = Tracer::new(&provider, Default::default());
    let parent = Context::new().with_value(42_u64);
    let span = trace::start_myapp_task_run(
        &parent,
        &tracer,
        trace::MyappTaskRunName::ByState,
        attribute::MyappTaskState::Queued,
        [],
    );
    let id = span.span_context().clone();
    let ambient = Context::current().span().span_context().clone();
    let expected = id.clone();
    let mut task = Box::pin(span.in_scope(&parent, async move |active| {
        let before = Context::current();
        assert_eq!(before.span().span_context(), &expected);
        assert_eq!(before.get::<u64>(), Some(&42));
        let mut first = true;
        let task_id = poll_fn(|cx| {
            if std::mem::take(&mut first) {
                cx.waker().wake_by_ref();
                Poll::Pending
            } else {
                Poll::Ready(attribute::MyappTaskId::from("task-1"))
            }
        })
        .await;
        assert_eq!(Context::current().span().span_context(), &expected);
        active.set_attributes([trace::MyappTaskRunAttr::TaskId(task_id)]);
        active.set_status(Status::Ok);
        before
    }));
    assert_spawnable(&task);
    assert!(poll(task.as_mut()).is_pending());
    assert_eq!(Context::current().span().span_context(), &ambient);
    assert!(exporter.get_finished_spans().unwrap().is_empty());
    let Poll::Ready(retained) = poll(task.as_mut()) else {
        panic!("expected the task to complete on the second poll");
    };
    assert_eq!(Context::current().span().span_context(), &ambient);
    assert!(!retained.span().is_recording());
    let spans = exporter.get_finished_spans().unwrap();
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].span_context, id);
    assert_eq!(spans[0].status, Status::Ok);
    assert!(spans[0]
        .attributes
        .contains(&KeyValue::new("myapp.task.id", "task-1")));
    drop(retained);
    drop(task);
    assert_eq!(exporter.get_finished_spans().unwrap().len(), 1);
}

#[test]
fn cancellation_and_unwinding_end_the_span_even_with_retained_contexts() {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let tracer = Tracer::new(&provider, Default::default());
    let parent = Context::new();
    let ambient = Context::current().span().span_context().clone();
    let start = |name: &'static str| trace::start_myapp_name_static(&parent, &tracer, name.into());
    drop(start("unpolled").in_scope(&parent, async |_| {}));

    let mut retained = Vec::new();
    let mut cancelled = Box::pin(start("cancelled").in_scope(&parent, async |_| {
        retained.push(Context::current());
        pending::<()>().await;
    }));
    assert!(poll(cancelled.as_mut()).is_pending());
    drop(cancelled);
    let mut panicked = Box::pin(start("panicked").in_scope(&parent, async |_| {
        retained.push(Context::current());
        panic!("cancelled by panic");
    }));
    assert!(catch_unwind(AssertUnwindSafe(|| poll(panicked.as_mut()))).is_err());
    drop(panicked);
    assert_eq!(Context::current().span().span_context(), &ambient);
    assert_eq!(retained.len(), 2);
    assert!(retained.iter().all(|cx| !cx.span().is_recording()));
    let spans = exporter.get_finished_spans().unwrap();
    let names: Vec<_> = spans.iter().map(|s| s.name.as_ref()).collect();
    assert_eq!(names, ["unpolled", "cancelled", "panicked"]);
    drop(retained);
    assert_eq!(exporter.get_finished_spans().unwrap().len(), 3);
}
