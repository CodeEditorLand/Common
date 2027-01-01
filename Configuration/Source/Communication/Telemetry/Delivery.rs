//! # Telemetry::Delivery: consent-gated off-device telemetry delivery
//!
//! ## Contract
//!
//! - `Event(Kind, Name, Properties, Consent) -> bool`: delivers one point event
//!   as an OTLP span through the shared `EmitOTLPSpan::Send` delegate; an
//!   error-kind event carries the `telemetry-error` status attribute.
//! - `Metric(Kind, Name, Count, Sum, Properties, Consent) -> bool`: delivers
//!   one OTLP sum data point through `Console::Telemetry::Emit::Metrics`.
//! - `Properties(Data) -> Vec<(String, String)>`: flattens a JSON telemetry
//!   data object into string OTLP attributes; a string value stays verbatim and
//!   any other value is serialised as JSON text, so a non-object yields no
//!   attributes.
//! - `MUST NOT` deliver when `Consent::Allows(Kind)` is `false` or
//!   `Allowed::Delivery::Fn()` is `false` (mechanism: early `false`).
//! - `MUST NOT` deliver an empty event name (mechanism: early `false`).
//! - `Enqueue(Kind, Name, Properties, Consent) -> bool`: buffers one
//!   consent-gated event into the bounded batch queue instead of exporting it
//!   immediately; returns whether the event was accepted into the queue.
//! - `Flush(Consent) -> usize`: exports every queued event as one batched OTLP
//!   request through `EmitOTLPSpan::Send::Batch` and returns the number of
//!   exported events; flush on an empty queue sends nothing.
//! - `QueueDepth() -> usize`: the number of events currently queued.
//! - `MUST` bound the batch queue: at most `QUEUE_LIMIT` events are admitted;
//!   an event that would exceed the bound is refused (`false`) rather than
//!   dropped silently, and the caller flushes first (mechanism: `QUEUE_LIMIT`
//!   check in `Enqueue`).
//! - `MUST` apply the consent decision to every queued event at enqueue time
//!   and again at flush time: a queued event the current consent refuses is
//!   discarded without export (mechanism: `Flush` re-checks `Consent::Allows`).
//! - Returns whether the delivery was attempted; the transport is
//!   fire-and-forget and reports no delivery result.
//!
//! ## Limits
//!
//! - Span attributes are string-valued only; callers stringify typed values.
//! - Metrics do not consult the `EmitOTLPSpan::Available` circuit breaker; the
//!   Console pipe owns the raw POST outcomes.
//! - The batch queue is process-wide and bounded; flush is caller-driven (the
//!   `telemetryAppender:flush` channel and the shutdown path call `Flush`).
//! - Named events from stock VS Code are not validated against the closed
//!   first-party `Telemetry::Schema`; that schema owns Land's own telemetry
//!   rows only.
//!
//! Because: every telemetry channel (IPC appender, custom endpoint, RPC
//! service) funnels through one consent-gated sender instead of each
//! forwarding only to a local log.

/// Delivers one consent-gated telemetry event; returns whether it was
/// attempted.
pub fn Event(
	Kind: super::Consent::TelemetryKindEnum,

	Name: &str,

	Properties: &[(&str, &str)],

	Consent: &super::Consent::TelemetryConsentRow,
) -> bool {
	if Name.is_empty()
		|| !super::Allowed::Delivery::Fn()
		|| !Consent.Allows(Kind)
	{
		return false;
	}

	let Error = match Kind {
		super::Consent::TelemetryKindEnum::Error => Some("telemetry-error"),

		_ => None,
	};

	let Start = super::EmitOTLPSpan::Now::Fn();

	let End = super::EmitOTLPSpan::Now::Fn();

	super::EmitOTLPSpan::Send::Fn(Name, Start, End, Properties, Error);

	true
}

/// Flattens a JSON telemetry data object into string OTLP attributes.
///
/// A string value stays verbatim; any other value is serialised as JSON text.
/// A non-object yields no attributes.
pub fn Properties(Data: &serde_json::Value) -> Vec<(String, String)> {
	let mut Owned: Vec<(String, String)> = Vec::new();

	if let serde_json::Value::Object(Map) = Data {
		for (Key, Each) in Map {
			let Value = match Each {
				serde_json::Value::String(Text) => Text.clone(),

				Other => Other.to_string(),
			};

			Owned.push((Key.clone(), Value));
		}
	}

	Owned
}

/// Delivers one consent-gated metric data point; returns whether it was
/// attempted.
pub fn Metric(
	Kind: super::Consent::TelemetryKindEnum,

	Name: &str,

	Count: u64,

	Sum: f64,

	Properties: &[(&str, &str)],

	Consent: &super::Consent::TelemetryConsentRow,
) -> bool {
	if Name.is_empty()
		|| !super::Allowed::Delivery::Fn()
		|| !Consent.Allows(Kind)
	{
		return false;
	}

	Console::Telemetry::Emit::Metrics::Metric_Gated::Fn(
		Name,
		super::Client::TierStatic
			.get()
			.map(|Tier| Tier.AsStr())
			.unwrap_or("common"),
		Count,
		Sum,
		Properties,
		true,
	);

	true
}

