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

#[repr(transparent)]
#[derive(Clone, Debug)]
pub enum MyappTaskDispatchStartAttr {
    ServerPort(i64),
}

impl From<MyappTaskDispatchStartAttr> for ::opentelemetry::KeyValue {
    fn from(value: MyappTaskDispatchStartAttr) -> Self {
        match value {
            MyappTaskDispatchStartAttr::ServerPort(value) => ::opentelemetry::KeyValue::new("server.port", value),
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Debug)]
pub enum MyappTaskDispatchAttr {
    ServerPort(i64),
}

impl From<MyappTaskDispatchAttr> for MyappTaskDispatchStartAttr {
    fn from(value: MyappTaskDispatchAttr) -> Self {
        match value {
            MyappTaskDispatchAttr::ServerPort(value) => Self::ServerPort(value),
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
    /// `task {myapp.task.id} failed with {error.type}`
    ByError,
}
/// Dispatch of a task.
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

pub fn r#start_myapp_task_dispatch<'a, T: ::opentelemetry::trace::Tracer>(context: impl Into<super::tracer::SpanStart<'a>>, tracer: &super::tracer::Tracer<T>, name: MyappTaskDispatchName, r#error_type: upstream::attribute::ErrorType, r#myapp_task_id: super::attribute::MyappTaskId, options: impl IntoIterator<Item = MyappTaskDispatchStartAttr>) -> MyappTaskDispatch<T::Span> {
    let options = options.into_iter();
    let mut attributes = ::std::vec::Vec::with_capacity(2 + options.size_hint().0);
    attributes.extend([::opentelemetry::KeyValue::from(r#error_type), ::opentelemetry::KeyValue::from(r#myapp_task_id)]);
    let name = match name {
        MyappTaskDispatchName::ByError => {
            attributes.extend(options.map(::opentelemetry::KeyValue::from));
            span_name::render(&[span_name::Part::Text("task "), span_name::Part::Attribute(&attributes[1].value), span_name::Part::Text(" failed with "), span_name::Part::Attribute(&attributes[0].value)])
        }
    };
    let span = tracer.start(context, name, ::opentelemetry::trace::SpanKind::Internal, attributes);
    MyappTaskDispatch { span }
}
