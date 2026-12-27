package invalidconsumer

import "example.com/semconv/heartbeatspan"

func invalid(span heartbeatspan.Span) {
	span.RecordError(nil)
}
