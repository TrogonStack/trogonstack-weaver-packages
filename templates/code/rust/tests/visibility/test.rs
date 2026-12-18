use generated_semconv::{
    attribute::WorkerId, event, logger::Logger, meter::Meter, metric, trace, tracer::Tracer,
};
use opentelemetry::{
    logs::NoopLoggerProvider, metrics::noop::NoopMeterProvider, trace::noop::NoopTracerProvider,
    Context,
};

#[test]
fn callers_can_use_the_selected_signals_after_vendor_prefix_removal() {
    let context = Context::new();
    let logger = Logger::new(&NoopLoggerProvider::new(), Default::default());
    let meter = Meter::new(&NoopMeterProvider::new(), Default::default());
    let tracer = Tracer::new(&NoopTracerProvider::new(), Default::default());

    event::emit_worker_tick(&context, &logger, WorkerId::from("worker-1"), []);
    metric::WorkerCount::new(&meter).add(1, WorkerId::from("worker-1"));
    let _observer = metric::WorkerCountObservable::new(&meter, |count| {
        count.observe(1, WorkerId::from("worker-1"));
    });
    trace::start_probe_run(&context, &tracer, "run".into()).end();
}
