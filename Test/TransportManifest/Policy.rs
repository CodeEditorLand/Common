//! # Common::Test::TransportManifest::Policy: the generated transport policy agrees with the authored table, channel registry and renderer

/// The authored policy validates, every carrier resolves to one row, every
/// channel wire in the registry has one policy row in the same order, and the
/// envelope, coalescing and limit constants match the carrier contracts.
#[test]
fn Fn() {
	assert!(Common::Transport::Policy::Validate::Table::Fn().is_ok());

	assert_eq!(
		Common::Transport::Policy::Limit::Mist::ReconnectBase::Const,
		[100, 200, 400, 1_000, 2_000]
	);

	assert_eq!(
		Common::Transport::Policy::Limit::Mist::ReconnectCap::Const,
		5_000
	);

	assert_eq!(
		Common::Generated::TransportPolicy::Schema,
		"Land.TransportPolicy/1"
	);

	assert_eq!(Common::Generated::TransportPolicy::Version, "1.0.0");

	use Common::Generated::TransportPolicy::{
		Backpressure,
		CHANNEL_POLICIES,
		COALESCING_POLICIES,
		Cancellation,
		Coalescing,
		Correlation,
		ENVELOPE_FIELDS,
		ErrorShape,
		FieldRole,
		Framing,
		LENGTH_PREFIX_HEADER_BYTES,
		ResolveChannel,
		ResolveCoalescing,
		ResolveField,
		ResolveTransportCarrier,
		TAURI_COALESCE_CAPACITY,
		TAURI_COALESCE_MAX_BYTES,
		TAURI_COALESCE_MAX_ITEMS,
		TAURI_COALESCE_WINDOW_MILLISECONDS,
		TAURI_OUTBOUND_QUEUE_CAPACITY,
		TRANSPORT_CARRIER_POLICIES,
		TransportCarrier,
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

	assert_eq!(TRANSPORT_CARRIER_POLICIES.len(), TransportCarrier::All.len());

	for Value in TransportCarrier::All {
		assert_eq!(ResolveTransportCarrier(*Value).TransportCarrier, *Value);
	}

	let gRPC = ResolveTransportCarrier(TransportCarrier::gRPC);

	assert_eq!(gRPC.Framing, Framing::gRPCLengthPrefixed);

	assert_eq!(gRPC.Correlation, Correlation::RequestIdentifier);

	assert_eq!(gRPC.Cancellation, Cancellation::gRPCCancel);

	assert_eq!(gRPC.ErrorShape, ErrorShape::RPCError);

	assert_eq!(gRPC.Backpressure, Backpressure::Bounded);

	assert_eq!(gRPC.Capacity, 1024);

	assert_eq!(gRPC.Coalescing, Coalescing::Bounded);

	let TAURI = ResolveTransportCarrier(TransportCarrier::TauriIPC);

	assert_eq!(TAURI.Framing, Framing::StructuredMessage);

	assert_eq!(TAURI.Correlation, Correlation::CorrelationID);

	assert_eq!(TAURI.Cancellation, Cancellation::TauriCancelEnvelope);

	assert_eq!(TAURI.ErrorShape, ErrorShape::StructuredError);

	assert_eq!(TAURI.Backpressure, Backpressure::DropOldest);

	assert_eq!(TAURI.Capacity, 1024);

	let SOCKET = ResolveTransportCarrier(TransportCarrier::WebSocket);

	assert_eq!(SOCKET.Correlation, Correlation::NumericID);

	assert_eq!(SOCKET.ErrorShape, ErrorShape::JSONError);

	assert_eq!(SOCKET.Backpressure, Backpressure::Bounded);

	assert_eq!(SOCKET.Capacity, 4096);

	let PORT = ResolveTransportCarrier(TransportCarrier::MessagePort);

	assert_eq!(PORT.Correlation, Correlation::None);

	assert_eq!(PORT.ErrorShape, ErrorShape::OpaqueBytes);

	let STDIO = ResolveTransportCarrier(TransportCarrier::Stdio);

	assert_eq!(STDIO.Framing, Framing::LengthPrefixed);

	assert_eq!(
		STDIO.Envelope,
		Common::Generated::TransportPolicy::EnvelopeKind::OpaqueBytes
	);

	let IPC = ResolveTransportCarrier(TransportCarrier::IPC);

	assert_eq!(IPC.Framing, Framing::LengthPrefixed);

	assert_eq!(IPC.Correlation, Correlation::MessageID);

	assert_eq!(
		ResolveField(TransportCarrier::gRPC, FieldRole::Request)
			.expect("gRPC request field")
			.Field,
		"request"
	);

	assert!(
		ResolveField(TransportCarrier::gRPC, FieldRole::Request)
			.expect("gRPC request field")
			.Optional
	);

	assert_eq!(
		ResolveField(TransportCarrier::TauriIPC, FieldRole::Correlation)
			.expect("Tauri correlation field")
			.Field,
		"correlationID"
	);

	assert_eq!(
		ResolveField(TransportCarrier::TauriIPC, FieldRole::CancelCorrelation)
			.expect("Tauri cancel correlation field")
			.Field,
		"CorrelationID"
	);

	assert_eq!(
		ResolveField(TransportCarrier::WebSocket, FieldRole::Correlation)
			.expect("WebSocket correlation field")
			.Field,
		"id"
	);

	assert!(
		ResolveField(TransportCarrier::MessagePort, FieldRole::Correlation)
			.is_none()
	);

	for Row in ENVELOPE_FIELDS {
		let Found = ResolveField(Row.TransportCarrier, Row.Role)
			.expect("envelope field row");

		assert_eq!(Found.Field, Row.Field);
	}

	assert!(
		ResolveField(TransportCarrier::Stdio, FieldRole::Correlation).is_none()
	);

	assert!(!COALESCING_POLICIES.is_empty());

	for Row in COALESCING_POLICIES {
		let Resolved =
			ResolveCoalescing(Row.Channel).expect("coalescing row resolves");

		assert_eq!(Resolved.Channel, Row.Channel);

		assert_eq!(Resolved.Mode, Row.Mode);

		assert_eq!(Row.Mode, Coalescing::MergeByKey);

		assert!(Row.Capacity > 0);

		assert!(Row.WindowMilliseconds > 0);

		assert!(Row.MaxItems > 0);

		assert!(Row.MaxBytes > 0);
	}

	assert!(ResolveCoalescing("sky://scm/command").is_none());

	assert!(ResolveCoalescing("sky://not-coalescable").is_none());

	let Wires: Vec<String> = Common::IPC::Channel::Enum::All()
		.iter()
		.map(|Each| Each.AsStr().to_string())
		.collect();

	assert!(Common::Transport::Policy::Validate::Wire::Fn(&Wires).is_ok());

	assert!(!Wires.is_empty());

	assert_eq!(CHANNEL_POLICIES.len(), Wires.len());

	for (Index, Wire) in Wires.iter().enumerate() {
		let Row = ResolveChannel(Wire).expect("channel policy row");

		assert_eq!(CHANNEL_POLICIES[Index].Wire, Wire.as_str());

		assert_eq!(Row.Wire, Wire.as_str());

		assert_eq!(Row.TransportCarrier, TransportCarrier::TauriIPC);

		assert_eq!(Row.Backpressure, Backpressure::DropOldest);

		assert!(Row.Capacity > 0);

		assert_eq!(Row.Coalescing, Coalescing::None);
	}

	assert!(ResolveChannel("missing:wire").is_none());

	assert!(
		Common::Transport::Policy::Validate::Wire::Fn(&[
			String::from("duplicate:wire"),
			String::from("duplicate:wire"),
		])
		.is_err()
	);

	assert_eq!(
		gRPC_FRAME_HEADER_BYTES,
		gRPC_FRAME_LENGTH_OFFSET + gRPC_FRAME_LENGTH_BYTES
	);

	assert_ne!(gRPC_FRAME_FLAG_TRAILERS, gRPC_FRAME_FLAG_MESSAGE);

	assert_ne!(gRPC_FRAME_FLAG_END_STREAM, gRPC_FRAME_FLAG_MESSAGE);

	assert_eq!(gRPC_FRAME_FLAG_TRAILERS & gRPC_FRAME_FLAG_END_STREAM, 0);

	assert!(LENGTH_PREFIX_HEADER_BYTES > 0);

	assert!(gRPC_SINK_CAPACITY > 0);

	assert!(gRPC_MAX_MESSAGE_BYTES > 0);

	assert!(gRPC_NOTIFICATION_QUEUE_CAPACITY > 0);

	assert!(TAURI_OUTBOUND_QUEUE_CAPACITY > 0);

	assert!(TAURI_COALESCE_CAPACITY > 0);

	assert!(TAURI_COALESCE_WINDOW_MILLISECONDS > 0);

	assert!(TAURI_COALESCE_MAX_ITEMS > 0);

	assert!(TAURI_COALESCE_MAX_BYTES > 0);
}
