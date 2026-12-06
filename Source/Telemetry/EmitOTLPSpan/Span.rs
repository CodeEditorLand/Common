//! # Telemetry::EmitOTLPSpan::Span: emit one OTLP span
//!
//! A single raw HTTP POST to the OTLP collector, spawned on its own thread so
//! the caller never blocks. Respects the `Allowed::OTLP::Fn()` gate and the
//! `Available::Static` circuit breaker.
//!
//! Exports: `Fn`.

use std::sync::atomic::Ordering;

use super::{Available, Endpoint, Rand, TraceID};
use crate::Telemetry::{Allowed, Client};

/// Emit one OTLP span as a raw HTTP POST to the OTLP collector.
///
/// `StartNano` / `EndNano` are wall-clock (not monotonic) nanosecond
/// timestamps - use `Now::Fn()` from the caller's start.
///
/// # Parameters
/// * `Name` - The span name (e.g., `"ipc:request"`, `"file:read"`).
/// * `StartNano` - Wall-clock start timestamp in nanoseconds.
/// * `EndNano` - Wall-clock end timestamp in nanoseconds.
/// * `Attributes` - Key-value pairs of span attributes.
pub fn Fn(Name:&str, StartNano:u64, EndNano:u64, Attributes:&[(&str, &str)]) {
	if !Allowed::OTLP::Fn() {
		return;
	}

	if !Available::Static.load(Ordering::Relaxed) {
		return;
	}

	let Configuration = Allowed::Cached::Fn();

	let TierStr = Client::Tier::Static.get().map(|T| T.AsStr()).unwrap_or("common");

	let SpanID = format!("{:016x}", Rand::Fn());

	let TraceIDString = TraceID::Fn().to_string();

	let SpanName = Name.to_string();

	let AttributesJSON:Vec<String> = Attributes
		.iter()
		.map(|(K, V)| {
			format!(
				r#"{{"key":"{}","value":{{"stringValue":"{}"}}}}"#,
				K,
				V.replace('\\', "\\\\").replace('"', "\\\"")
			)
		})
		.collect();

	let IsError = SpanName.contains("error");

	let StatusCode = if IsError { 2 } else { 1 };

	let ServiceName = format!("land-editor-{}", TierStr);

	let Payload = format!(
		concat!(
			r#"{{"resourceSpans":[{{"resource":{{"attributes":["#,
			r#"{{"key":"service.name","value":{{"stringValue":"{}"}}}},"#,
			r#"{{"key":"service.version","value":{{"stringValue":"0.0.1"}}}},"#,
			r#"{{"key":"land.tier","value":{{"stringValue":"{}"}}}}"#,
			r#"]}},"scopeSpans":[{{"scope":{{"name":"land.{}","version":"1.0.0"}},"#,
			r#""spans":[{{"traceID":"{}","spanID":"{}","name":"{}","kind":1,"#,
			r#""startTimeUnixNano":"{}","endTimeUnixNano":"{}","#,
			r#""attributes":[{}],"status":{{"code":{}}}}}]}}]}}]}"#,
		),
		ServiceName,
		TierStr,
		TierStr,
		TraceIDString,
		SpanID,
		SpanName,
		StartNano,
		EndNano,
		AttributesJSON.join(","),
		StatusCode,
	);

	let (HostAddress, PathSegment) = Endpoint::Fn(&Configuration.Pipe);

	std::thread::spawn(move || {
		use std::{
			io::{Read as IORead, Write as IOWrite},
			net::TcpStream,
			time::Duration,
		};

		let Ok(SocketAddress) = HostAddress.parse() else {
			Available::Static.store(false, Ordering::Relaxed);

			return;
		};

		let Ok(mut Stream) = TcpStream::connect_timeout(
			&SocketAddress,
			Duration::from_millis(200),
		) else {
			Available::Static.store(false, Ordering::Relaxed);

			return;
		};

		let _ = Stream.set_write_timeout(Some(Duration::from_millis(200)));

		let _ = Stream.set_read_timeout(Some(Duration::from_millis(200)));

		let HTTPReq = format!(
			"POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: \
			 application/json\r\nContent-Length: {}\r\nConnection: \
			 close\r\n\r\n",
			PathSegment,
			HostAddress,
			Payload.len()
		);

		if Stream.write_all(HTTPReq.as_bytes()).is_err() {
			return;
		}

		if Stream.write_all(Payload.as_bytes()).is_err() {
			return;
		}

		let mut Buffer = [0u8; 32];

		let _ = Stream.read(&mut Buffer);

		if !(Buffer.starts_with(b"HTTP/1.1 2") || Buffer.starts_with(b"HTTP/1.0 2")) {
			Available::Static.store(false, Ordering::Relaxed);
		}
	});
}
