#![allow(non_camel_case_types, non_snake_case)]
use generated_semconv::{attribute, meter, metric};
use opentelemetry::{metrics::noop::NoopMeterProvider, KeyValue};

#[test]
fn names_preserve_capitalization_and_digits_in_attributes_and_signals() {
    let identifier = attribute::CapsHttp2STATUSApiID::from("value");
    assert_eq!(
        KeyValue::from(identifier.clone()),
        KeyValue::new("caps.http2_STATUS.api_ID", "value")
    );
    let mode = attribute::CapsMode2STATE::HTTP2ReadySTATE;
    let meter = meter::Meter::new(&NoopMeterProvider::new(), Default::default());
    let metric = metric::CapsHttp2STATUSCount::new(&meter);
    metric.add(1, identifier, mode);
}
