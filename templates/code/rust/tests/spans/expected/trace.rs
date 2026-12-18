#![allow(deprecated)]
use ::opentelemetry::trace::{TraceContextExt as _, Tracer as _};

pub mod active {
    use ::opentelemetry::{context::FutureExt as _, trace::TraceContextExt as _, Context, KeyValue};
    use ::std::{future::Future, marker::PhantomData, ops::AsyncFnOnce};

    pub struct ActiveSpan<A> {
        context: Context,
        attributes: PhantomData<fn() -> A>,
    }

    impl<A> ActiveSpan<A> {
        pub fn set_status(&self, status: ::opentelemetry::trace::Status) {
            self.context.span().set_status(status);
        }

        pub fn record_error(&self, error: &dyn ::std::error::Error) {
            self.context.span().record_error(error);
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

    pub(super) enum Part {
        Text(&'static str),
        Attribute(&'static str),
        Enum(&'static str),
    }

    pub(super) fn select(attributes: &[::opentelemetry::KeyValue], fallback: &'static str, templates: &[&[Part]]) -> ::std::borrow::Cow<'static, str> {
        for template in templates {
            let Some(capacity) = capacity(attributes, template) else { continue };
            let mut name = String::with_capacity(capacity);
            for part in *template {
                match part {
                    Part::Text(text) => name.push_str(text),
                    Part::Attribute(key) | Part::Enum(key) => {
                        if let Some(value) = value(attributes, key) {
                            write!(&mut name, "{value}").expect("writing a span name to String cannot fail");
                        }
                    }
                }
            }
            return ::std::borrow::Cow::Owned(name);
        }
        ::std::borrow::Cow::Borrowed(fallback)
    }

    fn value<'a>(attributes: &'a [::opentelemetry::KeyValue], key: &str) -> Option<&'a ::opentelemetry::Value> {
        attributes.iter().rev().find(|attribute| attribute.key.as_str() == key).map(|attribute| &attribute.value)
    }

    fn capacity(attributes: &[::opentelemetry::KeyValue], template: &[Part]) -> Option<usize> {
        template.iter().try_fold(0, |capacity, part| {
            let length = match part {
                Part::Text(text) => text.len(),
                Part::Attribute(key) => length(value(attributes, key)?)?,
                Part::Enum(key) => match value(attributes, key)? {
                    ::opentelemetry::Value::String(text) if text.as_str() == "_OTHER" => return None,
                    value => length(value)?,
                },
            };
            Some(capacity + length)
        })
    }

    fn length(value: &::opentelemetry::Value) -> Option<usize> {
        use ::opentelemetry::{Array, Value};
        match value {
            Value::String(text) if text.as_str().is_empty() => None,
            Value::String(text) => Some(text.as_str().len()),
            Value::I64(_) => Some(20),
            Value::F64(_) => Some(328),
            Value::Bool(_) => Some(5),
            Value::Array(Array::String(values)) if values.is_empty() => None,
            Value::Array(Array::String(values)) => Some(values.iter().map(|value| value.as_str().len() + 3).sum::<usize>() + 2),
            Value::Array(Array::I64(values)) => (!values.is_empty()).then(|| values.len() * 21 + 2),
            Value::Array(Array::F64(values)) => (!values.is_empty()).then(|| values.len() * 328 + 2),
            Value::Array(Array::Bool(values)) => (!values.is_empty()).then(|| values.len() * 6 + 2),
            _ => Some(0),
        }
    }
}

/// Synthetic escaped name.
pub struct MyappNameApostrophe<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappNameApostrophe<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameApostrophe {
    pub const NAME: &'static str = "myapp.name.apostrophe";
}

impl Default for MyappNameApostrophe {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the first of these templates whose attributes are all set and not empty: `'{worker.host.port}`. Otherwise it is named `myapp.name.apostrophe`.
pub fn r#start_myapp_name_apostrophe<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameApostrophe<T::Span> {
    let attributes: ::std::vec::Vec<::opentelemetry::KeyValue> = [::opentelemetry::KeyValue::from(r#worker_host_port)].into_iter().collect();
    let name = span_name::select(&attributes, "myapp.name.apostrophe", &[
        &[span_name::Part::Text("\u{0027}"), span_name::Part::Attribute("worker.host.port")],
    ]);
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameApostrophe { span }
}
/// A span named from array values.
pub struct MyappNameArrays<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappNameArrays<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameArrays {
    pub const NAME: &'static str = "myapp.name.arrays";
}

impl Default for MyappNameArrays {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the first of these templates whose attributes are all set and not empty: `{myapp.array.tags}:{myapp.array.indices}:{myapp.array.samples}:{myapp.array.flags}`. Otherwise it is named `myapp.name.arrays`.
pub fn r#start_myapp_name_arrays<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, r#myapp_array_flags: super::attribute::MyappArrayFlags, r#myapp_array_indices: super::attribute::MyappArrayIndices, r#myapp_array_samples: super::attribute::MyappArraySamples, r#myapp_array_tags: super::attribute::MyappArrayTags) -> MyappNameArrays<T::Span> {
    let attributes: ::std::vec::Vec<::opentelemetry::KeyValue> = [::opentelemetry::KeyValue::from(r#myapp_array_flags), ::opentelemetry::KeyValue::from(r#myapp_array_indices), ::opentelemetry::KeyValue::from(r#myapp_array_samples), ::opentelemetry::KeyValue::from(r#myapp_array_tags)].into_iter().collect();
    let name = span_name::select(&attributes, "myapp.name.arrays", &[
        &[span_name::Part::Attribute("myapp.array.tags"), span_name::Part::Text(":"), span_name::Part::Attribute("myapp.array.indices"), span_name::Part::Text(":"), span_name::Part::Attribute("myapp.array.samples"), span_name::Part::Text(":"), span_name::Part::Attribute("myapp.array.flags")],
    ]);
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameArrays { span }
}
/// Synthetic escaped name.
pub struct MyappNameBackslash<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappNameBackslash<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameBackslash {
    pub const NAME: &'static str = "myapp.name.backslash";
}

impl Default for MyappNameBackslash {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the first of these templates whose attributes are all set and not empty: `\{worker.host.port}`. Otherwise it is named `myapp.name.backslash`.
pub fn r#start_myapp_name_backslash<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameBackslash<T::Span> {
    let attributes: ::std::vec::Vec<::opentelemetry::KeyValue> = [::opentelemetry::KeyValue::from(r#worker_host_port)].into_iter().collect();
    let name = span_name::select(&attributes, "myapp.name.backslash", &[
        &[span_name::Part::Text("\\"), span_name::Part::Attribute("worker.host.port")],
    ]);
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameBackslash { span }
}
/// Synthetic escaped name.
pub struct MyappNameControl<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappNameControl<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameControl {
    pub const NAME: &'static str = "myapp.name.control";
}

impl Default for MyappNameControl {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the first of these templates whose attributes are all set and not empty: `\b{worker.host.port}`. Otherwise it is named `myapp.name.control`.
pub fn r#start_myapp_name_control<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameControl<T::Span> {
    let attributes: ::std::vec::Vec<::opentelemetry::KeyValue> = [::opentelemetry::KeyValue::from(r#worker_host_port)].into_iter().collect();
    let name = span_name::select(&attributes, "myapp.name.control", &[
        &[span_name::Part::Text("\u{0008}"), span_name::Part::Attribute("worker.host.port")],
    ]);
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameControl { span }
}
/// A span named from a floating point value.
pub struct MyappNameFloat<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappNameFloat<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameFloat {
    pub const NAME: &'static str = "myapp.name.float";
}

impl Default for MyappNameFloat {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the first of these templates whose attributes are all set and not empty: `{myapp.number.value}`. Otherwise it is named `myapp.name.float`.
pub fn r#start_myapp_name_float<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, r#myapp_number_value: super::attribute::MyappNumberValue) -> MyappNameFloat<T::Span> {
    let attributes: ::std::vec::Vec<::opentelemetry::KeyValue> = [::opentelemetry::KeyValue::from(r#myapp_number_value)].into_iter().collect();
    let name = span_name::select(&attributes, "myapp.name.float", &[
        &[span_name::Part::Attribute("myapp.number.value")],
    ]);
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameFloat { span }
}
#[derive(Clone, Debug, Default)]
pub struct MyappNameStaticName(::std::borrow::Cow<'static, str>);

impl From<&'static str> for MyappNameStaticName {
    fn from(value: &'static str) -> Self { Self(::std::borrow::Cow::Borrowed(value)) }
}

impl From<String> for MyappNameStaticName {
    fn from(value: String) -> Self { Self(::std::borrow::Cow::Owned(value)) }
}

impl From<::std::borrow::Cow<'static, str>> for MyappNameStaticName {
    fn from(value: ::std::borrow::Cow<'static, str>) -> Self { Self(value) }
}
/// A span with an unconstrained caller supplied name.
pub struct MyappNameStatic<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappNameStatic<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn update_name(&mut self, name: MyappNameStaticName) {
        let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappNameStatic::NAME) } else { name.0 };
        ::opentelemetry::trace::Span::update_name(&mut self.span, name);
    }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameStatic {
    pub const NAME: &'static str = "myapp.name.static";
}

impl Default for MyappNameStatic {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

pub fn r#start_myapp_name_static<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameStaticName) -> MyappNameStatic<T::Span> {
    let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappNameStatic::NAME) } else { name.0 };
    let attributes: [::opentelemetry::KeyValue; 0] = [];
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameStatic { span }
}
/// Synthetic escaped name.
pub struct MyappNameUnicode<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappNameUnicode<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameUnicode {
    pub const NAME: &'static str = "myapp.name.unicode";
}

impl Default for MyappNameUnicode {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the first of these templates whose attributes are all set and not empty: `é{worker.host.port}`. Otherwise it is named `myapp.name.unicode`.
pub fn r#start_myapp_name_unicode<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameUnicode<T::Span> {
    let attributes: ::std::vec::Vec<::opentelemetry::KeyValue> = [::opentelemetry::KeyValue::from(r#worker_host_port)].into_iter().collect();
    let name = span_name::select(&attributes, "myapp.name.unicode", &[
        &[span_name::Part::Text("é"), span_name::Part::Attribute("worker.host.port")],
    ]);
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameUnicode { span }
}
#[derive(Clone, Debug, Default)]
pub struct MyappQueueDrainName(::std::borrow::Cow<'static, str>);

impl From<&'static str> for MyappQueueDrainName {
    fn from(value: &'static str) -> Self { Self(::std::borrow::Cow::Borrowed(value)) }
}

impl From<String> for MyappQueueDrainName {
    fn from(value: String) -> Self { Self(::std::borrow::Cow::Owned(value)) }
}

impl From<::std::borrow::Cow<'static, str>> for MyappQueueDrainName {
    fn from(value: ::std::borrow::Cow<'static, str>) -> Self { Self(value) }
}
/// Removing every task from a queue.
/// Opt-in: record only when the user requests it.
#[deprecated(note = "Drain queues by dispatching their tasks instead.")]
pub struct MyappQueueDrain<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappQueueDrain<S> {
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn update_name(&mut self, name: MyappQueueDrainName) {
        let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappQueueDrain::NAME) } else { name.0 };
        ::opentelemetry::trace::Span::update_name(&mut self.span, name);
    }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, ::std::vec::Vec::new());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, ::std::vec::Vec::new());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappQueueDrain {
    pub const NAME: &'static str = "myapp.queue.drain";
}

impl Default for MyappQueueDrain {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}
#[deprecated(note = "Drain queues by dispatching their tasks instead.")]
pub fn r#start_myapp_queue_drain<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappQueueDrainName) -> MyappQueueDrain<T::Span> {
    let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappQueueDrain::NAME) } else { name.0 };
    let attributes: [::opentelemetry::KeyValue; 0] = [];
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Consumer, attributes);
    MyappQueueDrain { span }
}
#[derive(Clone, Debug)]
pub enum MyappTaskDispatchStartAttr {
    /// Recommended: When the task came from a named queue.
    QueueName(super::attribute::MyappQueueName),
    /// Opt-in: the convention records it only when a user asks for it.
    TaskAttempt(super::attribute::MyappTaskAttempt),
    TaskId(super::attribute::MyappTaskId),
}

impl From<MyappTaskDispatchStartAttr> for ::opentelemetry::KeyValue {
    fn from(value: MyappTaskDispatchStartAttr) -> Self {
        match value {
            MyappTaskDispatchStartAttr::QueueName(value) => ::opentelemetry::KeyValue::from(value),
            MyappTaskDispatchStartAttr::TaskAttempt(value) => ::opentelemetry::KeyValue::from(value),
            MyappTaskDispatchStartAttr::TaskId(value) => ::opentelemetry::KeyValue::from(value),
        }
    }
}
#[derive(Clone, Debug)]
pub enum MyappTaskDispatchAttr {
    QueueName(super::attribute::MyappQueueName),
    TaskAttempt(super::attribute::MyappTaskAttempt),
}

impl From<MyappTaskDispatchAttr> for MyappTaskDispatchStartAttr {
    fn from(value: MyappTaskDispatchAttr) -> Self {
        match value {
            MyappTaskDispatchAttr::QueueName(value) => Self::QueueName(value),
            MyappTaskDispatchAttr::TaskAttempt(value) => Self::TaskAttempt(value),
        }
    }
}

impl From<MyappTaskDispatchAttr> for ::opentelemetry::KeyValue {
    fn from(value: MyappTaskDispatchAttr) -> Self {
        MyappTaskDispatchStartAttr::from(value).into()
    }
}
/// The name template a `myapp.task.dispatch` span starts with.
#[derive(Clone, Debug)]
pub enum MyappTaskDispatchName {
    /// `dispatch {worker.host.name}:{worker.host.port}`
    ByWorker,
    /// `dispatch`
    Fallback,
}
/// The scheduler handing a task to a worker.
///
/// Ends when the worker accepts the task.
pub struct MyappTaskDispatch<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappTaskDispatch<S> {
    /// Run with this span current on every poll and end it on completion or cancellation.
    pub fn in_scope<F, R>(self, parent: &::opentelemetry::Context, operation: F) -> impl ::std::future::Future<Output = R> + use<S, F, R>
    where
        S: Send + Sync + 'static,
        F: ::std::ops::AsyncFnOnce(&active::ActiveSpan<MyappTaskDispatchAttr>) -> R,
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, attributes: impl IntoIterator<Item = MyappTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime, attributes: impl IntoIterator<Item = MyappTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = MyappTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = MyappTaskDispatchAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(MyappTaskDispatchStartAttr::from(attribute))); }
    }
}

impl MyappTaskDispatch {
    pub const NAME: &'static str = "myapp.task.dispatch";
}

impl Default for MyappTaskDispatch {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the template that `name` chooses. If a value of that template is empty, the span is named from the first other template whose attributes are all set and not empty, in this order: `dispatch {worker.host.name}:{worker.host.port}`. Otherwise it is named `dispatch`.
pub fn r#start_myapp_task_dispatch<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappTaskDispatchName, r#worker_host_name: super::attribute::WorkerHostName, r#worker_host_port: super::attribute::WorkerHostPort, options: impl IntoIterator<Item = MyappTaskDispatchStartAttr>) -> MyappTaskDispatch<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(2 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#worker_host_name), ::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        MyappTaskDispatchName::ByWorker => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::select(&attributes, "dispatch", &[
                &[span_name::Part::Text("dispatch "), span_name::Part::Attribute("worker.host.name"), span_name::Part::Text(":"), span_name::Part::Attribute("worker.host.port")],
            ])
        }
        MyappTaskDispatchName::Fallback => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            ::std::borrow::Cow::Borrowed("dispatch")
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Client, attributes);
    MyappTaskDispatch { span }
}
#[derive(Clone, Debug)]
pub enum MyappTaskRetryStartAttr {
    TaskAttempt(super::attribute::MyappTaskAttempt),
    HostName(super::attribute::WorkerHostName),
    HostPort(super::attribute::WorkerHostPort),
}

