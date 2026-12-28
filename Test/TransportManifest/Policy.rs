//! # Common::Test::TransportManifest::Policy: the generated transport policy agrees with the authored table and channel registry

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
		Correlation,
		ErrorShape,
		FieldRole,
		Framing,
		GRPC_FRAME_FLAG_END_STREAM,
		GRPC_FRAME_FLAG_MESSAGE,
		GRPC_FRAME_FLAG_TRAILERS,
		GRPC_FRAME_HEADER_BYTES,
		GRPC_FRAME_LENGTH_BYTES,
		GRPC_FRAME_LENGTH_OFFSET,
		GRPC_MAX_MESSAGE_BYTES,
		GRPC_NOTIFICATION_QUEUE_CAPACITY,
		GRPC_SINK_CAPACITY,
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
	};

	assert_eq!(CARRIER_POLICIES.len(), Carrier::All().len());

	for Value in Carrier::All() {
		let Row = ResolveCarrier(*Value);

		assert_eq!(Row.Carrier, *Value);
	}

	let GRPC = ResolveCarrier(Carrier::gRPC);

	assert_eq!(GRPC.Framing, Framing::GRPCLengthPrefixed);

	assert_eq!(GRPC.Correlation, Correlation::RequestIdentifier);

	assert_eq!(GRPC.Cancellation, Cancellation::GRPCCancel);

	assert_eq!(GRPC.ErrorShape, ErrorShape::RPCError);

	assert_eq!(GRPC.Backpressure, Backpressure::Bounded);

	assert_eq!(GRPC.Capacity, 1024);

	assert_eq!(GRPC.Coalescing, Coalescing::Bounded);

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

	assert!(ResolveField(Carrier::Stdio, FieldRole::Correlation).is_none());

	assert_eq!(COALESCING_POLICIES.len(), 2);

	for Channel in ["sky://decorations/changed", "sky://diagnostics/changed"] {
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

	assert_eq!(GRPC_FRAME_HEADER_BYTES, 5);

	assert_eq!(GRPC_FRAME_LENGTH_OFFSET, 1);

	assert_eq!(GRPC_FRAME_LENGTH_BYTES, 4);

	assert_eq!(GRPC_FRAME_FLAG_MESSAGE, 0);

	assert_eq!(GRPC_FRAME_FLAG_TRAILERS, 0x80);

	assert_eq!(GRPC_FRAME_FLAG_END_STREAM, 2);

	assert_eq!(LENGTH_PREFIX_HEADER_BYTES, 4);

	assert_eq!(GRPC_SINK_CAPACITY, 1024);

	assert_eq!(GRPC_MAX_MESSAGE_BYTES, 4 * 1024 * 1024);

	assert_eq!(GRPC_NOTIFICATION_QUEUE_CAPACITY, 1024);

	assert_eq!(TAURI_OUTBOUND_QUEUE_CAPACITY, 1024);

	assert_eq!(TAURI_COALESCE_CAPACITY, 4096);

	assert_eq!(TAURI_COALESCE_WINDOW_MILLISECONDS, 8);

	assert_eq!(TAURI_COALESCE_MAX_ITEMS, 4096);

	assert_eq!(TAURI_COALESCE_MAX_BYTES, 8 * 1024 * 1024);
}
