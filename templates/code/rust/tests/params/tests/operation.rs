use generated_semconv::{
    attribute::BillingInvoiceId, event, logger::Logger, meter::Meter, metric::BillingInvoiceAmount,
    trace, tracer::Tracer,
};
use opentelemetry::{
    context::FutureExt,
    logs::{AnyValue, NoopLoggerProvider, Severity},
    metrics::noop::NoopMeterProvider,
    trace::{
        noop::NoopTracerProvider, SpanContext, SpanId, TraceContextExt, TraceFlags, TraceId,
        TraceState,
    },
    Context, InstrumentationScope, Key,
};
use opentelemetry_sdk::{
    error::OTelSdkResult,
    logs::{
        InMemoryLogExporter, LogProcessor, SdkLogRecord, SdkLoggerProvider, SimpleLogProcessor,
    },
    metrics::{
        data::{AggregatedMetrics, MetricData},
        InMemoryMetricExporter, SdkMeterProvider,
    },
    trace::{InMemorySpanExporter, SdkTracerProvider},
    Resource,
};
use std::time::Duration;

async fn issue_invoice<T, L>(
    parent: &Context,
    tracer: &Tracer<T>,
    logger: &Logger<L>,
    amount: BillingInvoiceAmount,
) -> (BillingInvoiceId, SpanContext, bool)
where
    T: opentelemetry::trace::Tracer,
    T::Span: Send + Sync + 'static,
    L: opentelemetry::logs::Logger + Clone + Send + 'static,
{
    let logger = logger.clone();
    let invoice = BillingInvoiceId::from("invoice-1");
    let span = trace::start_billing_invoice_issue(parent, tracer, invoice.clone());
    span.in_scope(parent, async move |_active| {
        let detached = tokio::spawn(async { Context::current() }).await.unwrap();
        assert!(!detached.span().span_context().is_valid());
        let task = async move {
            tokio::task::yield_now().await;
            let current = Context::current();
            amount.record(12.5, invoice.clone(), []);
            event::emit_billing_invoice_issued(&current, &logger, invoice.clone(), []);
            event::emit_billing_invoice_delivery_delayed(
                &current,
                &logger,
                invoice.clone(),
                [event::BillingInvoiceDeliveryDelayedOption::Severity(
                    Severity::Debug,
                )],
            );
            let span = current.span();
            (invoice, span.span_context().clone(), span.is_recording())
        };
        tokio::spawn(task.with_current_context()).await.unwrap()
    })
    .await
}

#[tokio::test]
async fn explicit_noop_providers_preserve_remote_context_without_recording() {
    let remote = SpanContext::new(
        TraceId::from(7),
        SpanId::from(9),
        TraceFlags::SAMPLED,
        true,
        TraceState::default(),
    );
    let parent = Context::new().with_remote_span_context(remote.clone());
    let tracer = Tracer::new(&NoopTracerProvider::new(), Default::default());
    let logger = Logger::new(&NoopLoggerProvider::new(), Default::default());
    let meter = Meter::new(&NoopMeterProvider::new(), Default::default());
    let amount = BillingInvoiceAmount::new(&meter);
    let (invoice, context, recording) = issue_invoice(&parent, &tracer, &logger, amount).await;
    assert_eq!(invoice.as_ref(), "invoice-1");
    assert_eq!(context, remote);
    assert!(!recording);
}

#[derive(Debug)]
struct MinimumSeverity<P> {
    minimum: Severity,
    inner: P,
}

impl<P: LogProcessor> LogProcessor for MinimumSeverity<P> {
    fn event_enabled(&self, level: Severity, target: &str, name: Option<&str>) -> bool {
        level >= self.minimum && self.inner.event_enabled(level, target, name)
    }

    fn emit(&self, record: &mut SdkLogRecord, scope: &InstrumentationScope) {
        // Another processor can enable the event for the whole provider.
        if record
            .severity_number()
            .is_some_and(|level| level >= self.minimum)
        {
            self.inner.emit(record, scope);
        }
    }

    fn force_flush(&self) -> OTelSdkResult {
        self.inner.force_flush()
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.inner.shutdown_with_timeout(timeout)
    }

    fn set_resource(&mut self, resource: &Resource) {
        self.inner.set_resource(resource);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn application_processor_controls_registered_diagnostics() {
    let issued = ("acme.billing.invoice.issued", Severity::Info);
    let delayed = ("acme.billing.invoice.delivery_delayed", Severity::Debug);
    assert_invoice_logs(Severity::Info, &[issued]).await;
    assert_invoice_logs(Severity::Debug, &[issued, delayed]).await;
}

async fn assert_invoice_logs(minimum: Severity, expected: &[(&str, Severity)]) {
    let spans = InMemorySpanExporter::default();
    let logs = InMemoryLogExporter::default();
    let metrics = InMemoryMetricExporter::default();
    let traces = SdkTracerProvider::builder()
        .with_simple_exporter(spans.clone())
        .build();
    let records = SdkLoggerProvider::builder()
        .with_log_processor(MinimumSeverity {
            minimum,
            inner: SimpleLogProcessor::new(logs.clone()),
        })
        .build();
    let measurements = SdkMeterProvider::builder()
        .with_periodic_exporter(metrics.clone())
        .build();
    let tracer = Tracer::new(&traces, Default::default());
    let logger = Logger::new(&records, Default::default());
    let meter = Meter::new(&measurements, Default::default());
    let amount = BillingInvoiceAmount::new(&meter);
    let parent = Context::new();
    let (invoice, context, recording) = issue_invoice(&parent, &tracer, &logger, amount).await;
    assert_eq!(invoice.as_ref(), "invoice-1");
    assert!(recording);

    traces.force_flush().unwrap();
    records.force_flush().unwrap();
    measurements.force_flush().unwrap();
    let exported = metrics.get_finished_metrics().unwrap();
    let scope = exported[0].scope_metrics().next().unwrap();
    let metric = scope.metrics().next().unwrap();
    assert_eq!(metric.name(), BillingInvoiceAmount::NAME);
    let AggregatedMetrics::F64(MetricData::Histogram(histogram)) = metric.data() else {
        panic!("invoice amount must be an f64 histogram");
    };
    let point = histogram.data_points().next().unwrap();
    assert_eq!(point.count(), 1);
    assert_eq!(point.sum(), 12.5);

    let exported = spans.get_finished_spans().unwrap();
    assert_eq!(exported.len(), 1);
    let span = &exported[0];
    assert_eq!(span.span_context, context);
    assert_eq!(span.name, "invoice invoice-1");
    assert!(span.events.is_empty());
    let emitted = logs.get_emitted_logs().unwrap();
    assert_eq!(emitted.len(), expected.len());
    for (log, &(name, severity)) in emitted.into_iter().zip(expected) {
        assert_eq!(log.record.event_name(), Some(name));
        assert_eq!(log.record.severity_number(), Some(severity));
        assert!(log.record.body().is_none());
        assert!(log.record.attributes_iter().eq(&[(
            Key::new("acme.billing.invoice.id"),
            AnyValue::from("invoice-1"),
        )]));
        let context = log.record.trace_context().unwrap();
        assert_eq!(context.trace_id, span.span_context.trace_id());
        assert_eq!(context.span_id, span.span_context.span_id());
    }
}
