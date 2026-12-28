//! # Telemetry::EmitOTLPSpan::Span::Payload: build the OTLP JSON body for one span

/// Build the OTLP JSON body for one span.
///
/// Built with `serde_json` rather than `format!`: the encoder owns string
/// escaping, so a quote, a newline or a control character in a span name or an
/// attribute cannot produce an invalid body.
///
/// Private and called only by the test module: `Span::Fn` emits through
/// `Console::Telemetry::Emit::Traces::Span_Gated::Fn`.
pub(super) fn Fn(
	Name:&str,

	TraceIDString:&str,

	SpanID:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],

	Tier:&str,
) -> String {

	let AttributesJSON:Vec<serde_json::Value> = Attributes
		.iter()
		.map(|(Key, Value)| {
			serde_json::json!({
				"key": Key,
				"value": { "stringValue": Value },
			})
		})
		.collect();

	let ServiceName = format!("land-editor-{}", Tier);

	let Version = crate::Generated::BuildInfo::Version;

	let mut ResourceAttributes:Vec<serde_json::Value> =
		vec![serde_json::json!({
			"key": "service.name",
			"value": { "stringValue": ServiceName },
		})];

	for &(Key, Value) in crate::Generated::BuildInfo::Telemetry_Attributes {
		ResourceAttributes.push(serde_json::json!({
			"key": Key,
			"value": { "stringValue": Value },
		}));
	}

	ResourceAttributes.push(serde_json::json!({
		"key": "land.tier",
		"value": { "stringValue": Tier },
	}));

	serde_json::json!({
		"resourceSpans": [{
			"resource": {
				"attributes": ResourceAttributes
			},
			"scopeSpans": [{
				"scope": {
					"name": format!("land.{}", Tier),
					"version": Version,
				},
				"spans": [{
					"attributes": AttributesJSON,
					"endTimeUnixNano": EndNano.to_string(),
					"kind": 1,
					"name": Name,
					"spanId": SpanID,
					"startTimeUnixNano": StartNano.to_string(),
					"status": { "code": 0 },
					"traceId": TraceIDString,
				}]
			}]
		}]
	})
	.to_string()
}
