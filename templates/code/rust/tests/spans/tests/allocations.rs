use generated_semconv::{attribute, trace, tracer};
use opentelemetry::trace::noop::NoopTracerProvider;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct CountingAllocator;
thread_local! {
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}
fn record_allocation() {
    let _ = ALLOCATIONS.try_with(|count| {
        if let Some(value) = count.get() {
            count.set(Some(value + 1));
        }
    });
}
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record_allocation();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        record_allocation();
        unsafe { System.realloc(ptr, layout, size) }
    }
}
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
fn allocations<T>(operation: impl FnOnce() -> T) -> (T, usize) {
    ALLOCATIONS.with(|count| count.set(Some(0)));
    let value = operation();
    let count = ALLOCATIONS.with(|count| count.replace(None).unwrap());
    (value, count)
}
#[test]
fn fixed_scope_identity_has_no_generated_heap_allocations() {
    let (_, count) = allocations(|| {
        tracer::Tracer::new(
            &NoopTracerProvider::new(),
            generated_semconv::options::InstrumentationOptions::default(),
        )
    });
    assert_eq!(count, 0);
}
#[test]
fn derived_name_only_allocates_output_and_attribute_vector() {
    let tracer = tracer::Tracer::new(&NoopTracerProvider::new(), Default::default());
    let context = opentelemetry::Context::new();
    let host = attribute::WorkerHostName::from("worker-1");
    let port = attribute::WorkerHostPort::from(8080);
    let (_, count) =
        allocations(|| trace::start_myapp_task_dispatch(
            &context,
            &tracer,
            trace::MyappTaskDispatchName::ByWorker,
            host,
            port,
            [],
        ));
    assert_eq!(count, 2);
}

#[test]
fn literal_fallback_name_only_allocates_the_attribute_vector() {
    let tracer = tracer::Tracer::new(&NoopTracerProvider::new(), Default::default());
    let context = opentelemetry::Context::new();
    let host = attribute::WorkerHostName::from("");
    let port = attribute::WorkerHostPort::from(8080);
    let (_, count) =
        allocations(|| trace::start_myapp_task_dispatch(
            &context,
            &tracer,
            trace::MyappTaskDispatchName::Fallback,
            host,
            port,
            [],
        ));
    assert_eq!(count, 1);
}

#[test]
fn extreme_float_names_do_not_reallocate_the_output() {
    let tracer = tracer::Tracer::new(&NoopTracerProvider::new(), Default::default());
    let context = opentelemetry::Context::new();
    for value in [f64::MAX, -f64::from_bits(1)] {
        let attribute = attribute::MyappNumberValue::from(value);
        let (_, count) = allocations(|| trace::start_myapp_name_float(&context, &tracer, trace::MyappNameFloatName::ByValue, attribute));
        assert_eq!(count, 2);
    }
}
#[test]
fn long_owned_string_names_do_not_clone_or_reallocate() {
    let tracer = tracer::Tracer::new(&NoopTracerProvider::new(), Default::default());
    let context = opentelemetry::Context::new();
    let host = attribute::WorkerHostName::from("worker".repeat(1000));
    let port = attribute::WorkerHostPort::from(8080);
    let (_, count) =
        allocations(|| trace::start_myapp_task_dispatch(
            &context,
            &tracer,
            trace::MyappTaskDispatchName::ByWorker,
            host,
            port,
            [],
        ));
    assert_eq!(count, 2);
}
#[test]
fn array_names_only_allocate_output_and_builder_attributes() {
    let tracer = tracer::Tracer::new(&NoopTracerProvider::new(), Default::default());
    let context = opentelemetry::Context::new();
    let flags = attribute::MyappArrayFlags::from(vec![true, false]);
    let indices = attribute::MyappArrayIndices::from(vec![-1, 2]);
    let samples = attribute::MyappArraySamples::from(vec![f64::MAX, -f64::from_bits(1)]);
    let tags = attribute::MyappArrayTags::from(vec![
        opentelemetry::StringValue::from("a"),
        opentelemetry::StringValue::from("b"),
    ]);
    let (_, count) = allocations(|| {
        trace::start_myapp_name_arrays(&context, &tracer, trace::MyappNameArraysName::ByValues, flags, indices, samples, tags)
    });
    assert_eq!(count, 2);
}

#[test]
fn untemplated_names_move_or_borrow_without_heap_allocations() {
    let tracer = tracer::Tracer::new(&NoopTracerProvider::new(), Default::default());
    let context = opentelemetry::Context::new();
    for name in [
        trace::MyappNameStaticName::default(),
        trace::MyappNameStaticName::from("explicit static"),
        trace::MyappNameStaticName::from(String::from("owned dynamic")),
    ] {
        let (_, count) = allocations(|| trace::start_myapp_name_static(&context, &tracer, name));
        assert_eq!(count, 0);
    }
}

#[test]
fn scope_attributes_move_without_cloning() {
    let scope = generated_semconv::scope::Scope {
        attributes: vec![opentelemetry::KeyValue::new("scope.kind", "worker")],
    };
    let (_, count) = allocations(|| {
        tracer::Tracer::new(
            &NoopTracerProvider::new(),
            generated_semconv::options::InstrumentationOptions { scope },
        )
    });
    assert_eq!(count, 0);
}