/// Maximum number of events the batch queue admits before a flush is required.
pub const QUEUE_LIMIT: usize = 256;

/// One buffered telemetry event waiting for the next batch flush.
#[derive(Clone)]
struct QueuedEvent {
	Kind: super::Consent::TelemetryKindEnum,

	Name: String,

	Properties: Vec<(String, String)>,
}

/// The process-wide bounded batch queue.
fn Queue() -> &'static std::sync::Mutex<Vec<QueuedEvent>> {
	static Shared: std::sync::OnceLock<std::sync::Mutex<Vec<QueuedEvent>>> =
		std::sync::OnceLock::new();

	Shared.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

/// Locks the batch queue, recovering a poisoned guard.
fn QueueLocked() -> std::sync::MutexGuard<'static, Vec<QueuedEvent>> {
	match Queue().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

/// Buffers one consent-gated event into the bounded batch queue; returns
/// whether the event was accepted (a refused consent, empty name or a full
/// queue answers `false`).
pub fn Enqueue(
	Kind: super::Consent::TelemetryKindEnum,

	Name: &str,

	Properties: &[(&str, &str)],

	Consent: &super::Consent::TelemetryConsentRow,
) -> bool {
	if Name.is_empty()
		|| !super::Allowed::Delivery::Fn()
		|| !Consent.Allows(Kind)
	{
		return false;
	}

	let mut Guard = QueueLocked();

	if Guard.len() >= QUEUE_LIMIT {
		return false;
	}

	Guard.push(QueuedEvent {
		Kind,

		Name: Name.to_string(),

		Properties: Properties
			.iter()
			.map(|(Key, Value)| ((*Key).to_string(), (*Value).to_string()))
			.collect(),
	});

	true
}

/// The number of events currently queued for the next batch flush.
pub fn QueueDepth() -> usize { QueueLocked().len() }

/// Exports every queued event as one batched OTLP request and returns how
/// many events were exported; a refused consent discards queued events
/// without export and an empty queue sends nothing.
pub fn Flush(Consent: &super::Consent::TelemetryConsentRow) -> usize {
	let Pending: Vec<QueuedEvent> = {
		let mut Guard = QueueLocked();

		std::mem::take(&mut *Guard)
	};

	if Pending.is_empty() || !super::Allowed::Delivery::Fn() {
		return 0;
	}

	let Kept: Vec<QueuedEvent> =
		Pending.into_iter().filter(|Each| Consent.Allows(Each.Kind)).collect();

	if Kept.is_empty() {
		return 0;
	}

	let Count = Kept.len();

	let Start = super::EmitOTLPSpan::Now::Fn();

	let End = super::EmitOTLPSpan::Now::Fn();

	let Owned: Vec<Vec<(String, String)>> =
		Kept.iter().map(|Each| Each.Properties.clone()).collect();

	let Batch: Vec<(&str, &[(String, String)], Option<&str>)> = Kept
		.iter()
		.zip(Owned.iter())
		.map(|(Each, Properties)| {
			let Error = match Each.Kind {
				super::Consent::TelemetryKindEnum::Error => {
					Some("telemetry-error")
				},

				_ => None,
			};

			(Each.Name.as_str(), Properties.as_slice(), Error)
		})
		.collect();

	super::EmitOTLPSpan::Send::Batch(&Batch, Start, End);

	Count
}

#[cfg(test)]
mod Test {
	use super::{Event, Metric, Properties};
	use crate::Telemetry::Consent::{TelemetryConsentRow, TelemetryKindEnum};

	#[test]
	fn Refuses_Without_Consent() {
		assert!(!Event(
			TelemetryKindEnum::Usage,
			"usage-event",
			&[],
			&TelemetryConsentRow::Off()
		));

		assert!(!Metric(
			TelemetryKindEnum::Usage,
			"usage-metric",
			1,
			1.0,
			&[],
			&TelemetryConsentRow::Off()
		));
	}

	#[test]
	fn Refuses_An_Empty_Name() {
		let Consent = TelemetryConsentRow::From_Projection(3, true);

		assert!(!Event(TelemetryKindEnum::Usage, "", &[], &Consent));

		assert!(!Metric(TelemetryKindEnum::Usage, "", 1, 1.0, &[], &Consent));
	}

	#[test]
	fn Properties_Flattens_Object_Values() {
		let Owned = Properties(&serde_json::json!({
			"count": 2,
			"flag": true,
			"text": "a",
		}));

		assert!(Owned.contains(&("text".to_string(), "a".to_string())));

		assert!(Owned.contains(&("count".to_string(), "2".to_string())));

		assert!(Owned.contains(&("flag".to_string(), "true".to_string())));

		assert!(Properties(&serde_json::json!([1, 2])).is_empty());
	}
}
