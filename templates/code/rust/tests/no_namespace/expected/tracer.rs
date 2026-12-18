use super::options::InstrumentationOptions;
use ::opentelemetry::trace::{Link, SpanContext, SpanKind};
use ::opentelemetry::{Context, KeyValue};
use ::std::time::SystemTime;

#[derive(Clone, Debug)]
pub struct SpanStart<'a> {
    parent: &'a Context,
    start_time: Option<SystemTime>,
    links: Vec<Link>,
}

impl<'a> SpanStart<'a> {
    pub fn new(parent: &'a Context) -> Self {
        Self { parent, start_time: None, links: Vec::new() }
    }

    pub fn with_start_time(mut self, timestamp: SystemTime) -> Self {
        self.start_time = Some(timestamp);
        self
    }

    pub fn with_link(mut self, context: SpanContext) -> Self {
        self.links.push(Link::with_context(context));
        self
    }
}

impl<'a> From<&'a Context> for SpanStart<'a> {
    fn from(parent: &'a Context) -> Self { Self::new(parent) }
}

#[derive(Clone, Debug)]
pub struct Tracer<T: opentelemetry::trace::Tracer = opentelemetry::trace::noop::NoopTracer>(T);

impl<T: opentelemetry::trace::Tracer> Tracer<T> {
    pub fn new<P: opentelemetry::trace::TracerProvider<Tracer = T> + ?Sized>(provider: &P, options: InstrumentationOptions) -> Self {
        let tracer = provider.tracer_with_scope(options.scope.into());
        Self(tracer)
    }
    pub(super) fn inner(&self) -> &T { &self.0 }

    pub(super) fn start<'a>(
        &self,
        context: impl Into<SpanStart<'a>>,
        name: impl Into<::std::borrow::Cow<'static, str>>,
        kind: SpanKind,
        attributes: impl IntoIterator<Item = KeyValue>,
    ) -> T::Span {
        let start = context.into();
        let mut builder = self.0.span_builder(name).with_kind(kind).with_attributes(attributes);
        if let Some(timestamp) = start.start_time {
            builder = builder.with_start_time(timestamp);
        }
        if !start.links.is_empty() {
            builder = builder.with_links(start.links);
        }
        builder.start_with_context(&self.0, start.parent)
    }
}

impl Default for Tracer {
    fn default() -> Self { Self::new(&opentelemetry::trace::noop::NoopTracerProvider::new(), InstrumentationOptions::default()) }
}
