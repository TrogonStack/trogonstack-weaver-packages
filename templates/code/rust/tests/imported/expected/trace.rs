#![allow(deprecated)]
use ::opentelemetry::trace::TraceContextExt as _;

pub mod active {
    use ::opentelemetry::{context::FutureExt as _, trace::TraceContextExt as _, Context, KeyValue};
    use ::std::{future::Future, marker::PhantomData, ops::AsyncFnOnce};

    #[repr(transparent)]
    pub struct ActiveSpan<A> {
        context: Context,
        attributes: PhantomData<fn() -> A>,
    }

    impl<A> ActiveSpan<A> {
        pub fn set_status(&self, status: ::opentelemetry::trace::Status) {
            self.context.span().set_status(status);
        }
    }

    impl<A: Into<KeyValue>> ActiveSpan<A> {
        pub fn set_attributes(&self, attributes: impl IntoIterator<Item = A>) {
            for attribute in attributes {
                self.context.span().set_attribute(attribute.into());
            }
        }
    }

    impl<A> Drop for ActiveSpan<A> {
        fn drop(&mut self) {
            self.context.span().end();
        }
    }

    pub(super) fn run<A, R>(context: Context, operation: impl AsyncFnOnce(&ActiveSpan<A>) -> R) -> impl Future<Output = R> {
        let active = ActiveSpan { context: context.clone(), attributes: PhantomData };
        async move { operation(&active).await }.with_context(context)
    }
}

mod span_name {
    use ::std::fmt::Write as _;

