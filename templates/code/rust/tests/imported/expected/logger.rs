use super::options::InstrumentationOptions;
use ::opentelemetry::logs::Severity;

#[derive(Clone, Debug)]
pub struct Logger<L: opentelemetry::logs::Logger = <opentelemetry::logs::NoopLoggerProvider as opentelemetry::logs::LoggerProvider>::Logger> {
    inner: L,
    minimum_severity: Severity,
}

impl<L: opentelemetry::logs::Logger> Logger<L> {
    pub fn new<P: opentelemetry::logs::LoggerProvider<Logger = L> + ?Sized>(provider: &P, options: InstrumentationOptions) -> Self {
        Self {
            inner: provider.logger_with_scope(options.scope.into()),
            minimum_severity: Severity::Trace,
        }
    }

    /// Skip events below this severity before consulting the provider. Defaults to Trace.
    #[must_use]
    pub fn with_minimum_severity(mut self, minimum: Severity) -> Self {
        self.minimum_severity = minimum;
        self
    }

    pub(super) fn event_enabled(&self, severity: Severity, name: &'static str) -> bool {
        severity >= self.minimum_severity && self.inner.event_enabled(severity, "", Some(name))
    }

    pub(super) fn inner(&self) -> &L { &self.inner }
}

impl Default for Logger {
    fn default() -> Self { Self::new(&opentelemetry::logs::NoopLoggerProvider::new(), InstrumentationOptions::default()) }
}
