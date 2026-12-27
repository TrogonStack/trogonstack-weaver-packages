use generated_semconv::{
    attribute, trace,
    tracer::{SpanStart, Tracer},
};
use opentelemetry::{
    trace::{
        Link, SpanContext, SpanId, SpanKind, TraceContextExt, TraceFlags, TraceId, TraceState,
    },
    Context, KeyValue,
};
use opentelemetry_sdk::trace::{
    InMemorySpanExporter, SamplingDecision, SamplingResult, SdkTracerProvider, ShouldSample,
};
use std::time::{Duration, UNIX_EPOCH};

fn remote(id: u64) -> SpanContext {
    SpanContext::new(
        TraceId::from(u128::from(id)),
        SpanId::from(id),
        TraceFlags::SAMPLED,
        true,
        TraceState::default(),
    )
}

#[derive(Clone, Debug)]
struct SampleLinkedBatch;

impl ShouldSample for SampleLinkedBatch {
    fn should_sample(
        &self,
        _: Option<&Context>,
        _: TraceId,
        _: &str,
        _: &SpanKind,
        _: &[KeyValue],
        links: &[Link],
    ) -> SamplingResult {
        let decision = if links.len() == 2
            && links[0].span_context == remote(2)
            && links[1].span_context == remote(3)
        {
            SamplingDecision::RecordAndSample
        } else {
            SamplingDecision::Drop
        };
        SamplingResult {
            decision,
            attributes: Vec::new(),
            trace_state: TraceState::default(),
        }
    }
}

#[test]
fn every_name_form_applies_links_before_sampling_and_replays_timestamps() {
    let exporter = InMemorySpanExporter::default();
    let provider = SdkTracerProvider::builder()
        .with_sampler(SampleLinkedBatch)
        .with_simple_exporter(exporter.clone())
        .build();
    let tracer = Tracer::new(&provider, Default::default());
    let parent = Context::new().with_remote_span_context(remote(1));
    let unlinked = trace::start_myapp_name_static(&parent, &tracer, "unlinked".into());
    assert!(!unlinked.is_recording());

    let start = UNIX_EPOCH + Duration::from_secs(100);
    let end = start + Duration::from_millis(25);
    let batch = SpanStart::new(&parent)
        .with_start_time(start)
        .with_link(remote(2))
        .with_link(SpanContext::NONE)
        .with_link(remote(3));
    trace::start_myapp_name_static(batch.clone(), &tracer, "replay".into()).end_with_timestamp(end);
    trace::start_myapp_name_apostrophe(
        batch.clone(),
        &tracer,
        trace::MyappNameApostropheName::ByPort,
        attribute::WorkerHostPort::from(8080),
    )
    .end_with_timestamp(end);
    trace::start_myapp_task_run(
        batch,
        &tracer,
        trace::MyappTaskRunName::ByState,
        attribute::MyappTaskState::Done,
        [],
    )
    .end_with_timestamp(end);

    provider.force_flush().unwrap();
    let spans = exporter.get_finished_spans().unwrap();
    assert_eq!(spans.len(), 3);
    for span in spans {
        assert_eq!(span.parent_span_id, remote(1).span_id());
        assert_eq!(span.span_context.trace_id(), remote(1).trace_id());
        assert_eq!(span.start_time, start);
        assert_eq!(span.end_time, end);
        let linked = span.links.iter().map(|link| link.span_context.clone());
        assert!(linked.eq([remote(2), remote(3)]));
    }
}
