#![allow(deprecated)]
/// Number of ticks.
#[repr(transparent)]
#[derive(Clone)]
pub(crate) struct ProbeCount {
    instrument: ::opentelemetry::metrics::Counter<u64>,
}

impl ProbeCount {
    pub const NAME: &'static str = "acme.probe.count";

    pub fn new(meter: &super::meter::Meter) -> Self {
        let instrument = meter.inner().u64_counter(Self::NAME)
            .with_description("Number of ticks.")
            .with_unit("{tick}")
            .build();
        Self { instrument }
    }
    pub fn add(&self, value: u64) {
        let attributes = [];
        self.instrument.add(value, &attributes);
    }
}
#[repr(transparent)]
pub(crate) struct ProbeCountObserver<'a> {
    observer: &'a dyn ::opentelemetry::metrics::AsyncInstrument<u64>,
}

impl ProbeCountObserver<'_> {
    pub fn observe(&self, value: u64) {
        let attributes = [];
        self.observer.observe(value, &attributes);
    }
}

#[repr(transparent)]
#[derive(Clone)]
pub(crate) struct ProbeCountObservable {
    _instrument: ::opentelemetry::metrics::ObservableCounter<u64>,
}

impl ProbeCountObservable {
    pub const NAME: &'static str = ProbeCount::NAME;

    pub fn new(meter: &super::meter::Meter, callback: impl Fn(ProbeCountObserver<'_>) + Send + Sync + 'static) -> Self {
        let instrument = meter.inner().u64_observable_counter(Self::NAME)
            .with_description("Number of ticks.")
            .with_unit("{tick}")
            .with_callback(move |observer| callback(ProbeCountObserver { observer }))
            .build();
        Self { _instrument: instrument }
    }
}
/// Number of ticks received by a worker.
#[repr(transparent)]
#[derive(Clone)]
pub struct WorkerCount {
    instrument: ::opentelemetry::metrics::Counter<u64>,
}

impl WorkerCount {
    pub const NAME: &'static str = "acme.probe.count";

    pub fn new(meter: &super::meter::Meter) -> Self {
        let instrument = meter.inner().u64_counter(Self::NAME)
            .with_description("Number of ticks.")
            .with_unit("{tick}")
            .build();
        Self { instrument }
    }
    pub fn add(&self, value: u64, r#worker_id: super::attribute::WorkerId) {
        let attributes = [::opentelemetry::KeyValue::from(r#worker_id)];
        self.instrument.add(value, &attributes);
    }
}
#[repr(transparent)]
pub struct WorkerCountObserver<'a> {
    observer: &'a dyn ::opentelemetry::metrics::AsyncInstrument<u64>,
}

impl WorkerCountObserver<'_> {
    pub fn observe(&self, value: u64, r#worker_id: super::attribute::WorkerId) {
        let attributes = [::opentelemetry::KeyValue::from(r#worker_id)];
        self.observer.observe(value, &attributes);
    }
}

#[repr(transparent)]
#[derive(Clone)]
pub struct WorkerCountObservable {
    _instrument: ::opentelemetry::metrics::ObservableCounter<u64>,
}

impl WorkerCountObservable {
    pub const NAME: &'static str = WorkerCount::NAME;

    pub fn new(meter: &super::meter::Meter, callback: impl Fn(WorkerCountObserver<'_>) + Send + Sync + 'static) -> Self {
        let instrument = meter.inner().u64_observable_counter(Self::NAME)
            .with_description("Number of ticks.")
            .with_unit("{tick}")
            .with_callback(move |observer| callback(WorkerCountObserver { observer }))
            .build();
        Self { _instrument: instrument }
    }
}