impl From<MyappTaskRetryStartAttr> for ::opentelemetry::KeyValue {
    fn from(value: MyappTaskRetryStartAttr) -> Self {
        match value {
            MyappTaskRetryStartAttr::TaskAttempt(value) => ::opentelemetry::KeyValue::from(value),
            MyappTaskRetryStartAttr::HostName(value) => ::opentelemetry::KeyValue::from(value),
            MyappTaskRetryStartAttr::HostPort(value) => ::opentelemetry::KeyValue::from(value),
        }
    }
}
#[derive(Clone, Debug)]
pub enum MyappTaskRetryAttr {
    TaskAttempt(super::attribute::MyappTaskAttempt),
    HostName(super::attribute::WorkerHostName),
    HostPort(super::attribute::WorkerHostPort),
}

impl From<MyappTaskRetryAttr> for MyappTaskRetryStartAttr {
    fn from(value: MyappTaskRetryAttr) -> Self {
        match value {
            MyappTaskRetryAttr::TaskAttempt(value) => Self::TaskAttempt(value),
            MyappTaskRetryAttr::HostName(value) => Self::HostName(value),
            MyappTaskRetryAttr::HostPort(value) => Self::HostPort(value),
        }
    }
}

impl From<MyappTaskRetryAttr> for ::opentelemetry::KeyValue {
    fn from(value: MyappTaskRetryAttr) -> Self {
        MyappTaskRetryStartAttr::from(value).into()
    }
}
/// The name template a `myapp.task.retry` span starts with.
#[derive(Clone, Debug)]
pub enum MyappTaskRetryName {
    /// `retry {worker.host.name}:{worker.host.port}`
    ByHostNameAndHostPort { r#worker_host_name: super::attribute::WorkerHostName, r#worker_host_port: super::attribute::WorkerHostPort },
    /// `retry {myapp.task.state}`
    ByTaskState,
    /// `retry`
    Fallback,
}
/// A retry of a task.
pub struct MyappTaskRetry<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappTaskRetry<S> {
    /// Run with this span current on every poll and end it on completion or cancellation.
    pub fn in_scope<F, R>(self, parent: &::opentelemetry::Context, operation: F) -> impl ::std::future::Future<Output = R> + use<S, F, R>
    where
        S: Send + Sync + 'static,
        F: ::std::ops::AsyncFnOnce(&active::ActiveSpan<MyappTaskRetryAttr>) -> R,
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, attributes: impl IntoIterator<Item = MyappTaskRetryAttr>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRetryStartAttr::from(attribute))).collect());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime, attributes: impl IntoIterator<Item = MyappTaskRetryAttr>) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRetryStartAttr::from(attribute))).collect());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = MyappTaskRetryAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRetryStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = MyappTaskRetryAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(MyappTaskRetryStartAttr::from(attribute))); }
    }
}

