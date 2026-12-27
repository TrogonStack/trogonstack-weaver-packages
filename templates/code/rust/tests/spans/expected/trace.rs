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

/// The name template a `myapp.name.apostrophe` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum MyappNameApostropheName {
    /// `'{worker.host.port}`
    ByPort,
}
/// Synthetic escaped name.
#[repr(transparent)]
pub struct MyappNameApostrophe<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameApostrophe<()> {
    pub const NAME: &'static str = "myapp.name.apostrophe";
}

pub fn r#start_myapp_name_apostrophe<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameApostropheName, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameApostrophe<T::Span> {
    let mut attributes = ::std::vec::Vec::with_capacity(1);
    attributes.extend([::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        MyappNameApostropheName::ByPort => {
            span_name::render(&[span_name::Part::Text("\u{0027}"), span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameApostrophe { span }
}
/// The name template a `myapp.name.arrays` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum MyappNameArraysName {
    /// `{myapp.array.tags}:{myapp.array.indices}:{myapp.array.samples}:{myapp.array.flags}`
    ByValues,
}
/// A span named from array values.
#[repr(transparent)]
pub struct MyappNameArrays<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameArrays<()> {
    pub const NAME: &'static str = "myapp.name.arrays";
}

pub fn r#start_myapp_name_arrays<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameArraysName, r#myapp_array_flags: super::attribute::MyappArrayFlags, r#myapp_array_indices: super::attribute::MyappArrayIndices, r#myapp_array_samples: super::attribute::MyappArraySamples, r#myapp_array_tags: super::attribute::MyappArrayTags) -> MyappNameArrays<T::Span> {
    let mut attributes = ::std::vec::Vec::with_capacity(4);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_array_flags), ::opentelemetry::KeyValue::from(r#myapp_array_indices), ::opentelemetry::KeyValue::from(r#myapp_array_samples), ::opentelemetry::KeyValue::from(r#myapp_array_tags)]);
    let name = match name {
        MyappNameArraysName::ByValues => {
            span_name::render(&[span_name::Part::Attribute(&attributes[3].value), span_name::Part::Text(":"), span_name::Part::Attribute(&attributes[1].value), span_name::Part::Text(":"), span_name::Part::Attribute(&attributes[2].value), span_name::Part::Text(":"), span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameArrays { span }
}
/// The name template a `myapp.name.backslash` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum MyappNameBackslashName {
    /// `\{worker.host.port}`
    ByPort,
}
/// Synthetic escaped name.
#[repr(transparent)]
pub struct MyappNameBackslash<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameBackslash<()> {
    pub const NAME: &'static str = "myapp.name.backslash";
}

pub fn r#start_myapp_name_backslash<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameBackslashName, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameBackslash<T::Span> {
    let mut attributes = ::std::vec::Vec::with_capacity(1);
    attributes.extend([::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        MyappNameBackslashName::ByPort => {
            span_name::render(&[span_name::Part::Text("\\"), span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameBackslash { span }
}
/// The name template a `myapp.name.control` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum MyappNameControlName {
    /// `\b{worker.host.port}`
    ByPort,
}
/// Synthetic escaped name.
#[repr(transparent)]
pub struct MyappNameControl<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameControl<()> {
    pub const NAME: &'static str = "myapp.name.control";
}

pub fn r#start_myapp_name_control<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameControlName, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameControl<T::Span> {
    let mut attributes = ::std::vec::Vec::with_capacity(1);
    attributes.extend([::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        MyappNameControlName::ByPort => {
            span_name::render(&[span_name::Part::Text("\u{0008}"), span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameControl { span }
}
/// The name template a `myapp.name.float` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum MyappNameFloatName {
    /// `{myapp.number.value}`
    ByValue,
}
/// A span named from a floating point value.
#[repr(transparent)]
pub struct MyappNameFloat<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameFloat<()> {
    pub const NAME: &'static str = "myapp.name.float";
}

pub fn r#start_myapp_name_float<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameFloatName, r#myapp_number_value: super::attribute::MyappNumberValue) -> MyappNameFloat<T::Span> {
    let mut attributes = ::std::vec::Vec::with_capacity(1);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_number_value)]);
    let name = match name {
        MyappNameFloatName::ByValue => {
            span_name::render(&[span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameFloat { span }
}
#[repr(transparent)]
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
#[repr(transparent)]
pub struct MyappNameStatic<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn update_name(&mut self, name: MyappNameStaticName) {
        let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappNameStatic::NAME) } else { name.0 };
        ::opentelemetry::trace::Span::update_name(&mut self.span, name);
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameStatic<()> {
    pub const NAME: &'static str = "myapp.name.static";
}

pub fn r#start_myapp_name_static<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameStaticName) -> MyappNameStatic<T::Span> {
    let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappNameStatic::NAME) } else { name.0 };
    let attributes: [::opentelemetry::KeyValue; 0] = [];
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameStatic { span }
}
/// The name template a `myapp.name.unicode` span starts with.
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum MyappNameUnicodeName {
    /// `é{worker.host.port}`
    ByPort,
}
/// Synthetic escaped name.
#[repr(transparent)]
pub struct MyappNameUnicode<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappNameUnicode<()> {
    pub const NAME: &'static str = "myapp.name.unicode";
}

pub fn r#start_myapp_name_unicode<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappNameUnicodeName, r#worker_host_port: super::attribute::WorkerHostPort) -> MyappNameUnicode<T::Span> {
    let mut attributes = ::std::vec::Vec::with_capacity(1);
    attributes.extend([::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        MyappNameUnicodeName::ByPort => {
            span_name::render(&[span_name::Part::Text("é"), span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappNameUnicode { span }
}
#[repr(transparent)]
#[derive(Clone, Debug, Default)]
pub(crate) struct MyappQueueDrainName(::std::borrow::Cow<'static, str>);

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
#[repr(transparent)]
pub(crate) struct MyappQueueDrain<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn update_name(&mut self, name: MyappQueueDrainName) {
        let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappQueueDrain::NAME) } else { name.0 };
        ::opentelemetry::trace::Span::update_name(&mut self.span, name);
    }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, ::std::vec::Vec::new());
    }
}

impl MyappQueueDrain<()> {
    pub const NAME: &'static str = "myapp.queue.drain";
}
#[deprecated(note = "Drain queues by dispatching their tasks instead.")]
pub(crate) fn r#start_myapp_queue_drain<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappQueueDrainName) -> MyappQueueDrain<T::Span> {
    let name = if name.0.is_empty() { ::std::borrow::Cow::Borrowed(MyappQueueDrain::NAME) } else { name.0 };
    let attributes: [::opentelemetry::KeyValue; 0] = [];
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Consumer, attributes);
    MyappQueueDrain { span }
}
#[repr(Rust)]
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
#[repr(Rust)]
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
#[repr(Rust)]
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
#[repr(transparent)]
pub struct MyappTaskDispatch<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = MyappTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = MyappTaskDispatchAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(MyappTaskDispatchStartAttr::from(attribute))); }
    }
}

impl MyappTaskDispatch<()> {
    pub const NAME: &'static str = "myapp.task.dispatch";
}

pub fn r#start_myapp_task_dispatch<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappTaskDispatchName, r#worker_host_name: super::attribute::WorkerHostName, r#worker_host_port: super::attribute::WorkerHostPort, options: impl IntoIterator<Item = MyappTaskDispatchStartAttr>) -> MyappTaskDispatch<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(2 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#worker_host_name), ::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        MyappTaskDispatchName::ByWorker => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Text("dispatch "), span_name::Part::Attribute(&attributes[0].value), span_name::Part::Text(":"), span_name::Part::Attribute(&attributes[1].value)])
        }
        MyappTaskDispatchName::Fallback => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            ::std::borrow::Cow::Borrowed("dispatch")
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Client, attributes);
    MyappTaskDispatch { span }
}
#[repr(Rust)]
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
#[repr(Rust)]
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
#[repr(Rust)]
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
#[repr(transparent)]
pub struct MyappTaskRetry<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = MyappTaskRetryAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRetryStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = MyappTaskRetryAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(MyappTaskRetryStartAttr::from(attribute))); }
    }
}

