use super::options::InstrumentationOptions;

#[repr(transparent)]
#[derive(Clone, Debug)]
pub struct Meter(opentelemetry::metrics::Meter);

impl Meter {
    pub fn new<P: opentelemetry::metrics::MeterProvider + ?Sized>(provider: &P, options: InstrumentationOptions) -> Self {
        let meter = provider.meter_with_scope(options.scope.into());
        Self(meter)
    }
    pub(super) fn inner(&self) -> &opentelemetry::metrics::Meter { &self.0 }
}