impl MyappTaskRetry {
    pub const NAME: &'static str = "myapp.task.retry";
}

impl Default for MyappTaskRetry {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the template that `name` chooses. If a value of that template is empty or `_OTHER`, the span is named from the first other template whose attributes are all set, not empty, and not `_OTHER`, in this order: `retry {worker.host.name}:{worker.host.port}`, `retry {myapp.task.state}`. Otherwise it is named `retry`.
pub fn r#start_myapp_task_retry<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappTaskRetryName, r#myapp_task_state: super::attribute::MyappTaskState, options: impl IntoIterator<Item = MyappTaskRetryStartAttr>) -> MyappTaskRetry<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(3 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_task_state)]);
    let name = match name {
        MyappTaskRetryName::ByHostNameAndHostPort { r#worker_host_name, r#worker_host_port } => {
            attributes.push(::opentelemetry::KeyValue::from(r#worker_host_name));
            attributes.push(::opentelemetry::KeyValue::from(r#worker_host_port));
            attributes.extend(options.filter(|option| !matches!(option, MyappTaskRetryStartAttr::HostName(_) | MyappTaskRetryStartAttr::HostPort(_))).map(::opentelemetry::KeyValue::from));
            span_name::select(&attributes, "retry", &[
                &[span_name::Part::Text("retry "), span_name::Part::Attribute("worker.host.name"), span_name::Part::Text(":"), span_name::Part::Attribute("worker.host.port")],
                &[span_name::Part::Text("retry "), span_name::Part::Enum("myapp.task.state")],
            ])
        }
        MyappTaskRetryName::ByTaskState => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::select(&attributes, "retry", &[
                &[span_name::Part::Text("retry "), span_name::Part::Enum("myapp.task.state")],
                &[span_name::Part::Text("retry "), span_name::Part::Attribute("worker.host.name"), span_name::Part::Text(":"), span_name::Part::Attribute("worker.host.port")],
            ])
        }
        MyappTaskRetryName::Fallback => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            ::std::borrow::Cow::Borrowed("retry")
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappTaskRetry { span }
}
#[derive(Clone, Debug)]
pub enum MyappTaskRunStartAttr {
    QueueName(super::attribute::MyappQueueName),
    TaskId(super::attribute::MyappTaskId),
}

impl From<MyappTaskRunStartAttr> for ::opentelemetry::KeyValue {
    fn from(value: MyappTaskRunStartAttr) -> Self {
        match value {
            MyappTaskRunStartAttr::QueueName(value) => ::opentelemetry::KeyValue::from(value),
            MyappTaskRunStartAttr::TaskId(value) => ::opentelemetry::KeyValue::from(value),
        }
    }
}
#[derive(Clone, Debug)]
pub enum MyappTaskRunAttr {
    QueueName(super::attribute::MyappQueueName),
    TaskId(super::attribute::MyappTaskId),
}

impl From<MyappTaskRunAttr> for MyappTaskRunStartAttr {
    fn from(value: MyappTaskRunAttr) -> Self {
        match value {
            MyappTaskRunAttr::QueueName(value) => Self::QueueName(value),
            MyappTaskRunAttr::TaskId(value) => Self::TaskId(value),
        }
    }
}

impl From<MyappTaskRunAttr> for ::opentelemetry::KeyValue {
    fn from(value: MyappTaskRunAttr) -> Self {
        MyappTaskRunStartAttr::from(value).into()
    }
}
/// The name template a `myapp.task.run` span starts with.
#[derive(Clone, Debug)]
pub enum MyappTaskRunName {
    /// `run {myapp.task.id}`
    ByTaskId { r#myapp_task_id: super::attribute::MyappTaskId },
    /// `run {myapp.task.state}`
    ByState,
}
/// One run of a task.
pub struct MyappTaskRun<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> MyappTaskRun<S> {
    /// Run with this span current on every poll and end it on completion or cancellation.
    pub fn in_scope<F, R>(self, parent: &::opentelemetry::Context, operation: F) -> impl ::std::future::Future<Output = R> + use<S, F, R>
    where
        S: Send + Sync + 'static,
        F: ::std::ops::AsyncFnOnce(&active::ActiveSpan<MyappTaskRunAttr>) -> R,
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, attributes: impl IntoIterator<Item = MyappTaskRunAttr>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRunStartAttr::from(attribute))).collect());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime, attributes: impl IntoIterator<Item = MyappTaskRunAttr>) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRunStartAttr::from(attribute))).collect());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = MyappTaskRunAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRunStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = MyappTaskRunAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(MyappTaskRunStartAttr::from(attribute))); }
    }
}

