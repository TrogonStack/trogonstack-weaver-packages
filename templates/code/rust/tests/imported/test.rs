use generated_semconv::options::InstrumentationOptions;
use generated_semconv::{attribute, event, logger, meter, metric, trace, tracer};
use opentelemetry::{
    logs::NoopLoggerProvider, metrics::noop::NoopMeterProvider, trace::noop::NoopTracerProvider,
    Array, KeyValue, StringValue, Value,
};

#[test]
fn imported_native_strings_and_arrays_keep_their_sdk_storage() {
    let methods = vec![StringValue::from("GET"), StringValue::from("POST")];
    let pointer = methods.as_ptr();
    let attribute = KeyValue::from(metric::MyappTaskFailedAttr::HttpRequestMethodList(
        methods,
    ));
    assert_eq!(attribute.key.as_str(), "http.request.method_list");
    let Value::Array(Array::String(methods)) = attribute.value else {
        panic!("imported string arrays must keep native SDK storage");
    };
    assert_eq!(methods.as_ptr(), pointer);
    assert_eq!(
        methods.iter().map(StringValue::as_str).collect::<Vec<_>>(),
        ["GET", "POST"]
    );
    let meter = meter::Meter::new(&NoopMeterProvider::new(), Default::default());
    metric::MyappTaskFailed::new(&meter).add(
        1,
        StringValue::from("timeout"),
        attribute::MyappTaskId::from("task-1"),
        [metric::MyappTaskFailedAttr::HttpRequestMethodList(
            methods,
        )],
    );
    let context = opentelemetry::Context::new();
    event::emit_edge_upstream_failed(
        &context,
        &logger::Logger::new(&NoopLoggerProvider::new(), Default::default()),
        StringValue::from("timeout"),
        [event::EdgeUpstreamFailedOption::ServerAddress(
            StringValue::from("example.com"),
        )],
    );
    let mut span = trace::start_edge_upstream_request(
        &context,
        &tracer::Tracer::new(&NoopTracerProvider::new(), Default::default()),
        trace::EdgeUpstreamRequestName::ByServer,
        StringValue::from("example.com"),
        443,
        [],
    );
    span.end();
}

#[test]
fn imported_native_string_arrays_format_derived_span_names() {
    let exporter = opentelemetry_sdk::trace::InMemorySpanExporter::default();
    let provider = opentelemetry_sdk::trace::SdkTracerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    let tracer = tracer::Tracer::new(&provider, InstrumentationOptions::default());
    let mut span = trace::start_edge_upstream_methods(
        &opentelemetry::Context::new(),
        &tracer,
        trace::EdgeUpstreamMethodsName::ByMethods,
        vec![StringValue::from("GET"), StringValue::from("POST")],
    );
    span.end();
    trace::start_edge_upstream_methods(
        &opentelemetry::Context::new(),
        &tracer,
        trace::EdgeUpstreamMethodsName::ByMethods,
        vec![],
    ).end();
    provider.force_flush().unwrap();
    let spans = exporter.get_finished_spans().unwrap();
    assert_eq!(spans.len(), 2);
    assert_eq!(spans[1].name, "[]");
    assert_eq!(spans[0].instrumentation_scope.name(), "generated-semconv");
    assert_eq!(spans[0].instrumentation_scope.version(), None);
    assert_eq!(
        spans[0].instrumentation_scope.schema_url(),
        Some(generated_semconv::SCHEMA_URL)
    );
    assert_eq!(spans[0].name, "[\"GET\",\"POST\"]");
}

#[test]
fn imported_native_string_array_events_preserve_order_and_duplicates() {
    let exporter = opentelemetry_sdk::logs::InMemoryLogExporter::default();
    let provider = opentelemetry_sdk::logs::SdkLoggerProvider::builder()
        .with_simple_exporter(exporter.clone())
        .build();
    event::emit_edge_upstream_failed(
        &opentelemetry::Context::new(),
        &logger::Logger::new(&provider, InstrumentationOptions::default()),
        StringValue::from("timeout"),
        [event::EdgeUpstreamFailedOption::HttpRequestMethodList(
            vec![
                StringValue::from("GET"),
                StringValue::from("GET"),
                StringValue::from("POST"),
            ],
        )],
    );
    provider.force_flush().unwrap();
    let records = exporter.get_emitted_logs().unwrap();
    let value = &records[0]
        .record
        .attributes_iter()
        .find(|(key, _)| key.as_str() == "http.request.method_list")
        .unwrap()
        .1;
    assert_eq!(
        value,
        &opentelemetry::logs::AnyValue::ListAny(Box::new(vec![
            "GET".into(),
            "GET".into(),
            "POST".into()
        ]))
    );
}
