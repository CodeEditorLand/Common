//! # Transport::Policy::Render::Rust: render the generated Rust transport-policy projection
//!
//! ## Contract
//!
//! - `Fn(&[String]) -> String`: renders the generated
//!   `Common::Generated::TransportPolicy` projection with packed columns, the
//!   shared `STRINGS` pool, the sorted envelope/coalescing indices and the
//!   channel wire rows from `Wires`.
//! - Pure function; depends only on the authored tables and `Wires`.
//!
//! ## Limits
//!
//! - Emits string constants and table code only; does not read or write files.
//! - The generated output bytes are unchanged from the monolithic module.

/// Render the generated Rust transport-policy projection.
pub fn Fn(Wires: &[String]) -> String {
	let mut Out = String::new();

	Out.push_str("//! # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy\n//!\n//! Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script;\n//! consume through `Common::Generated::TransportPolicy`. Do not edit by hand.\n//!\n//! ## Contract\n//!\n//! - `TRANSPORT_CARRIER_POLICIES` holds one row per carrier; `ResolveTransportCarrier` returns its row.\n//! - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.\n//! - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.\n//! - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.\n//! - The limit constants are the single authored frame, queue, budget and timeout numbers.\n//!\n//! ## Limits\n//!\n//! - Declares policy only; carrier adapters own their I/O loops.\n\n");

	Out.push_str("/// Schema identifier stamped into the projection.\npub const Schema:&str = \"");

	Out.push_str(Schema::Const);

	Out.push_str("\";\n\n/// Projection version.\npub const Version:&str = \"");

	Out.push_str(Version::Const);

	Out.push_str("\";\n\n");

	RustEnum::Fn(
		&mut Out,
		"TransportCarrier",
		&[
			("gRPC", TransportCarrier::Enum::gRPC.As_Str()),
			("WebSocket", TransportCarrier::Enum::WebSocket.As_Str()),
			("MessagePort", TransportCarrier::Enum::MessagePort.As_Str()),
			("TauriIPC", TransportCarrier::Enum::TauriIPC.As_Str()),
			("Stdio", TransportCarrier::Enum::Stdio.As_Str()),
			("IPC", TransportCarrier::Enum::IPC.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"Framing",
		&[
			("gRPCLengthPrefixed", Framing::Enum::gRPCLengthPrefixed.As_Str()),
			("LengthPrefixed", Framing::Enum::LengthPrefixed.As_Str()),
			("StructuredMessage", Framing::Enum::StructuredMessage.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"EnvelopeKind",
		&[
			("Vine", EnvelopeKind::Enum::Vine.As_Str()),
			("JSONRPC", EnvelopeKind::Enum::JSONRPC.As_Str()),
			("Tauri", EnvelopeKind::Enum::Tauri.As_Str()),
			("JSONMessage", EnvelopeKind::Enum::JSONMessage.As_Str()),
			("OpaqueBytes", EnvelopeKind::Enum::OpaqueBytes.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"Correlation",
		&[
			(
				"RequestIdentifier",
				Correlation::Enum::RequestIdentifier.As_Str(),
			),
			("CorrelationID", Correlation::Enum::CorrelationID.As_Str()),
			("NumericID", Correlation::Enum::NumericID.As_Str()),
			("MessageID", Correlation::Enum::MessageID.As_Str()),
			("None", Correlation::Enum::None.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"Cancellation",
		&[
			("gRPCCancel", Cancellation::Enum::gRPCCancel.As_Str()),
			(
				"TauriCancelEnvelope",
				Cancellation::Enum::TauriCancelEnvelope.As_Str(),
			),
			("None", Cancellation::Enum::None.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"ErrorShape",
		&[
			("RPCError", ErrorShape::Enum::RPCError.As_Str()),
			("JSONError", ErrorShape::Enum::JSONError.As_Str()),
			("StructuredError", ErrorShape::Enum::StructuredError.As_Str()),
			("OpaqueBytes", ErrorShape::Enum::OpaqueBytes.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"Backpressure",
		&[
			("Bounded", Backpressure::Enum::Bounded.As_Str()),
			("DropOldest", Backpressure::Enum::DropOldest.As_Str()),
			("None", Backpressure::Enum::None.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"Coalescing",
		&[
			("MergeByKey", Coalescing::Enum::MergeByKey.As_Str()),
			("Bounded", Coalescing::Enum::Bounded.As_Str()),
			("None", Coalescing::Enum::None.As_Str()),
		],
	);

	RustEnum::Fn(
		&mut Out,
		"FieldRole",
		&[
			("Correlation", FieldRole::Enum::Correlation.As_Str()),
			("CancelCorrelation", FieldRole::Enum::CancelCorrelation.As_Str()),
			("Method", FieldRole::Enum::Method.As_Str()),
			("Parameters", FieldRole::Enum::Parameters.As_Str()),
			("Result", FieldRole::Enum::Result.As_Str()),
			("Error", FieldRole::Enum::Error.As_Str()),
			("Origin", FieldRole::Enum::Origin.As_Str()),
			("Kind", FieldRole::Enum::Kind.As_Str()),
			("Type", FieldRole::Enum::Type.As_Str()),
			("Reason", FieldRole::Enum::Reason.As_Str()),
			("Channel", FieldRole::Enum::Channel.As_Str()),
			("MessageType", FieldRole::Enum::MessageType.As_Str()),
			("MessageID", FieldRole::Enum::MessageID.As_Str()),
			("Timestamp", FieldRole::Enum::Timestamp.As_Str()),
			("Payload", FieldRole::Enum::Payload.As_Str()),
			("Metadata", FieldRole::Enum::Metadata.As_Str()),
			("RequestIdentifier", FieldRole::Enum::RequestIdentifier.As_Str()),
			("ChannelID", FieldRole::Enum::ChannelID.As_Str()),
			("Request", FieldRole::Enum::Request.As_Str()),
			("Response", FieldRole::Enum::Response.As_Str()),
			("Notification", FieldRole::Enum::Notification.As_Str()),
			("Cancel", FieldRole::Enum::Cancel.As_Str()),
			("Code", FieldRole::Enum::Code.As_Str()),
			("Message", FieldRole::Enum::Message.As_Str()),
			("Data", FieldRole::Enum::Data.As_Str()),
			("Parameter", FieldRole::Enum::Parameter.As_Str()),
			(
				"RequestIdentifierToCancel",
				FieldRole::Enum::RequestIdentifierToCancel.As_Str(),
			),
		],
	);

	Out.push_str("/// One carrier's policy row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct TransportCarrierPolicy {\n\t/// The carrier.\n\tpub TransportCarrier:TransportCarrier,\n\n\t/// How the carrier frames messages.\n\tpub Framing:Framing,\n\n\t/// Which envelope schema the carrier carries.\n\tpub Envelope:EnvelopeKind,\n\n\t/// How responses are correlated.\n\tpub Correlation:Correlation,\n\n\t/// How in-flight work is cancelled.\n\tpub Cancellation:Cancellation,\n\n\t/// What error payload the carrier returns.\n\tpub ErrorShape:ErrorShape,\n\n\t/// What a slow consumer sees.\n\tpub Backpressure:Backpressure,\n\n\t/// Backpressure capacity; zero only for `None`.\n\tpub Capacity:u32,\n\n\t/// How repeated notifications may be folded.\n\tpub Coalescing:Coalescing,\n}\n\n");

	let mut TransportCarrier_TransportCarrier: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Framing: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Envelope: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Correlation: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Cancellation: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Error_Shape: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Backpressure: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Capacity: Vec<u32> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	let mut TransportCarrier_Coalescing: Vec<u16> =
		Vec::with_capacity(TransportCarrierPolicy::Table::Const.len());

	for Row in TransportCarrierPolicy::Table::Const {
		TransportCarrier_TransportCarrier.push(Row.TransportCarrier as u16);

		TransportCarrier_Framing.push(Row.Framing as u16);

		TransportCarrier_Envelope.push(Row.Envelope as u16);

		TransportCarrier_Correlation.push(Row.Correlation as u16);

		TransportCarrier_Cancellation.push(Row.Cancellation as u16);

		TransportCarrier_Error_Shape.push(Row.ErrorShape as u16);

		TransportCarrier_Backpressure.push(Row.Backpressure as u16);

		TransportCarrier_Capacity.push(Row.Capacity);

		TransportCarrier_Coalescing.push(Row.Coalescing as u16);
	}

	RustColumn::Fn(
		&mut Out,
		"CARRIER_CARRIER",
		"u16",
		&TransportCarrier_TransportCarrier,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_FRAMING",
		"u16",
		&TransportCarrier_Framing,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_ENVELOPE",
		"u16",
		&TransportCarrier_Envelope,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_CORRELATION",
		"u16",
		&TransportCarrier_Correlation,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_CANCELLATION",
		"u16",
		&TransportCarrier_Cancellation,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_ERROR_SHAPE",
		"u16",
		&TransportCarrier_Error_Shape,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_BACKPRESSURE",
		"u16",
		&TransportCarrier_Backpressure,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_CAPACITY",
		"u32",
		&TransportCarrier_Capacity,
	);

	RustColumn::Fn(
		&mut Out,
		"CARRIER_COALESCING",
		"u16",
		&TransportCarrier_Coalescing,
	);

	Out.push_str(
		&"const fn Build_TransportCarriers() -> [TransportCarrierPolicy; COUNT] {\n\tlet mut Rows:[TransportCarrierPolicy; COUNT] = [TransportCarrierPolicy {\n\t\tTransportCarrier:TransportCarrier::gRPC,\n\t\tFraming:Framing::gRPCLengthPrefixed,\n\t\tEnvelope:EnvelopeKind::Vine,\n\t\tCorrelation:Correlation::RequestIdentifier,\n\t\tCancellation:Cancellation::gRPCCancel,\n\t\tErrorShape:ErrorShape::RPCError,\n\t\tBackpressure:Backpressure::Bounded,\n\t\tCapacity:0,\n\t\tCoalescing:Coalescing::None,\n\t}; COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < COUNT {\n\t\tRows[Index] = TransportCarrierPolicy {\n\t\t\tTransportCarrier:TransportCarrier::All[CARRIER_CARRIER[Index] as usize],\n\t\t\tFraming:Framing::All[CARRIER_FRAMING[Index] as usize],\n\t\t\tEnvelope:EnvelopeKind::All[CARRIER_ENVELOPE[Index] as usize],\n\t\t\tCorrelation:Correlation::All[CARRIER_CORRELATION[Index] as usize],\n\t\t\tCancellation:Cancellation::All[CARRIER_CANCELLATION[Index] as usize],\n\t\t\tErrorShape:ErrorShape::All[CARRIER_ERROR_SHAPE[Index] as usize],\n\t\t\tBackpressure:Backpressure::All[CARRIER_BACKPRESSURE[Index] as usize],\n\t\t\tCapacity:CARRIER_CAPACITY[Index],\n\t\t\tCoalescing:Coalescing::All[CARRIER_COALESCING[Index] as usize],\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n"
			.replace("COUNT", &TransportCarrierPolicy::Table::Const.len().to_string()),
	);

	Out.push_str("/// Every carrier policy row in `TransportCarrier::All` order.\npub const TRANSPORT_CARRIER_POLICIES:&[TransportCarrierPolicy] = &Build_TransportCarriers();\n\n/// Resolve one carrier's policy row.\npub fn ResolveTransportCarrier(Value:TransportCarrier) -> &'static TransportCarrierPolicy {\n\t&TRANSPORT_CARRIER_POLICIES[Value as usize]\n}\n\n");

	Out.push_str("/// One envelope field row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct EnvelopeField {\n\t/// The carrier whose envelope declares the field.\n\tpub TransportCarrier:TransportCarrier,\n\n\t/// The semantic role of the field.\n\tpub Role:FieldRole,\n\n\t/// The wire field name.\n\tpub Field:&'static str,\n\n\t/// The wire value type.\n\tpub Type:&'static str,\n\n\t/// Whether the field may be absent.\n\tpub Optional:bool,\n}\n\n");

	let mut Pool: Vec<&'static str> = Vec::new();

	let mut Envelope_TransportCarrier: Vec<u16> =
		Vec::with_capacity(EnvelopeField::Table::Const.len());

	let mut Envelope_Role: Vec<u16> =
		Vec::with_capacity(EnvelopeField::Table::Const.len());

	let mut Envelope_Field: Vec<u16> =
		Vec::with_capacity(EnvelopeField::Table::Const.len());

	let mut Envelope_Type: Vec<u16> =
		Vec::with_capacity(EnvelopeField::Table::Const.len());

	let mut Envelope_Optional: Vec<u16> =
		Vec::with_capacity(EnvelopeField::Table::Const.len());

	for Row in EnvelopeField::Table::Const {
		Envelope_TransportCarrier.push(Row.TransportCarrier as u16);

		Envelope_Role.push(Row.Role as u16);

		Envelope_Optional.push(if Row.Optional { 1 } else { 0 });
	}

	for Row in EnvelopeField::Table::Const {
		Envelope_Field.push(PoolIndex::Fn(&mut Pool, Row.Field));
	}

	for Row in EnvelopeField::Table::Const {
		Envelope_Type.push(PoolIndex::Fn(&mut Pool, Row.Type));
	}

	let mut Coalescing_Channel: Vec<u16> =
		Vec::with_capacity(CoalescingPolicy::Table::Const.len());

	let mut Coalescing_Mode: Vec<u16> =
		Vec::with_capacity(CoalescingPolicy::Table::Const.len());

	let mut Coalescing_Capacity: Vec<u32> =
		Vec::with_capacity(CoalescingPolicy::Table::Const.len());

	let mut Coalescing_Window: Vec<u32> =
		Vec::with_capacity(CoalescingPolicy::Table::Const.len());

	let mut Coalescing_Max_Items: Vec<u32> =
		Vec::with_capacity(CoalescingPolicy::Table::Const.len());

	let mut Coalescing_Max_Bytes: Vec<u32> =
		Vec::with_capacity(CoalescingPolicy::Table::Const.len());

	for Row in CoalescingPolicy::Table::Const {
		Coalescing_Channel.push(PoolIndex::Fn(&mut Pool, Row.Channel));

		Coalescing_Mode.push(Row.Mode as u16);

		Coalescing_Capacity.push(Row.Capacity);

		Coalescing_Window.push(Row.WindowMilliseconds);

		Coalescing_Max_Items.push(Row.MaxItems);

		Coalescing_Max_Bytes.push(Row.MaxBytes);
	}

	Out.push_str("/// Shared transport-policy string pool for envelope field/type and coalescing channel names.\nconst STRINGS:&[&'static str] = &[\n");

	for Value in &Pool {
		Out.push_str("\t\"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Value));

		Out.push_str("\",\n");
	}

	Out.push_str("];\n\nconst fn Text(Pool:&[&'static str], Column:&[u16], Index:usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	RustColumn::Fn(
		&mut Out,
		"ENVELOPE_CARRIER",
		"u16",
		&Envelope_TransportCarrier,
	);

	RustColumn::Fn(&mut Out, "ENVELOPE_ROLE", "u16", &Envelope_Role);

	RustColumn::Fn(&mut Out, "ENVELOPE_FIELD", "u16", &Envelope_Field);

	RustColumn::Fn(&mut Out, "ENVELOPE_TYPE", "u16", &Envelope_Type);

	RustColumn::Fn(&mut Out, "ENVELOPE_OPTIONAL", "u16", &Envelope_Optional);

	Out.push_str(
		&"const fn Build_Envelope_Fields() -> [EnvelopeField; COUNT] {\n\tlet mut Rows:[EnvelopeField; COUNT] = [EnvelopeField {\n\t\tTransportCarrier:TransportCarrier::gRPC,\n\t\tRole:FieldRole::Correlation,\n\t\tField:\"\",\n\t\tType:\"\",\n\t\tOptional:false,\n\t}; COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < COUNT {\n\t\tRows[Index] = EnvelopeField {\n\t\t\tTransportCarrier:TransportCarrier::All[ENVELOPE_CARRIER[Index] as usize],\n\t\t\tRole:FieldRole::All[ENVELOPE_ROLE[Index] as usize],\n\t\t\tField:Text(STRINGS, ENVELOPE_FIELD, Index),\n\t\t\tType:Text(STRINGS, ENVELOPE_TYPE, Index),\n\t\t\tOptional:ENVELOPE_OPTIONAL[Index] != 0,\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n"
			.replace("COUNT", &EnvelopeField::Table::Const.len().to_string()),
	);

	Out.push_str("/// Every envelope field row in carrier then role order.\npub const ENVELOPE_FIELDS:&[EnvelopeField] = &Build_Envelope_Fields();\n\n");

	let mut Envelope_Order: Vec<u16> =
		(0..EnvelopeField::Table::Const.len() as u16).collect();

	Envelope_Order.sort_by_key(|Index| {
		(
			EnvelopeField::Table::Const[*Index as usize].TransportCarrier
				as usize,
			EnvelopeField::Table::Const[*Index as usize].Role as usize,
		)
	});

	Out.push_str("/// Envelope field indices sorted by carrier then role for binary-search lookup.\nconst ENVELOPE_ORDER:&[u16] = &[\n");

	for Index in &Envelope_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n/// Resolve one envelope field row.\npub fn ResolveField(TransportCarrier:TransportCarrier, Role:FieldRole) -> Option<&'static EnvelopeField> {\n\tlet Key = (TransportCarrier as usize, Role as usize);\n\tlet mut Low = 0usize;\n\tlet mut High = ENVELOPE_ORDER.len();\n\twhile Low < High {\n\t\tlet Middle = (Low + High) / 2;\n\t\tlet Index = ENVELOPE_ORDER[Middle] as usize;\n\t\tlet Row = &ENVELOPE_FIELDS[Index];\n\t\tlet Current = (Row.TransportCarrier as usize, Row.Role as usize);\n\t\tif Current == Key {\n\t\t\treturn Some(Row);\n\t\t}\n\t\tif Current < Key {\n\t\t\tLow = Middle + 1;\n\t\t} else {\n\t\t\tHigh = Middle;\n\t\t}\n\t}\n\tNone\n}\n\n");

	Out.push_str("/// One coalescable channel policy row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct CoalescingPolicy {\n\t/// The renderer event channel.\n\tpub Channel:&'static str,\n\n\t/// The merge mode.\n\tpub Mode:Coalescing,\n\n\t/// Maximum pending envelopes before the caller emits inline.\n\tpub Capacity:u32,\n\n\t/// Maximum delay from the first buffered event to its flush.\n\tpub WindowMilliseconds:u32,\n\n\t/// Maximum envelopes folded into one flush pass.\n\tpub MaxItems:u32,\n\n\t/// Maximum estimated payload bytes folded into one flush pass.\n\tpub MaxBytes:u32,\n}\n\n");

	RustColumn::Fn(&mut Out, "COALESCING_CHANNEL", "u16", &Coalescing_Channel);

	RustColumn::Fn(&mut Out, "COALESCING_MODE", "u16", &Coalescing_Mode);

	RustColumn::Fn(
		&mut Out,
		"COALESCING_CAPACITY",
		"u32",
		&Coalescing_Capacity,
	);

	RustColumn::Fn(
		&mut Out,
		"COALESCING_WINDOW_MILLISECONDS",
		"u32",
		&Coalescing_Window,
	);

	RustColumn::Fn(
		&mut Out,
		"COALESCING_MAX_ITEMS",
		"u32",
		&Coalescing_Max_Items,
	);

	RustColumn::Fn(
		&mut Out,
		"COALESCING_MAX_BYTES",
		"u32",
		&Coalescing_Max_Bytes,
	);

	Out.push_str(
		&"const fn Build_Coalescing() -> [CoalescingPolicy; COUNT] {\n\tlet mut Rows:[CoalescingPolicy; COUNT] = [CoalescingPolicy {\n\t\tChannel:\"\",\n\t\tMode:Coalescing::MergeByKey,\n\t\tCapacity:0,\n\t\tWindowMilliseconds:0,\n\t\tMaxItems:0,\n\t\tMaxBytes:0,\n\t}; COUNT];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < COUNT {\n\t\tRows[Index] = CoalescingPolicy {\n\t\t\tChannel:Text(STRINGS, COALESCING_CHANNEL, Index),\n\t\t\tMode:Coalescing::All[COALESCING_MODE[Index] as usize],\n\t\t\tCapacity:COALESCING_CAPACITY[Index],\n\t\t\tWindowMilliseconds:COALESCING_WINDOW_MILLISECONDS[Index],\n\t\t\tMaxItems:COALESCING_MAX_ITEMS[Index],\n\t\t\tMaxBytes:COALESCING_MAX_BYTES[Index],\n\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n"
			.replace("COUNT", &CoalescingPolicy::Table::Const.len().to_string()),
	);

	Out.push_str("/// Every coalescable renderer channel row.\npub const COALESCING_POLICIES:&[CoalescingPolicy] = &Build_Coalescing();\n\n");

	let mut Coalescing_Order: Vec<u16> =
		(0..CoalescingPolicy::Table::Const.len() as u16).collect();

	Coalescing_Order.sort_by(|Left, Right| {
		CoalescingPolicy::Table::Const[*Left as usize]
			.Channel
			.cmp(CoalescingPolicy::Table::Const[*Right as usize].Channel)
	});

	Out.push_str("/// Coalescing policy indices sorted by channel for binary-search lookup.\nconst COALESCING_ORDER:&[u16] = &[\n");

	for Index in &Coalescing_Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n/// Resolve one coalescable channel policy row.\npub fn ResolveCoalescing(Channel:&str) -> Option<&'static CoalescingPolicy> {\n\tlet mut Low = 0usize;\n\tlet mut High = COALESCING_ORDER.len();\n\twhile Low < High {\n\t\tlet Middle = (Low + High) / 2;\n\t\tlet Index = COALESCING_ORDER[Middle] as usize;\n\t\tlet Row = &COALESCING_POLICIES[Index];\n\t\tlet Current = Row.Channel;\n\t\tif Current == Channel {\n\t\t\treturn Some(Row);\n\t\t}\n\t\tif Current < Channel {\n\t\t\tLow = Middle + 1;\n\t\t} else {\n\t\t\tHigh = Middle;\n\t\t}\n\t}\n\tNone\n}\n\n");

	Out.push_str("/// One Common IPC channel's policy row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct ChannelPolicy {\n\t/// The channel wire string.\n\tpub Wire:&'static str,\n\n\t/// The carrier.\n\tpub TransportCarrier:TransportCarrier,\n\n\t/// What a slow consumer sees.\n\tpub Backpressure:Backpressure,\n\n\t/// Backpressure capacity in frames or messages.\n\tpub Capacity:u32,\n\n\t/// How repeated notifications may be folded.\n\tpub Coalescing:Coalescing,\n}\n\n");

	Out.push_str("/// Every Common IPC channel wire in registry order.\nconst CHANNEL_WIRES:&[&str] = &[\n");

	for Wire in Wires {
		Out.push_str("\t\"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Wire));

		Out.push_str("\",\n");
	}

	Out.push_str("];\n\n");

	let Order = SortedWireOrder::Fn(Wires);

	Out.push_str("/// Wire indices sorted by exact wire string for binary-search lookup.\nconst CHANNEL_ORDER:&[u16] = &[\n");

	for Index in &Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\n");

	let _ = write!(
		Out,
		"const fn Build_Channels() -> [ChannelPolicy; {}] {{\n\tlet mut Rows:[ChannelPolicy; {}] = [ChannelPolicy {{\n\t\tWire:\"\",\n\t\tTransportCarrier:TransportCarrier::TauriIPC,\n\t\tBackpressure:Backpressure::DropOldest,\n\t\tCapacity:1024,\n\t\tCoalescing:Coalescing::None,\n\t}}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tRows[Index] = ChannelPolicy {{\n\t\t\tWire:CHANNEL_WIRES[Index],\n\t\t\tTransportCarrier:TransportCarrier::TauriIPC,\n\t\t\tBackpressure:Backpressure::DropOldest,\n\t\t\tCapacity:1024,\n\t\t\tCoalescing:Coalescing::None,\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n",
		Wires.len(),
		Wires.len(),
		Wires.len(),
		Wires.len()
	);

	Out.push_str("/// Every Common IPC channel's policy row in registry order.\npub const CHANNEL_POLICIES:&[ChannelPolicy] = &Build_Channels();\n\n/// Resolve one channel policy row by its wire string.\npub fn ResolveChannel(Wire:&str) -> Option<&'static ChannelPolicy> {\n\tlet mut Low = 0usize;\n\tlet mut High = CHANNEL_ORDER.len();\n\twhile Low < High {\n\t\tlet Middle = (Low + High) / 2;\n\t\tlet Index = CHANNEL_ORDER[Middle] as usize;\n\t\tlet Current = CHANNEL_WIRES[Index];\n\t\tif Current == Wire {\n\t\t\treturn Some(&CHANNEL_POLICIES[Index]);\n\t\t}\n\t\tif Current < Wire {\n\t\t\tLow = Middle + 1;\n\t\t} else {\n\t\t\tHigh = Middle;\n\t\t}\n\t}\n\tNone\n}\n\n");

	Out.push_str("/// gRPC frame header size in bytes (flag plus length).\npub const gRPC_FRAME_HEADER_BYTES:usize = 5;\n\n");

	Out.push_str("/// gRPC frame length offset in bytes.\npub const gRPC_FRAME_LENGTH_OFFSET:usize = 1;\n\n");

	Out.push_str("/// gRPC frame length width in bytes.\npub const gRPC_FRAME_LENGTH_BYTES:usize = 4;\n\n");

	Out.push_str("/// gRPC uncompressed message frame flag.\npub const gRPC_FRAME_FLAG_MESSAGE:u8 = 0;\n\n");

	Out.push_str("/// gRPC-Web trailer frame flag.\npub const gRPC_FRAME_FLAG_TRAILERS:u8 = 0x80;\n\n");

	Out.push_str("/// Connect end-stream frame flag.\npub const gRPC_FRAME_FLAG_END_STREAM:u8 = 2;\n\n");

	Out.push_str("/// Length-prefixed framing header size in bytes.\npub const LENGTH_PREFIX_HEADER_BYTES:usize = 4;\n\n");

	Out.push_str("/// gRPC outbound sink capacity per multiplexer.\npub const gRPC_SINK_CAPACITY:usize = 1024;\n\n");

	Out.push_str("/// gRPC concurrent connection ceiling.\npub const gRPC_MAX_CONNECTIONS:usize = 100;\n\n");

	Out.push_str("/// gRPC concurrent pending request ceiling.\npub const gRPC_MAX_PENDING_REQUESTS:usize = 4096;\n\n");

	Out.push_str("/// gRPC concurrent reverse-RPC task ceiling.\npub const gRPC_MAX_REVERSE_TASKS:usize = 64;\n\n");

	Out.push_str("/// Largest encoded gRPC message in bytes (4 MiB).\npub const gRPC_MAX_MESSAGE_BYTES:usize = 4 * 1024 * 1024;\n\n");

	Out.push_str("/// Default gRPC request timeout in milliseconds.\npub const gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS:u64 = 5_000;\n\n");

	Out.push_str("/// Total gRPC connect budget in milliseconds.\npub const gRPC_CONNECT_BUDGET_MILLISECONDS:u64 = 30_000;\n\n");

	Out.push_str("/// gRPC accepted-connection slot wait in milliseconds.\npub const gRPC_CONNECTION_TIMEOUT_MILLISECONDS:u64 = 30_000;\n\n");

	Out.push_str("/// How long a gRPC cancellation frame may wait for queue capacity.\npub const gRPC_CANCEL_BUDGET_MILLISECONDS:u64 = 1_000;\n\n");

	Out.push_str("/// How long a gRPC notification may wait for queue capacity.\npub const gRPC_NOTIFY_BUDGET_MILLISECONDS:u64 = 5_000;\n\n");

	Out.push_str("/// Bounded gRPC notification coalescer queue capacity.\npub const gRPC_NOTIFICATION_QUEUE_CAPACITY:usize = 1024;\n\n");

	Out.push_str("/// Tauri IPC outbound queue capacity while the connection is down.\npub const TAURI_OUTBOUND_QUEUE_CAPACITY:usize = 1024;\n\n");

	Out.push_str("/// Tauri renderer coalescer pending envelope capacity.\npub const TAURI_COALESCE_CAPACITY:usize = 4096;\n\n");

	Out.push_str("/// Tauri renderer coalescer flush window in milliseconds.\npub const TAURI_COALESCE_WINDOW_MILLISECONDS:u64 = 8;\n\n");

	Out.push_str("/// Tauri renderer coalescer maximum envelopes per flush pass.\npub const TAURI_COALESCE_MAX_ITEMS:usize = 4096;\n\n");

	Out.push_str("/// Tauri renderer coalescer maximum estimated payload bytes per flush pass.\npub const TAURI_COALESCE_MAX_BYTES:usize = 8 * 1024 * 1024;\n\n");

	Out.push_str("/// Tauri invoke command carrying one request.\npub const TAURI_REQUEST_COMMAND:&str = \"MountainIPCInvoke\";\n\n");

	Out.push_str("/// Tauri invoke command carrying one received message or cancel envelope.\npub const TAURI_RECEIVE_COMMAND:&str = \"MountainIPCReceiveMessage\";\n\n");

	Out.push_str("/// Tauri command and event carrying one framed channel message.\npub const TAURI_CHANNEL_FRAME_COMMAND:&str = \"MountainChannelFrame\";\n\n");

	Out.push_str("/// Tombstone registry channel stamped on a Wind cancel envelope.\npub const TAURI_CANCEL_CHANNEL:&str = \"wind\";\n\n");

	Out.push_str("/// Cancel envelope kind.\npub const TAURI_CANCEL_KIND:&str = \"Cancel\";\n\n");

	Out.push_str(
		"/// Cancel envelope type.\npub const TAURI_CANCEL_TYPE:&str = \"cancel\";\n",
	);

	Out.push_str("/// Tauri request correlation field.\npub const TAURI_CORRELATION_FIELD:&str = \"correlationID\";\n\n");

	Out.push_str("/// Tauri request method field.\npub const TAURI_METHOD_FIELD:&str = \"method\";\n\n");

	Out.push_str("/// Tauri request parameters field.\npub const TAURI_PARAMETERS_FIELD:&str = \"params\";\n\n");

	Out.push_str("/// Tauri optional origin field.\npub const TAURI_ORIGIN_FIELD:&str = \"Origin\";\n\n");

	Out.push_str("/// Tauri cancel envelope channel field.\npub const TAURI_CANCEL_CHANNEL_FIELD:&str = \"channel\";\n\n");

	Out.push_str("/// Tauri cancel envelope kind field.\npub const TAURI_CANCEL_KIND_FIELD:&str = \"Kind\";\n\n");

	Out.push_str("/// Tauri cancel envelope type field.\npub const TAURI_CANCEL_TYPE_FIELD:&str = \"Type\";\n\n");

	Out.push_str("/// Tauri cancel envelope correlation field.\npub const TAURI_CANCEL_CORRELATION_FIELD:&str = \"CorrelationID\";\n\n");

	Out.push_str("/// Tauri cancel envelope reason field.\npub const TAURI_CANCEL_REASON_FIELD:&str = \"Reason\";\n\n");

	Out.push_str("/// WebSocket request correlation field.\npub const WEB_SOCKET_ID_FIELD:&str = \"id\";\n\n");

	Out.push_str("/// WebSocket request method field.\npub const WEB_SOCKET_METHOD_FIELD:&str = \"method\";\n\n");

	Out.push_str("/// WebSocket request parameters field.\npub const WEB_SOCKET_PARAMETERS_FIELD:&str = \"params\";\n\n");

	Out.push_str("/// WebSocket response result field.\npub const WEB_SOCKET_RESULT_FIELD:&str = \"result\";\n\n");

	Out.push_str("/// WebSocket response error field.\npub const WEB_SOCKET_ERROR_FIELD:&str = \"error\";\n");

	Out
}

use std::fmt::Write as _;

use super::{
	super::{
		Identity::{Schema, Version},
		Row::{CoalescingPolicy, EnvelopeField, TransportCarrierPolicy},
		Vocabulary::{
			Backpressure,
			Cancellation,
			Coalescing,
			Correlation,
			EnvelopeKind,
			ErrorShape,
			FieldRole,
			Framing,
			TransportCarrier,
		},
	},
	Writer::{PoolIndex, RustColumn, RustEnum, SortedWireOrder},
};
