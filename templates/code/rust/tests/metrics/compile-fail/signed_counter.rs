use generated_semconv::{meter::Meter, metric};
use opentelemetry::metrics::noop::NoopMeterProvider;

fn main() {
    let meter = Meter::new(&NoopMeterProvider::new(), Default::default());
    metric::MyappTaskStarted::new(&meter).add(-1_i64, []);
}
