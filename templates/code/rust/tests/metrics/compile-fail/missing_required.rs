use generated_semconv::{attribute, meter::Meter, metric};
use opentelemetry::metrics::noop::NoopMeterProvider;

fn main() {
    let meter = Meter::new(&NoopMeterProvider::new(), Default::default());
    metric::AuthAttempts::new(&meter).add(1, attribute::AuthMethod::Password);
}
