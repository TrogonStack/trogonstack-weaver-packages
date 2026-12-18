use crate::{
    attribute::WorkerId, event, logger::Logger, meter::Meter, metric, trace, tracer::Tracer,
};
use opentelemetry::{
    logs::NoopLoggerProvider, metrics::noop::NoopMeterProvider, trace::noop::NoopTracerProvider,
    Context,
};

#[test]
fn private_bases_and_refinements_remain_callable_in_their_defining_crate() {
    let context = Context::new();
    let logger = Logger::new(&NoopLoggerProvider::new(), Default::default());
    let meter = Meter::new(&NoopMeterProvider::new(), Default::default());
    let tracer = Tracer::new(&NoopTracerProvider::new(), Default::default());

    event::emit_probe_tick(&context, &logger, []);
    metric::ProbeCount::new(&meter).add(1);
    let _observer = metric::ProbeCountObservable::new(&meter, |count| count.observe(1));
    trace::start_worker_run(&context, &tracer, "run".into(), WorkerId::from("worker-1")).end();
}
