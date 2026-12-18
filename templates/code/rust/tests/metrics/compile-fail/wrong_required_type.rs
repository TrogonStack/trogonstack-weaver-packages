use generated_semconv::{attribute, meter::Meter, metric};
use opentelemetry::metrics::noop::NoopMeterProvider;

fn main() {
    let meter = Meter::new(&NoopMeterProvider::new(), Default::default());
    metric::MyappTaskDuration::new(&meter).record(0.1, attribute::MyappTaskState::Done, []);
}