impl MyappTaskRetry<()> {
    pub const NAME: &'static str = "myapp.task.retry";
}

pub fn r#start_myapp_task_retry<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappTaskRetryName, r#myapp_task_state: super::attribute::MyappTaskState, options: impl IntoIterator<Item = MyappTaskRetryStartAttr>) -> MyappTaskRetry<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(3 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_task_state)]);
    let name = match name {
        MyappTaskRetryName::ByHostNameAndHostPort { r#worker_host_name, r#worker_host_port } => {
            attributes.push(::opentelemetry::KeyValue::from(r#worker_host_name));
            attributes.push(::opentelemetry::KeyValue::from(r#worker_host_port));
            attributes.extend(options.filter(|option| !matches!(option, MyappTaskRetryStartAttr::HostName(_) | MyappTaskRetryStartAttr::HostPort(_))).map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Text("retry "), span_name::Part::Attribute(&attributes[1].value), span_name::Part::Text(":"), span_name::Part::Attribute(&attributes[2].value)])
        }
        MyappTaskRetryName::ByTaskState => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Text("retry "), span_name::Part::Attribute(&attributes[0].value)])
        }
        MyappTaskRetryName::Fallback => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            ::std::borrow::Cow::Borrowed("retry")
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappTaskRetry { span }
}
#[repr(Rust)]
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
#[repr(Rust)]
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
#[repr(Rust)]
#[derive(Clone, Debug)]
pub enum MyappTaskRunName {
    /// `run {myapp.task.id}`
    ByTaskId { r#myapp_task_id: super::attribute::MyappTaskId },
    /// `run {myapp.task.state}`
    ByState,
}
/// One run of a task.
#[repr(transparent)]
pub struct MyappTaskRun<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = MyappTaskRunAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(MyappTaskRunStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = MyappTaskRunAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(MyappTaskRunStartAttr::from(attribute))); }
    }
}

