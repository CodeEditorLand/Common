//! # Common::Test::TransportManifest::Policy: the generated transport policy agrees with the authored table, channel registry and renderer

/// The authored policy validates, every carrier resolves to one row, every
/// channel wire in the registry has one policy row in the same order, and the
/// envelope, coalescing and limit constants match the carrier contracts.
#[test]
fn Fn() {
	assert!(Common::Transport::Policy::Validate().is_ok());

	assert_eq!(
		Common::Generated::TransportPolicy::Schema,
		"Land.TransportPolicy/1"
	);

	assert_eq!(Common::Generated::TransportPolicy::Version, "1.0.0");

	use Common::Generated::TransportPolicy::{
		Backpressure,
		CARRIER_POLICIES,
		CHANNEL_POLICIES,
		COALESCING_POLICIES,
		Cancellation,
		Carrier,
		Coalescing,
		ENVELOPE_FIELDS,
		Correlation,
		ErrorShape,
		FieldRole,
		Framing,
		LENGTH_PREFIX_HEADER_BYTES,
		ResolveCarrier,
		ResolveChannel,
		ResolveCoalescing,
		ResolveField,
		TAURI_COALESCE_CAPACITY,
		TAURI_COALESCE_MAX_BYTES,
		TAURI_COALESCE_MAX_ITEMS,
		TAURI_COALESCE_WINDOW_MILLISECONDS,
		TAURI_OUTBOUND_QUEUE_CAPACITY,
		gRPC_FRAME_FLAG_END_STREAM,
		gRPC_FRAME_FLAG_MESSAGE,
		gRPC_FRAME_FLAG_TRAILERS,
		gRPC_FRAME_HEADER_BYTES,
		gRPC_FRAME_LENGTH_BYTES,
		gRPC_FRAME_LENGTH_OFFSET,
		gRPC_MAX_MESSAGE_BYTES,
		gRPC_NOTIFICATION_QUEUE_CAPACITY,
		gRPC_SINK_CAPACITY,
	};

	assert_eq!(CARRIER_POLICIES.len(), Carrier::All.len());

	for Value in Carrier::All {
		assert_eq!(ResolveCarrier(*Value).Carrier, *Value);
	}

	let gRPC = ResolveCarrier(Carrier::gRPC);

	assert_eq!(gRPC.Framing, Framing::gRPCLengthPrefixed);

	assert_eq!(gRPC.Correlation, Correlation::RequestIdentifier);

	assert_eq!(gRPC.Cancellation, Cancellation::gRPCCancel);

	assert_eq!(gRPC.ErrorShape, ErrorShape::RPCError);

	assert_eq!(gRPC.Backpressure, Backpressure::Bounded);

	assert_eq!(gRPC.Capacity, 1024);

	assert_eq!(gRPC.Coalescing, Coalescing::Bounded);

	let TAURI = ResolveCarrier(Carrier::TauriIPC);

	assert_eq!(TAURI.Framing, Framing::StructuredMessage);

	assert_eq!(TAURI.Correlation, Correlation::CorrelationID);

	assert_eq!(TAURI.Cancellation, Cancellation::TauriCancelEnvelope);

	assert_eq!(TAURI.ErrorShape, ErrorShape::StructuredError);

	assert_eq!(TAURI.Backpressure, Backpressure::DropOldest);

	assert_eq!(TAURI.Capacity, 1024);

	let SOCKET = ResolveCarrier(Carrier::WebSocket);

	assert_eq!(SOCKET.Correlation, Correlation::NumericID);

	assert_eq!(SOCKET.ErrorShape, ErrorShape::JSONError);

	assert_eq!(SOCKET.Backpressure, Backpressure::Bounded);

	assert_eq!(SOCKET.Capacity, 4096);

	let PORT = ResolveCarrier(Carrier::MessagePort);

	assert_eq!(PORT.Correlation, Correlation::None);

	assert_eq!(PORT.ErrorShape, ErrorShape::OpaqueBytes);

	let STDIO = ResolveCarrier(Carrier::Stdio);

	assert_eq!(STDIO.Framing, Framing::LengthPrefixed);

	assert_eq!(
		STDIO.Envelope,
		Common::Generated::TransportPolicy::EnvelopeKind::OpaqueBytes
	);

	let IPC = ResolveCarrier(Carrier::IPC);

	assert_eq!(IPC.Framing, Framing::LengthPrefixed);

	assert_eq!(IPC.Correlation, Correlation::MessageID);

	assert_eq!(
		ResolveField(Carrier::gRPC, FieldRole::Request)
			.expect("gRPC request field")
			.Field,
		"request"
	);

	assert!(
		ResolveField(Carrier::gRPC, FieldRole::Request)
			.expect("gRPC request field")
			.Optional
	);

	assert_eq!(
		ResolveField(Carrier::TauriIPC, FieldRole::Correlation)
			.expect("Tauri correlation field")
			.Field,
		"correlationID"
	);

	assert_eq!(
		ResolveField(Carrier::TauriIPC, FieldRole::CancelCorrelation)
			.expect("Tauri cancel correlation field")
			.Field,
		"CorrelationID"
	);

	assert_eq!(
		ResolveField(Carrier::WebSocket, FieldRole::Correlation)
			.expect("WebSocket correlation field")
			.Field,
		"id"
	);

	assert!(
		ResolveField(Carrier::MessagePort, FieldRole::Correlation).is_none()
	);

	for Row in ENVELOPE_FIELDS {
		let Found = ResolveField(Row.Carrier, Row.Role).expect("envelope field row");

		assert_eq!(Found.Field, Row.Field);
	}

	assert!(ResolveField(Carrier::Stdio, FieldRole::Correlation).is_none());

	assert_eq!(COALESCING_POLICIES.len(), 10);

	for Channel in [
		"sky://decorations/changed",
		"sky://diagnostics/changed",
		"sky://configuration/changed",
		"sky://statusbar/create",
		"sky://statusbar/set-entry",
		"sky://statusbar/update",
		"sky://statusbar/dispose",
		"sky://statusbar/dispose-entry",
		"sky://statusbar/set-message",
		"sky://statusbar/dispose-message",
	] {
		let Row = ResolveCoalescing(Channel).expect("coalescing row");

		assert_eq!(Row.Mode, Coalescing::MergeByKey);

		assert_eq!(Row.Capacity, 4096);

		assert_eq!(Row.WindowMilliseconds, 8);

		assert_eq!(Row.MaxItems, 4096);

		assert_eq!(Row.MaxBytes, 8 * 1024 * 1024);
	}

	assert!(ResolveCoalescing("sky://scm/command").is_none());

	assert!(ResolveCoalescing("sky://not-coalescable").is_none());

	let Wires:Vec<String> = Common::IPC::Channel::Enum::All()
		.iter()
		.map(|Each| Each.AsStr().to_string())
		.collect();

	assert!(Common::Transport::Policy::Validate_Wires(&Wires).is_ok());

	let Rendered = Common::Transport::Policy::Render_Rust(&Wires);

	assert!(Rendered.contains("const STRINGS:&[&'static str] = &["));

	assert!(Rendered.contains(
		"const fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str"
	));

	assert!(Rendered.contains("const CARRIER_CARRIER:&[u16] = &["));

	assert!(Rendered.contains("const ENVELOPE_FIELD:&[u16] = &["));

	assert!(Rendered.contains("const ENVELOPE_TYPE:&[u16] = &["));

	assert!(Rendered.contains("const COALESCING_CHANNEL:&[u16] = &["));

	assert!(Rendered.contains("const fn Build_Carriers() -> [CarrierPolicy; 6]"));

	assert!(Rendered.contains("const fn Build_Envelope_Fields() -> [EnvelopeField; 33]"));

	assert!(Rendered.contains("const fn Build_Coalescing() -> [CoalescingPolicy; 10]"));

	assert!(!Rendered.contains("\tCarrierPolicy {\n\t\tCarrier:Carrier::gRPC,\n\n\t\tFraming:"));

	assert!(!Rendered.contains("\tEnvelopeField {\n\t\tCarrier:Carrier::gRPC,\n\n\t\tRole:"));

	assert!(!Rendered.contains("\tCoalescingPolicy {\n\t\tChannel:\""));

	let Checked_In =
		include_str!("../../Configuration/Source/Generated/TransportPolicy.rs")
			.replace("\r\n", "\n");

	let Expected = format!(
		"// Generated by Common Build (v1); do not edit.\n{}",
		Rendered.replace("\r\n", "\n"),
	);

	assert_eq!(Expected, Checked_In);

	assert_eq!(CHANNEL_POLICIES.len(), Wires.len());

	for (Index, Wire) in Wires.iter().enumerate() {
		let Row = ResolveChannel(Wire).expect("channel policy row");

		assert_eq!(CHANNEL_POLICIES[Index].Wire, Wire.as_str());

		assert_eq!(Row.Wire, Wire.as_str());

		assert_eq!(Row.Carrier, Carrier::TauriIPC);

		assert_eq!(Row.Backpressure, Backpressure::DropOldest);

		assert_eq!(Row.Capacity, 1024);

		assert_eq!(Row.Coalescing, Coalescing::None);
	}

	assert!(ResolveChannel("missing:wire").is_none());

	assert!(
		Common::Transport::Policy::Validate_Wires(&[
			String::from("duplicate:wire"),
			String::from("duplicate:wire"),
		])
		.is_err()
	);

	assert_eq!(gRPC_FRAME_HEADER_BYTES, 5);

	assert_eq!(gRPC_FRAME_LENGTH_OFFSET, 1);

	assert_eq!(gRPC_FRAME_LENGTH_BYTES, 4);

	assert_eq!(gRPC_FRAME_FLAG_MESSAGE, 0);

	assert_eq!(gRPC_FRAME_FLAG_TRAILERS, 0x80);

	assert_eq!(gRPC_FRAME_FLAG_END_STREAM, 2);

	assert_eq!(LENGTH_PREFIX_HEADER_BYTES, 4);

	assert_eq!(gRPC_SINK_CAPACITY, 1024);

	assert_eq!(gRPC_MAX_MESSAGE_BYTES, 4 * 1024 * 1024);

	assert_eq!(gRPC_NOTIFICATION_QUEUE_CAPACITY, 1024);

	assert_eq!(TAURI_OUTBOUND_QUEUE_CAPACITY, 1024);

	assert_eq!(TAURI_COALESCE_CAPACITY, 4096);

	assert_eq!(TAURI_COALESCE_WINDOW_MILLISECONDS, 8);

	assert_eq!(TAURI_COALESCE_MAX_ITEMS, 4096);

	assert_eq!(TAURI_COALESCE_MAX_BYTES, 8 * 1024 * 1024);
}