    #[repr(Rust)]
    pub(super) enum Part<'a> {
        Text(&'static str),
        Attribute(&'a ::opentelemetry::Value),
    }

    pub(super) fn render(parts: &[Part<'_>]) -> ::std::borrow::Cow<'static, str> {
        let capacity = parts.iter().map(|part| match part {
            Part::Text(text) => text.len(),
            Part::Attribute(value) => length(value),
        }).sum();
        let mut name = String::with_capacity(capacity);
        for part in parts {
            match part {
                Part::Text(text) => name.push_str(text),
                Part::Attribute(value) => write!(&mut name, "{value}").expect("writing a span name to String cannot fail"),
            }
        }
        ::std::borrow::Cow::Owned(name)
    }

    // Reserve space for full decimal notation, including subnormal doubles.
    fn length(value: &::opentelemetry::Value) -> usize {
        use ::opentelemetry::{Array, Value};
        match value {
            Value::String(text) => text.as_str().len(),
            Value::I64(_) => 20,
            Value::F64(_) => 328,
            Value::Bool(_) => 5,
            Value::Array(Array::String(values)) => values.iter().map(|value| value.as_str().len() + 3).sum::<usize>() + 2,
            Value::Array(Array::I64(values)) => values.len() * 21 + 2,
            Value::Array(Array::F64(values)) => values.len() * 328 + 2,
            Value::Array(Array::Bool(values)) => values.len() * 6 + 2,
            _ => 0,
        }
    }
}

/// The name template a `edge.upstream.methods` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum EdgeUpstreamMethodsName {
    /// `{http.request.method_list}`
    ByMethods,
}
/// A request named from attempted methods.
#[repr(transparent)]
pub struct EdgeUpstreamMethods<S> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> EdgeUpstreamMethods<S> {
    /// Run with this span current on every poll and end it on completion or cancellation.
    pub fn in_scope<F, R>(self, parent: &::opentelemetry::Context, operation: F) -> impl ::std::future::Future<Output = R> + use<S, F, R>
    where
        S: Send + Sync + 'static,
        F: ::std::ops::AsyncFnOnce(&active::ActiveSpan<::std::convert::Infallible>) -> R,
    {
        active::run(self.into_context(parent), operation)
    }
    pub fn into_context(self, parent: &::opentelemetry::Context) -> ::opentelemetry::Context
    where S: Send + Sync + 'static,
    {
        parent.with_span(self.span)
    }
    pub fn span_context(&self) -> &::opentelemetry::trace::SpanContext { ::opentelemetry::trace::Span::span_context(&self.span) }
    pub fn is_recording(&self) -> bool { ::opentelemetry::trace::Span::is_recording(&self.span) }
    pub fn end(&mut self) { ::opentelemetry::trace::Span::end(&mut self.span); }
    pub fn end_with_timestamp(&mut self, timestamp: ::std::time::SystemTime) { ::opentelemetry::trace::Span::end_with_timestamp(&mut self.span, timestamp); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl EdgeUpstreamMethods<()> {
    pub const NAME: &'static str = "edge.upstream.methods";
}

pub fn r#start_edge_upstream_methods<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: EdgeUpstreamMethodsName, r#http_request_method_list: Vec<::opentelemetry::StringValue>) -> EdgeUpstreamMethods<T::Span> {
    let mut attributes = ::std::vec::Vec::with_capacity(1);
    attributes.extend([::opentelemetry::KeyValue::new("http.request.method_list", ::opentelemetry::Value::Array(::opentelemetry::Array::String(r#http_request_method_list)))]);
    let name = match name {
        EdgeUpstreamMethodsName::ByMethods => {
            span_name::render(&[span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Client, attributes);
    EdgeUpstreamMethods { span }
}
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum EdgeUpstreamRequestStartAttr {
    /// Conditionally required: If the request failed.
    ErrorType(::opentelemetry::StringValue),
    HttpRequestMethodList(Vec<::opentelemetry::StringValue>),
}

impl From<EdgeUpstreamRequestStartAttr> for ::opentelemetry::KeyValue {
    fn from(value: EdgeUpstreamRequestStartAttr) -> Self {
        match value {
            EdgeUpstreamRequestStartAttr::ErrorType(value) => ::opentelemetry::KeyValue::new("error.type", value),
            EdgeUpstreamRequestStartAttr::HttpRequestMethodList(value) => ::opentelemetry::KeyValue::new("http.request.method_list", ::opentelemetry::Value::Array(::opentelemetry::Array::String(value))),
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Debug)]
pub enum EdgeUpstreamRequestAttr {
    HttpRequestMethodList(Vec<::opentelemetry::StringValue>),
}

impl From<EdgeUpstreamRequestAttr> for EdgeUpstreamRequestStartAttr {
    fn from(value: EdgeUpstreamRequestAttr) -> Self {
        match value {
            EdgeUpstreamRequestAttr::HttpRequestMethodList(value) => Self::HttpRequestMethodList(value),
        }
    }
}

impl From<EdgeUpstreamRequestAttr> for ::opentelemetry::KeyValue {
    fn from(value: EdgeUpstreamRequestAttr) -> Self {
        EdgeUpstreamRequestStartAttr::from(value).into()
    }
}
/// The name template a `edge.upstream.request` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum EdgeUpstreamRequestName {
    /// `{server.address}:{server.port}`
    ByServer,
}
/// A request to an upstream server.
#[repr(transparent)]
pub struct EdgeUpstreamRequest<S> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> EdgeUpstreamRequest<S> {
    /// Run with this span current on every poll and end it on completion or cancellation.
    pub fn in_scope<F, R>(self, parent: &::opentelemetry::Context, operation: F) -> impl ::std::future::Future<Output = R> + use<S, F, R>
    where
        S: Send + Sync + 'static,
        F: ::std::ops::AsyncFnOnce(&active::ActiveSpan<EdgeUpstreamRequestAttr>) -> R,
    {
        active::run(self.into_context(parent), operation)
    }
    pub fn into_context(self, parent: &::opentelemetry::Context) -> ::opentelemetry::Context
    where S: Send + Sync + 'static,
    {
        parent.with_span(self.span)
    }
    pub fn span_context(&self) -> &::opentelemetry::trace::SpanContext { ::opentelemetry::trace::Span::span_context(&self.span) }
    pub fn is_recording(&self) -> bool { ::opentelemetry::trace::Span::is_recording(&self.span) }
    pub fn end(&mut self) { ::opentelemetry::trace::Span::end(&mut self.span); }
    pub fn end_with_timestamp(&mut self, timestamp: ::std::time::SystemTime) { ::opentelemetry::trace::Span::end_with_timestamp(&mut self.span, timestamp); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = EdgeUpstreamRequestAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(EdgeUpstreamRequestStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = EdgeUpstreamRequestAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(EdgeUpstreamRequestStartAttr::from(attribute))); }
    }
}

impl EdgeUpstreamRequest<()> {
    pub const NAME: &'static str = "edge.upstream.request";
}

pub fn r#start_edge_upstream_request<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: EdgeUpstreamRequestName, r#server_address: ::opentelemetry::StringValue, r#server_port: i64, options: impl IntoIterator<Item = EdgeUpstreamRequestStartAttr>) -> EdgeUpstreamRequest<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(2 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::new("server.address", r#server_address), ::opentelemetry::KeyValue::new("server.port", r#server_port)]);
    let name = match name {
        EdgeUpstreamRequestName::ByServer => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Attribute(&attributes[0].value), span_name::Part::Text(":"), span_name::Part::Attribute(&attributes[1].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Client, attributes);
    EdgeUpstreamRequest { span }
}
