use super::options::InstrumentationOptions;

#[repr(transparent)]
#[derive(Clone, Debug)]
pub struct Logger<L: opentelemetry::logs::Logger>(L);

impl<L: opentelemetry::logs::Logger> Logger<L> {
    pub fn new<P: opentelemetry::logs::LoggerProvider<Logger = L> + ?Sized>(provider: &P, options: InstrumentationOptions) -> Self {
        Self(provider.logger_with_scope(options.scope.into()))
    }
    pub(super) fn inner(&self) -> &L { &self.0 }
}
