package heartbeatspan_test

import (
	"context"
	"testing"

	"go.opentelemetry.io/otel/codes"
	"go.opentelemetry.io/otel/log"
	sdklog "go.opentelemetry.io/otel/sdk/log"
	sdktrace "go.opentelemetry.io/otel/sdk/trace"
	"go.opentelemetry.io/otel/sdk/trace/tracetest"

	"example.com/semconv/exceptionattr"
	"example.com/semconv/exceptionevent"
	"example.com/semconv/heartbeatattr"
	"example.com/semconv/heartbeatspan"
	"example.com/semconv/semconvlogger"
	"example.com/semconv/semconvtracer"
)

type logRecorder struct {
	records []sdklog.Record
}

func (r *logRecorder) Export(_ context.Context, records []sdklog.Record) error {
	for _, record := range records {
		r.records = append(r.records, record.Clone())
	}
	return nil
}

func (*logRecorder) Shutdown(context.Context) error   { return nil }
func (*logRecorder) ForceFlush(context.Context) error { return nil }

func TestExceptionLogCorrelatesWithFailedSpan(t *testing.T) {
	spans := tracetest.NewSpanRecorder()
	tp := sdktrace.NewTracerProvider(sdktrace.WithSpanProcessor(spans))
	logs := new(logRecorder)
	lp := sdklog.NewLoggerProvider(sdklog.WithProcessor(sdklog.NewSimpleProcessor(logs)))
	t.Cleanup(func() { _ = lp.Shutdown(context.Background()) })
	logger := semconvlogger.New(lp, "test")
	tracer := semconvtracer.New(tp, "test")

	ctx, span := heartbeatspan.Start(context.Background(), tracer, heartbeatspan.Name{}, heartbeatattr.NewSequence(1))
	exceptionevent.Emit(ctx, logger, exceptionattr.NewType("TimeoutError"),
		exceptionevent.WithSeverity(log.SeverityError))
	span.SetStatus(codes.Error, "heartbeat timed out")
	span.End()

	if len(logs.records) != 1 {
		t.Fatalf("got %d logs, want 1", len(logs.records))
	}
	record := logs.records[0]
	if record.EventName() != "exception" || record.Severity() != log.SeverityError {
		t.Fatalf("got %q at %v, want exception at error", record.EventName(), record.Severity())
	}
	sc := span.SpanContext()
	if !sc.IsValid() || record.TraceID() != sc.TraceID() || record.SpanID() != sc.SpanID() {
		t.Fatal("exception log did not carry the heartbeat span context")
	}
	ended := spans.Ended()
	if len(ended) != 1 || ended[0].Status().Code != codes.Error || len(ended[0].Events()) != 0 {
		t.Fatal("expected one failed span without duplicate span events")
	}
}