impl MyappTaskRun {
    pub const NAME: &'static str = "myapp.task.run";
}

impl Default for MyappTaskRun {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the template that `name` chooses. If a value of that template is empty or `_OTHER`, the span is named from the first other template whose attributes are all set, not empty, and not `_OTHER`, in this order: `run {myapp.task.id}`, `run {myapp.task.state}`. Otherwise it is named `myapp.task.run`.
pub fn r#start_myapp_task_run<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappTaskRunName, r#myapp_task_state: super::attribute::MyappTaskState, options: impl IntoIterator<Item = MyappTaskRunStartAttr>) -> MyappTaskRun<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(2 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_task_state)]);
    let name = match name {
        MyappTaskRunName::ByTaskId { r#myapp_task_id } => {
            attributes.push(::opentelemetry::KeyValue::from(r#myapp_task_id));
            attributes.extend(options.filter(|option| !matches!(option, MyappTaskRunStartAttr::TaskId(_))).map(::opentelemetry::KeyValue::from));
            span_name::select(&attributes, "myapp.task.run", &[
                &[span_name::Part::Text("run "), span_name::Part::Attribute("myapp.task.id")],
                &[span_name::Part::Text("run "), span_name::Part::Enum("myapp.task.state")],
            ])
        }
        MyappTaskRunName::ByState => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::select(&attributes, "myapp.task.run", &[
                &[span_name::Part::Text("run "), span_name::Part::Enum("myapp.task.state")],
                &[span_name::Part::Text("run "), span_name::Part::Attribute("myapp.task.id")],
            ])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappTaskRun { span }
}
#[derive(Clone, Debug)]
pub enum WorkerTaskDispatchStartAttr {
    /// Recommended: When the task came from a named queue.
    QueueName(super::attribute::MyappQueueName),
    TaskId(super::attribute::MyappTaskId),
}

impl From<WorkerTaskDispatchStartAttr> for ::opentelemetry::KeyValue {
    fn from(value: WorkerTaskDispatchStartAttr) -> Self {
        match value {
            WorkerTaskDispatchStartAttr::QueueName(value) => ::opentelemetry::KeyValue::from(value),
            WorkerTaskDispatchStartAttr::TaskId(value) => ::opentelemetry::KeyValue::from(value),
        }
    }
}
#[derive(Clone, Debug)]
pub enum WorkerTaskDispatchAttr {
    QueueName(super::attribute::MyappQueueName),
}

impl From<WorkerTaskDispatchAttr> for WorkerTaskDispatchStartAttr {
    fn from(value: WorkerTaskDispatchAttr) -> Self {
        match value {
            WorkerTaskDispatchAttr::QueueName(value) => Self::QueueName(value),
        }
    }
}

impl From<WorkerTaskDispatchAttr> for ::opentelemetry::KeyValue {
    fn from(value: WorkerTaskDispatchAttr) -> Self {
        WorkerTaskDispatchStartAttr::from(value).into()
    }
}
/// The name template a `worker.task.dispatch` span starts with.
#[derive(Clone, Debug)]
pub enum WorkerTaskDispatchName {
    /// `dispatch {worker.host.name}:{worker.host.port}`
    ByWorker,
    /// `dispatch`
    Fallback,
}
/// The scheduler handing a task to a worker.
///
/// Ends when the worker accepts the task.
pub struct WorkerTaskDispatch<S: ::opentelemetry::trace::Span = ::opentelemetry::trace::noop::NoopSpan> {
    span: S,
}

impl<S: ::opentelemetry::trace::Span> WorkerTaskDispatch<S> {
    /// Run with this span current on every poll and end it on completion or cancellation.
    pub fn in_scope<F, R>(self, parent: &::opentelemetry::Context, operation: F) -> impl ::std::future::Future<Output = R> + use<S, F, R>
    where
        S: Send + Sync + 'static,
        F: ::std::ops::AsyncFnOnce(&active::ActiveSpan<WorkerTaskDispatchAttr>) -> R,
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
    pub fn record_error(&mut self, error: &dyn ::std::error::Error) { ::opentelemetry::trace::Span::record_error(&mut self.span, error); }
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_event(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, attributes: impl IntoIterator<Item = WorkerTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_event(&mut self.span, name, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(WorkerTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn add_event_with_timestamp(&mut self, name: impl Into<::std::borrow::Cow<'static, str>>, timestamp: ::std::time::SystemTime, attributes: impl IntoIterator<Item = WorkerTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_event_with_timestamp(&mut self.span, name, timestamp, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(WorkerTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = WorkerTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(WorkerTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = WorkerTaskDispatchAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(WorkerTaskDispatchStartAttr::from(attribute))); }
    }
}

impl WorkerTaskDispatch {
    pub const NAME: &'static str = "myapp.task.dispatch";
}

impl Default for WorkerTaskDispatch {
    fn default() -> Self {
        Self { span: super::tracer::Tracer::default().inner().start(Self::NAME) }
    }
}

/// The span is named from the template that `name` chooses. If a value of that template is empty, the span is named from the first other template whose attributes are all set and not empty, in this order: `dispatch {worker.host.name}:{worker.host.port}`. Otherwise it is named `dispatch`.
pub fn r#start_worker_task_dispatch<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: WorkerTaskDispatchName, r#myapp_task_attempt: super::attribute::MyappTaskAttempt, r#worker_host_name: super::attribute::WorkerHostName, r#worker_host_port: super::attribute::WorkerHostPort, options: impl IntoIterator<Item = WorkerTaskDispatchStartAttr>) -> WorkerTaskDispatch<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(3 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_task_attempt), ::opentelemetry::KeyValue::from(r#worker_host_name), ::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        WorkerTaskDispatchName::ByWorker => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::select(&attributes, "dispatch", &[
                &[span_name::Part::Text("dispatch "), span_name::Part::Attribute("worker.host.name"), span_name::Part::Text(":"), span_name::Part::Attribute("worker.host.port")],
            ])
        }
        WorkerTaskDispatchName::Fallback => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            ::std::borrow::Cow::Borrowed("dispatch")
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Client, attributes);
    WorkerTaskDispatch { span }
}