impl MyappTaskRun<()> {
    pub const NAME: &'static str = "myapp.task.run";
}

pub fn r#start_myapp_task_run<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappTaskRunName, r#myapp_task_state: super::attribute::MyappTaskState, options: impl IntoIterator<Item = MyappTaskRunStartAttr>) -> MyappTaskRun<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(2 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_task_state)]);
    let name = match name {
        MyappTaskRunName::ByTaskId { r#myapp_task_id } => {
            attributes.push(::opentelemetry::KeyValue::from(r#myapp_task_id));
            attributes.extend(options.filter(|option| !matches!(option, MyappTaskRunStartAttr::TaskId(_))).map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Text("run "), span_name::Part::Attribute(&attributes[1].value)])
        }
        MyappTaskRunName::ByState => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Text("run "), span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappTaskRun { span }
}
#[repr(Rust)]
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
#[repr(transparent)]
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
#[repr(Rust)]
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
#[repr(transparent)]
pub struct WorkerTaskDispatch<S> {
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
    pub fn set_status(&mut self, status: ::opentelemetry::trace::Status) { ::opentelemetry::trace::Span::set_status(&mut self.span, status); }
    pub fn add_link(&mut self, span_context: ::opentelemetry::trace::SpanContext, attributes: impl IntoIterator<Item = WorkerTaskDispatchAttr>) {
        ::opentelemetry::trace::Span::add_link(&mut self.span, span_context, attributes.into_iter().map(|attribute| ::opentelemetry::KeyValue::from(WorkerTaskDispatchStartAttr::from(attribute))).collect());
    }
    pub fn set_attributes(&mut self, attributes: impl IntoIterator<Item = WorkerTaskDispatchAttr>) {
        for attribute in attributes { ::opentelemetry::trace::Span::set_attribute(&mut self.span, ::opentelemetry::KeyValue::from(WorkerTaskDispatchStartAttr::from(attribute))); }
    }
}

impl WorkerTaskDispatch<()> {
    pub const NAME: &'static str = "myapp.task.dispatch";
}

pub fn r#start_worker_task_dispatch<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: WorkerTaskDispatchName, r#myapp_task_attempt: super::attribute::MyappTaskAttempt, r#worker_host_name: super::attribute::WorkerHostName, r#worker_host_port: super::attribute::WorkerHostPort, options: impl IntoIterator<Item = WorkerTaskDispatchStartAttr>) -> WorkerTaskDispatch<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(3 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#myapp_task_attempt), ::opentelemetry::KeyValue::from(r#worker_host_name), ::opentelemetry::KeyValue::from(r#worker_host_port)]);
    let name = match name {
        WorkerTaskDispatchName::ByWorker => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Text("dispatch "), span_name::Part::Attribute(&attributes[1].value), span_name::Part::Text(":"), span_name::Part::Attribute(&attributes[2].value)])
        }
        WorkerTaskDispatchName::Fallback => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            ::std::borrow::Cow::Borrowed("dispatch")
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Client, attributes);
    WorkerTaskDispatch { span }
}
