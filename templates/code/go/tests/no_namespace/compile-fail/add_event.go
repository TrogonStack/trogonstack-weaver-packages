package invalidconsumer

import "example.com/semconv/heartbeatspan"

func invalid(span heartbeatspan.Span) {
	span.AddEvent("retry")
}
