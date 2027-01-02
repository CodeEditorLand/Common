//! # Transport::Policy::Render::Rust: render the generated Rust transport-policy projection
//!
//! ## Contract
//!
//! - `Fn(&[String]) -> Result<String, String>`: renders the generated
//!   `Common::Generated::TransportPolicy` projection with packed columns, the
//!   shared `STRINGS` pool, the sorted envelope/coalescing indices and the
//!   channel wire rows from `Wires`, composed as `quote!` tokens through
//!   `Hosted::Code` (`Pool`, `Literal`, `Ident`) and formatted through strict
//!   `Hosted::Code::Try_Pretty` (syn + prettyplease); a parse failure is
//!   returned as `Err` instead of the raw token-stream fallback.
//! - Pure function; depends only on the authored tables and `Wires`.
//!
//! ## Limits
//!
//! - Emits string constants and table code only; does not read or write files.
//! - Generated formatting follows `Hosted::Code::Try_Pretty` (prettyplease).

/// Render the generated Rust transport-policy projection.
pub fn Fn(Wires: &[String]) -> Result<String, String> {
	const Header: &str = r#"//! # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy
//!
//! Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script;
//! consume through `Common::Generated::TransportPolicy`. Do not edit by hand.
//!
//! ## Contract
//!
//! - `TRANSPORT_CARRIER_POLICIES` holds one row per carrier; `ResolveTransportCarrier` returns its row.
//! - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.
//! - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.
//! - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.
//! - The limit constants are the single authored frame, queue, budget and timeout numbers.
//!
//! ## Limits
//!
//! - Declares policy only; carrier adapters own their I/O loops.
"#;

	let Carrier_TransportCarrier: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.TransportCarrier as u16)
		.collect();

	let Carrier_Framing: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.Framing as u16)
		.collect();

	let Carrier_Envelope: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.Envelope as u16)
		.collect();

	let Carrier_Correlation: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.Correlation as u16)
		.collect();

	let Carrier_Cancellation: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.Cancellation as u16)
		.collect();

	let Carrier_Error_Shape: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.ErrorShape as u16)
		.collect();

	let Carrier_Backpressure: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.Backpressure as u16)
		.collect();

	let Carrier_Capacity: Vec<u32> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.Capacity)
		.collect();

	let Carrier_Coalescing: Vec<u16> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| Row.Coalescing as u16)
		.collect();

	let Carrier_Count =
		proc_macro2::Literal::usize_unsuffixed(TransportCarrierPolicy::Table::Const.len());

	let Carrier_Columns = vec![
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"CARRIER_CARRIER",
			&Carrier_TransportCarrier,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16("CARRIER_FRAMING", &Carrier_Framing),
		Hosted::Code::Pool::Pool::Render_Column_u16("CARRIER_ENVELOPE", &Carrier_Envelope),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"CARRIER_CORRELATION",
			&Carrier_Correlation,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"CARRIER_CANCELLATION",
			&Carrier_Cancellation,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"CARRIER_ERROR_SHAPE",
			&Carrier_Error_Shape,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"CARRIER_BACKPRESSURE",
			&Carrier_Backpressure,
		),
		RustColumn::Fn("CARRIER_CAPACITY", &Carrier_Capacity),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"CARRIER_COALESCING",
			&Carrier_Coalescing,
		),
	];

	let Enum_Tokens = vec![
		RustEnum::Fn(
			"TransportCarrier",
			&[
				("gRPC", TransportCarrier::Enum::gRPC.As_Str()),
				("WebSocket", TransportCarrier::Enum::WebSocket.As_Str()),
				("MessagePort", TransportCarrier::Enum::MessagePort.As_Str()),
				("TauriIPC", TransportCarrier::Enum::TauriIPC.As_Str()),
				("Stdio", TransportCarrier::Enum::Stdio.As_Str()),
				("IPC", TransportCarrier::Enum::IPC.As_Str()),
			],
		),
		RustEnum::Fn(
			"Framing",
			&[
				("gRPCLengthPrefixed", Framing::Enum::gRPCLengthPrefixed.As_Str()),
				("LengthPrefixed", Framing::Enum::LengthPrefixed.As_Str()),
				("StructuredMessage", Framing::Enum::StructuredMessage.As_Str()),
			],
		),
		RustEnum::Fn(
			"EnvelopeKind",
			&[
				("Vine", EnvelopeKind::Enum::Vine.As_Str()),
				("JSONRPC", EnvelopeKind::Enum::JSONRPC.As_Str()),
				("Tauri", EnvelopeKind::Enum::Tauri.As_Str()),
				("JSONMessage", EnvelopeKind::Enum::JSONMessage.As_Str()),
				("OpaqueBytes", EnvelopeKind::Enum::OpaqueBytes.As_Str()),
			],
		),
		RustEnum::Fn(
			"Correlation",
			&[
				("RequestIdentifier", Correlation::Enum::RequestIdentifier.As_Str()),
				("CorrelationID", Correlation::Enum::CorrelationID.As_Str()),
				("NumericID", Correlation::Enum::NumericID.As_Str()),
				("MessageID", Correlation::Enum::MessageID.As_Str()),
				("None", Correlation::Enum::None.As_Str()),
			],
		),
		RustEnum::Fn(
			"Cancellation",
			&[
				("gRPCCancel", Cancellation::Enum::gRPCCancel.As_Str()),
				("TauriCancelEnvelope", Cancellation::Enum::TauriCancelEnvelope.As_Str()),
				("None", Cancellation::Enum::None.As_Str()),
			],
		),
		RustEnum::Fn(
			"ErrorShape",
			&[
				("RPCError", ErrorShape::Enum::RPCError.As_Str()),
				("JSONError", ErrorShape::Enum::JSONError.As_Str()),
				("StructuredError", ErrorShape::Enum::StructuredError.As_Str()),
				("OpaqueBytes", ErrorShape::Enum::OpaqueBytes.As_Str()),
			],
		),
		RustEnum::Fn(
			"Backpressure",
			&[
				("Bounded", Backpressure::Enum::Bounded.As_Str()),
				("DropOldest", Backpressure::Enum::DropOldest.As_Str()),
				("None", Backpressure::Enum::None.As_Str()),
			],
		),
		RustEnum::Fn(
			"Coalescing",
			&[
				("MergeByKey", Coalescing::Enum::MergeByKey.As_Str()),
				("Bounded", Coalescing::Enum::Bounded.As_Str()),
				("None", Coalescing::Enum::None.As_Str()),
			],
		),
		RustEnum::Fn(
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
				("RequestIdentifierToCancel", FieldRole::Enum::RequestIdentifierToCancel.As_Str()),
			],
		),
	];

	let mut Pool = Hosted::Code::Pool::Pool::Empty();

	let Envelope_TransportCarrier: Vec<u16> = EnvelopeField::Table::Const
		.iter()
		.map(|Row| Row.TransportCarrier as u16)
		.collect();

	let Envelope_Role: Vec<u16> = EnvelopeField::Table::Const
		.iter()
		.map(|Row| Row.Role as u16)
		.collect();

	let Envelope_Field: Vec<u16> = EnvelopeField::Table::Const
		.iter()
		.map(|Row| Pool.Intern(Row.Field))
		.collect();

	let Envelope_Type: Vec<u16> = EnvelopeField::Table::Const
		.iter()
		.map(|Row| Pool.Intern(Row.Type))
		.collect();

	let Envelope_Optional: Vec<u16> = EnvelopeField::Table::Const
		.iter()
		.map(|Row| if Row.Optional { 1 } else { 0 })
		.collect();

	let Coalescing_Channel: Vec<u16> = CoalescingPolicy::Table::Const
		.iter()
		.map(|Row| Pool.Intern(Row.Channel))
		.collect();

	let Coalescing_Mode: Vec<u16> = CoalescingPolicy::Table::Const
		.iter()
		.map(|Row| Row.Mode as u16)
		.collect();

	let Coalescing_Capacity: Vec<u32> = CoalescingPolicy::Table::Const
		.iter()
		.map(|Row| Row.Capacity)
		.collect();

	let Coalescing_Window: Vec<u32> = CoalescingPolicy::Table::Const
		.iter()
		.map(|Row| Row.WindowMilliseconds)
		.collect();

	let Coalescing_Max_Items: Vec<u32> = CoalescingPolicy::Table::Const
		.iter()
		.map(|Row| Row.MaxItems)
		.collect();

	let Coalescing_Max_Bytes: Vec<u32> = CoalescingPolicy::Table::Const
		.iter()
		.map(|Row| Row.MaxBytes)
		.collect();

	let Strings = Pool.Render_Strings("STRINGS");

	let Text_Fn = Hosted::Code::Pool::Pool::Render_Text_Fn("Text");

	let Envelope_Columns = vec![
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"ENVELOPE_CARRIER",
			&Envelope_TransportCarrier,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16("ENVELOPE_ROLE", &Envelope_Role),
		Hosted::Code::Pool::Pool::Render_Column_u16("ENVELOPE_FIELD", &Envelope_Field),
		Hosted::Code::Pool::Pool::Render_Column_u16("ENVELOPE_TYPE", &Envelope_Type),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"ENVELOPE_OPTIONAL",
			&Envelope_Optional,
		),
	];

	let Coalescing_Columns = vec![
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"COALESCING_CHANNEL",
			&Coalescing_Channel,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16("COALESCING_MODE", &Coalescing_Mode),
		RustColumn::Fn("COALESCING_CAPACITY", &Coalescing_Capacity),
		RustColumn::Fn("COALESCING_WINDOW_MILLISECONDS", &Coalescing_Window),
		RustColumn::Fn("COALESCING_MAX_ITEMS", &Coalescing_Max_Items),
		RustColumn::Fn("COALESCING_MAX_BYTES", &Coalescing_Max_Bytes),
	];

	let Envelope_Count =
		proc_macro2::Literal::usize_unsuffixed(EnvelopeField::Table::Const.len());

	let Coalescing_Count =
		proc_macro2::Literal::usize_unsuffixed(CoalescingPolicy::Table::Const.len());

	let Channel_Count = proc_macro2::Literal::usize_unsuffixed(Wires.len());

	let mut Envelope_Order: Vec<u16> =
		(0..EnvelopeField::Table::Const.len() as u16).collect();

	Envelope_Order.sort_by_key(|Index| {
		(
			EnvelopeField::Table::Const[*Index as usize].TransportCarrier as usize,
			EnvelopeField::Table::Const[*Index as usize].Role as usize,
		)
	});

	let Envelope_Order_Literals: Vec<proc_macro2::Literal> = Envelope_Order
		.iter()
		.map(|Index| proc_macro2::Literal::u16_unsuffixed(*Index))
		.collect();

	let mut Coalescing_Order: Vec<u16> =
		(0..CoalescingPolicy::Table::Const.len() as u16).collect();

	Coalescing_Order.sort_by(|Left, Right| {
		CoalescingPolicy::Table::Const[*Left as usize]
			.Channel
			.cmp(CoalescingPolicy::Table::Const[*Right as usize].Channel)
	});

	let Coalescing_Order_Literals: Vec<proc_macro2::Literal> = Coalescing_Order
		.iter()
		.map(|Index| proc_macro2::Literal::u16_unsuffixed(*Index))
		.collect();

	let Wire_Literals: Vec<syn::LitStr> =
		Wires.iter().map(|Wire| Rust_Literal::Fn(Wire)).collect();

	let Channel_Order_Literals: Vec<proc_macro2::Literal> = SortedWireOrder::Fn(Wires)
		.iter()
		.map(|Index| proc_macro2::Literal::u16_unsuffixed(*Index as u16))
		.collect();

	let Schema_Literal = Rust_Literal::Fn(Schema::Const);

	let Version_Literal = Rust_Literal::Fn(Version::Const);

	let gRPC_FRAME_HEADER_BYTES =
		proc_macro2::Literal::usize_unsuffixed(Limit::Frame::HeaderBytes::Const);

	let gRPC_FRAME_LENGTH_OFFSET =
		proc_macro2::Literal::usize_unsuffixed(Limit::Frame::LengthOffset::Const);

	let gRPC_FRAME_LENGTH_BYTES =
		proc_macro2::Literal::usize_unsuffixed(Limit::Frame::LengthBytes::Const);

	let gRPC_FRAME_FLAG_MESSAGE =
		proc_macro2::Literal::u8_unsuffixed(Limit::Frame::FlagMessage::Const);

	let gRPC_FRAME_FLAG_TRAILERS =
		proc_macro2::Literal::u8_unsuffixed(Limit::Frame::FlagTrailers::Const);

	let gRPC_FRAME_FLAG_END_STREAM =
		proc_macro2::Literal::u8_unsuffixed(Limit::Frame::FlagEndStream::Const);

	let LENGTH_PREFIX_HEADER_BYTES =
		proc_macro2::Literal::usize_unsuffixed(Limit::Frame::LengthPrefixHeaderBytes::Const);

	let gRPC_SINK_CAPACITY =
		proc_macro2::Literal::usize_unsuffixed(Limit::gRPC::Capacity::SinkCapacity::Const);

	let gRPC_MAX_CONNECTIONS =
		proc_macro2::Literal::usize_unsuffixed(Limit::gRPC::Capacity::MaxConnections::Const);

	let gRPC_MAX_PENDING_REQUESTS =
		proc_macro2::Literal::usize_unsuffixed(Limit::gRPC::Capacity::MaxPendingRequests::Const);

	let gRPC_MAX_REVERSE_TASKS =
		proc_macro2::Literal::usize_unsuffixed(Limit::gRPC::Capacity::MaxReverseTasks::Const);

	let gRPC_MAX_MESSAGE_BYTES =
		proc_macro2::Literal::usize_unsuffixed(Limit::gRPC::Capacity::MaxMessageBytes::Const);

	let gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS = proc_macro2::Literal::u64_unsuffixed(
		Limit::gRPC::Budget::DefaultRequestTimeoutMilliseconds::Const,
	);

	let gRPC_CONNECT_BUDGET_MILLISECONDS = proc_macro2::Literal::u64_unsuffixed(
		Limit::gRPC::Budget::ConnectBudgetMilliseconds::Const,
	);

	let gRPC_CONNECTION_TIMEOUT_MILLISECONDS = proc_macro2::Literal::u64_unsuffixed(
		Limit::gRPC::Budget::ConnectionTimeoutMilliseconds::Const,
	);

	let gRPC_CANCEL_BUDGET_MILLISECONDS = proc_macro2::Literal::u64_unsuffixed(
		Limit::gRPC::Budget::CancelBudgetMilliseconds::Const,
	);

	let gRPC_NOTIFY_BUDGET_MILLISECONDS = proc_macro2::Literal::u64_unsuffixed(
		Limit::gRPC::Budget::NotifyBudgetMilliseconds::Const,
	);

	let gRPC_NOTIFICATION_QUEUE_CAPACITY = proc_macro2::Literal::usize_unsuffixed(
		Limit::gRPC::Capacity::NotificationQueueCapacity::Const,
	);

	let TAURI_OUTBOUND_QUEUE_CAPACITY =
		proc_macro2::Literal::usize_unsuffixed(Limit::Tauri::OutboundQueueCapacity::Const);

	let TAURI_COALESCE_CAPACITY =
		proc_macro2::Literal::usize_unsuffixed(Limit::Tauri::CoalesceCapacity::Const);

	let TAURI_COALESCE_WINDOW_MILLISECONDS =
		proc_macro2::Literal::u64_unsuffixed(Limit::Tauri::CoalesceWindowMilliseconds::Const);

	let TAURI_COALESCE_MAX_ITEMS =
		proc_macro2::Literal::usize_unsuffixed(Limit::Tauri::CoalesceMaxItems::Const);

	let TAURI_COALESCE_MAX_BYTES =
		proc_macro2::Literal::usize_unsuffixed(Limit::Tauri::CoalesceMaxBytes::Const);

	let TAURI_REQUEST_COMMAND =
		Rust_Literal::Fn(Wire::Tauri::Command::RequestCommand::Const);

	let TAURI_RECEIVE_COMMAND =
		Rust_Literal::Fn(Wire::Tauri::Command::ReceiveCommand::Const);

	let TAURI_CHANNEL_FRAME_COMMAND =
		Rust_Literal::Fn(Wire::Tauri::Command::ChannelFrameCommand::Const);

	let TAURI_CANCEL_CHANNEL = Rust_Literal::Fn(Wire::Tauri::Envelope::CancelChannel::Const);

	let TAURI_CANCEL_KIND = Rust_Literal::Fn(Wire::Tauri::Envelope::CancelKind::Const);

	let TAURI_CANCEL_TYPE = Rust_Literal::Fn(Wire::Tauri::Envelope::CancelType::Const);

	let TAURI_CORRELATION_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Request::CorrelationField::Const);

	let TAURI_METHOD_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Request::MethodField::Const);

	let TAURI_PARAMETERS_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Request::ParametersField::Const);

	let TAURI_ORIGIN_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Request::OriginField::Const);

	let TAURI_CANCEL_CHANNEL_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Cancel::CancelChannelField::Const);

	let TAURI_CANCEL_KIND_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Cancel::CancelKindField::Const);

	let TAURI_CANCEL_TYPE_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Cancel::CancelTypeField::Const);

	let TAURI_CANCEL_CORRELATION_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Cancel::CancelCorrelationField::Const);

	let TAURI_CANCEL_REASON_FIELD =
		Rust_Literal::Fn(Wire::Tauri::Field::Cancel::CancelReasonField::Const);

	let WEB_SOCKET_ID_FIELD = Rust_Literal::Fn(Wire::WebSocket::IDField::Const);

	let WEB_SOCKET_METHOD_FIELD = Rust_Literal::Fn(Wire::WebSocket::MethodField::Const);

	let WEB_SOCKET_PARAMETERS_FIELD =
		Rust_Literal::Fn(Wire::WebSocket::ParametersField::Const);

	let WEB_SOCKET_RESULT_FIELD = Rust_Literal::Fn(Wire::WebSocket::ResultField::Const);

	let WEB_SOCKET_ERROR_FIELD = Rust_Literal::Fn(Wire::WebSocket::ErrorField::Const);

	let Tokens = quote! {
		/// Schema identifier stamped into the projection.
		pub const Schema:&str = #Schema_Literal;

		/// Projection version.
		pub const Version:&str = #Version_Literal;

		#(#Enum_Tokens)*

		/// One carrier's policy row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct TransportCarrierPolicy {
			/// The carrier.
			pub TransportCarrier:TransportCarrier,

			/// How the carrier frames messages.
			pub Framing:Framing,

			/// Which envelope schema the carrier carries.
			pub Envelope:EnvelopeKind,

			/// How responses are correlated.
			pub Correlation:Correlation,

			/// How in-flight work is cancelled.
			pub Cancellation:Cancellation,

			/// What error payload the carrier returns.
			pub ErrorShape:ErrorShape,

			/// What a slow consumer sees.
			pub Backpressure:Backpressure,

			/// Backpressure capacity; zero only for `None`.
			pub Capacity:u32,

			/// How repeated notifications may be folded.
			pub Coalescing:Coalescing,
		}

		#(#Carrier_Columns)*

		const fn Build_TransportCarriers() -> [TransportCarrierPolicy; #Carrier_Count] {
			let mut Rows:[TransportCarrierPolicy; #Carrier_Count] = [TransportCarrierPolicy {
				TransportCarrier:TransportCarrier::gRPC,
				Framing:Framing::gRPCLengthPrefixed,
				Envelope:EnvelopeKind::Vine,
				Correlation:Correlation::RequestIdentifier,
				Cancellation:Cancellation::gRPCCancel,
				ErrorShape:ErrorShape::RPCError,
				Backpressure:Backpressure::Bounded,
				Capacity:0,
				Coalescing:Coalescing::None,
			}; #Carrier_Count];

			let mut Index = 0usize;

			while Index < #Carrier_Count {
				Rows[Index] = TransportCarrierPolicy {
					TransportCarrier:TransportCarrier::All[CARRIER_CARRIER[Index] as usize],
					Framing:Framing::All[CARRIER_FRAMING[Index] as usize],
					Envelope:EnvelopeKind::All[CARRIER_ENVELOPE[Index] as usize],
					Correlation:Correlation::All[CARRIER_CORRELATION[Index] as usize],
					Cancellation:Cancellation::All[CARRIER_CANCELLATION[Index] as usize],
					ErrorShape:ErrorShape::All[CARRIER_ERROR_SHAPE[Index] as usize],
					Backpressure:Backpressure::All[CARRIER_BACKPRESSURE[Index] as usize],
					Capacity:CARRIER_CAPACITY[Index],
					Coalescing:Coalescing::All[CARRIER_COALESCING[Index] as usize],
				};

				Index += 1;
			}

			Rows
		}

		/// Every carrier policy row in `TransportCarrier::All` order.
		pub const TRANSPORT_CARRIER_POLICIES:&[TransportCarrierPolicy] = &Build_TransportCarriers();

		/// Resolve one carrier's policy row.
		pub fn ResolveTransportCarrier(Value:TransportCarrier) -> &'static TransportCarrierPolicy {
			&TRANSPORT_CARRIER_POLICIES[Value as usize]
		}

		/// One envelope field row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct EnvelopeField {
			/// The carrier whose envelope declares the field.
			pub TransportCarrier:TransportCarrier,

			/// The semantic role of the field.
			pub Role:FieldRole,

			/// The wire field name.
			pub Field:&'static str,

			/// The wire value type.
			pub Type:&'static str,

			/// Whether the field may be absent.
			pub Optional:bool,
		}

		/// Shared transport-policy string pool for envelope field/type and coalescing channel names.
		#Strings

		#Text_Fn

		#(#Envelope_Columns)*

		const fn Build_Envelope_Fields() -> [EnvelopeField; #Envelope_Count] {
			let mut Rows:[EnvelopeField; #Envelope_Count] = [EnvelopeField {
				TransportCarrier:TransportCarrier::gRPC,
				Role:FieldRole::Correlation,
				Field:"",
				Type:"",
				Optional:false,
			}; #Envelope_Count];

			let mut Index = 0usize;

			while Index < #Envelope_Count {
				Rows[Index] = EnvelopeField {
					TransportCarrier:TransportCarrier::All[ENVELOPE_CARRIER[Index] as usize],
					Role:FieldRole::All[ENVELOPE_ROLE[Index] as usize],
					Field:Text(STRINGS, ENVELOPE_FIELD, Index),
					Type:Text(STRINGS, ENVELOPE_TYPE, Index),
					Optional:ENVELOPE_OPTIONAL[Index] != 0,
				};

				Index += 1;
			}

			Rows
		}

		/// Every envelope field row in carrier then role order.
		pub const ENVELOPE_FIELDS:&[EnvelopeField] = &Build_Envelope_Fields();

		/// Envelope field indices sorted by carrier then role for binary-search lookup.
		const ENVELOPE_ORDER:&[u16] = &[ #(#Envelope_Order_Literals),* ];

		/// Resolve one envelope field row.
		pub fn ResolveField(TransportCarrier:TransportCarrier, Role:FieldRole) -> Option<&'static EnvelopeField> {
			let Key = (TransportCarrier as usize, Role as usize);
			let mut Low = 0usize;
			let mut High = ENVELOPE_ORDER.len();
			while Low < High {
				let Middle = (Low + High) / 2;
				let Index = ENVELOPE_ORDER[Middle] as usize;
				let Row = &ENVELOPE_FIELDS[Index];
				let Current = (Row.TransportCarrier as usize, Row.Role as usize);
				if Current == Key {
					return Some(Row);
				}
				if Current < Key {
					Low = Middle + 1;
				} else {
					High = Middle;
				}
			}
			None
		}

		/// One coalescable channel policy row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct CoalescingPolicy {
			/// The renderer event channel.
			pub Channel:&'static str,

			/// The merge mode.
			pub Mode:Coalescing,

			/// Maximum pending envelopes before the caller emits inline.
			pub Capacity:u32,

			/// Maximum delay from the first buffered event to its flush.
			pub WindowMilliseconds:u32,

			/// Maximum envelopes folded into one flush pass.
			pub MaxItems:u32,

			/// Maximum estimated payload bytes folded into one flush pass.
			pub MaxBytes:u32,
		}

		#(#Coalescing_Columns)*

		const fn Build_Coalescing() -> [CoalescingPolicy; #Coalescing_Count] {
			let mut Rows:[CoalescingPolicy; #Coalescing_Count] = [CoalescingPolicy {
				Channel:"",
				Mode:Coalescing::MergeByKey,
				Capacity:0,
				WindowMilliseconds:0,
				MaxItems:0,
				MaxBytes:0,
			}; #Coalescing_Count];

			let mut Index = 0usize;

			while Index < #Coalescing_Count {
				Rows[Index] = CoalescingPolicy {
					Channel:Text(STRINGS, COALESCING_CHANNEL, Index),
					Mode:Coalescing::All[COALESCING_MODE[Index] as usize],
					Capacity:COALESCING_CAPACITY[Index],
					WindowMilliseconds:COALESCING_WINDOW_MILLISECONDS[Index],
					MaxItems:COALESCING_MAX_ITEMS[Index],
					MaxBytes:COALESCING_MAX_BYTES[Index],
				};

				Index += 1;
			}

			Rows
		}

		/// Every coalescable renderer channel row.
		pub const COALESCING_POLICIES:&[CoalescingPolicy] = &Build_Coalescing();

		/// Coalescing policy indices sorted by channel for binary-search lookup.
		const COALESCING_ORDER:&[u16] = &[ #(#Coalescing_Order_Literals),* ];

		/// Resolve one coalescable channel policy row.
		pub fn ResolveCoalescing(Channel:&str) -> Option<&'static CoalescingPolicy> {
			let mut Low = 0usize;
			let mut High = COALESCING_ORDER.len();
			while Low < High {
				let Middle = (Low + High) / 2;
				let Index = COALESCING_ORDER[Middle] as usize;
				let Row = &COALESCING_POLICIES[Index];
				let Current = Row.Channel;
				if Current == Channel {
					return Some(Row);
				}
				if Current < Channel {
					Low = Middle + 1;
				} else {
					High = Middle;
				}
			}
			None
		}

		/// One Common IPC channel's policy row.
		#[derive(Clone, Copy, Debug, PartialEq, Eq)]
		pub struct ChannelPolicy {
			/// The channel wire string.
			pub Wire:&'static str,

			/// The carrier.
			pub TransportCarrier:TransportCarrier,

			/// What a slow consumer sees.
			pub Backpressure:Backpressure,

			/// Backpressure capacity in frames or messages.
			pub Capacity:u32,

			/// How repeated notifications may be folded.
			pub Coalescing:Coalescing,
		}

		/// Every Common IPC channel wire in registry order.
		const CHANNEL_WIRES:&[&str] = &[ #(#Wire_Literals),* ];

		/// Wire indices sorted by exact wire string for binary-search lookup.
		const CHANNEL_ORDER:&[u16] = &[ #(#Channel_Order_Literals),* ];

		const fn Build_Channels() -> [ChannelPolicy; #Channel_Count] {
			let mut Rows:[ChannelPolicy; #Channel_Count] = [ChannelPolicy {
				Wire:"",
				TransportCarrier:TransportCarrier::TauriIPC,
				Backpressure:Backpressure::DropOldest,
				Capacity:1024,
				Coalescing:Coalescing::None,
			}; #Channel_Count];

			let mut Index = 0usize;

			while Index < #Channel_Count {
				Rows[Index] = ChannelPolicy {
					Wire:CHANNEL_WIRES[Index],
					TransportCarrier:TransportCarrier::TauriIPC,
					Backpressure:Backpressure::DropOldest,
					Capacity:1024,
					Coalescing:Coalescing::None,
				};

				Index += 1;
			}

			Rows
		}

		/// Every Common IPC channel's policy row in registry order.
		pub const CHANNEL_POLICIES:&[ChannelPolicy] = &Build_Channels();

		/// Resolve one channel policy row by its wire string.
		pub fn ResolveChannel(Wire:&str) -> Option<&'static ChannelPolicy> {
			let mut Low = 0usize;
			let mut High = CHANNEL_ORDER.len();
			while Low < High {
				let Middle = (Low + High) / 2;
				let Index = CHANNEL_ORDER[Middle] as usize;
				let Current = CHANNEL_WIRES[Index];
				if Current == Wire {
					return Some(&CHANNEL_POLICIES[Index]);
				}
				if Current < Wire {
					Low = Middle + 1;
				} else {
					High = Middle;
				}
			}
			None
		}

		/// gRPC frame header size in bytes (flag plus length).
		pub const gRPC_FRAME_HEADER_BYTES:usize = #gRPC_FRAME_HEADER_BYTES;

		/// gRPC frame length offset in bytes.
		pub const gRPC_FRAME_LENGTH_OFFSET:usize = #gRPC_FRAME_LENGTH_OFFSET;

		/// gRPC frame length width in bytes.
		pub const gRPC_FRAME_LENGTH_BYTES:usize = #gRPC_FRAME_LENGTH_BYTES;

		/// gRPC uncompressed message frame flag.
		pub const gRPC_FRAME_FLAG_MESSAGE:u8 = #gRPC_FRAME_FLAG_MESSAGE;

		/// gRPC-Web trailer frame flag.
		pub const gRPC_FRAME_FLAG_TRAILERS:u8 = #gRPC_FRAME_FLAG_TRAILERS;

		/// Connect end-stream frame flag.
		pub const gRPC_FRAME_FLAG_END_STREAM:u8 = #gRPC_FRAME_FLAG_END_STREAM;

		/// Length-prefixed framing header size in bytes.
		pub const LENGTH_PREFIX_HEADER_BYTES:usize = #LENGTH_PREFIX_HEADER_BYTES;

		/// gRPC outbound sink capacity per multiplexer.
		pub const gRPC_SINK_CAPACITY:usize = #gRPC_SINK_CAPACITY;

		/// gRPC concurrent connection ceiling.
		pub const gRPC_MAX_CONNECTIONS:usize = #gRPC_MAX_CONNECTIONS;

		/// gRPC concurrent pending request ceiling.
		pub const gRPC_MAX_PENDING_REQUESTS:usize = #gRPC_MAX_PENDING_REQUESTS;

		/// gRPC concurrent reverse-RPC task ceiling.
		pub const gRPC_MAX_REVERSE_TASKS:usize = #gRPC_MAX_REVERSE_TASKS;

		/// Largest encoded gRPC message in bytes (4 MiB).
		pub const gRPC_MAX_MESSAGE_BYTES:usize = #gRPC_MAX_MESSAGE_BYTES;

		/// Default gRPC request timeout in milliseconds.
		pub const gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS:u64 = #gRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS;

		/// Total gRPC connect budget in milliseconds.
		pub const gRPC_CONNECT_BUDGET_MILLISECONDS:u64 = #gRPC_CONNECT_BUDGET_MILLISECONDS;

		/// gRPC accepted-connection slot wait in milliseconds.
		pub const gRPC_CONNECTION_TIMEOUT_MILLISECONDS:u64 = #gRPC_CONNECTION_TIMEOUT_MILLISECONDS;

		/// How long a gRPC cancellation frame may wait for queue capacity.
		pub const gRPC_CANCEL_BUDGET_MILLISECONDS:u64 = #gRPC_CANCEL_BUDGET_MILLISECONDS;

		/// How long a gRPC notification may wait for queue capacity.
		pub const gRPC_NOTIFY_BUDGET_MILLISECONDS:u64 = #gRPC_NOTIFY_BUDGET_MILLISECONDS;

		/// Bounded gRPC notification coalescer queue capacity.
		pub const gRPC_NOTIFICATION_QUEUE_CAPACITY:usize = #gRPC_NOTIFICATION_QUEUE_CAPACITY;

		/// Tauri IPC outbound queue capacity while the connection is down.
		pub const TAURI_OUTBOUND_QUEUE_CAPACITY:usize = #TAURI_OUTBOUND_QUEUE_CAPACITY;

		/// Tauri renderer coalescer pending envelope capacity.
		pub const TAURI_COALESCE_CAPACITY:usize = #TAURI_COALESCE_CAPACITY;

		/// Tauri renderer coalescer flush window in milliseconds.
		pub const TAURI_COALESCE_WINDOW_MILLISECONDS:u64 = #TAURI_COALESCE_WINDOW_MILLISECONDS;

		/// Tauri renderer coalescer maximum envelopes per flush pass.
		pub const TAURI_COALESCE_MAX_ITEMS:usize = #TAURI_COALESCE_MAX_ITEMS;

		/// Tauri renderer coalescer maximum estimated payload bytes per flush pass.
		pub const TAURI_COALESCE_MAX_BYTES:usize = #TAURI_COALESCE_MAX_BYTES;

		/// Tauri invoke command carrying one request.
		pub const TAURI_REQUEST_COMMAND:&str = #TAURI_REQUEST_COMMAND;

		/// Tauri invoke command carrying one received message or cancel envelope.
		pub const TAURI_RECEIVE_COMMAND:&str = #TAURI_RECEIVE_COMMAND;

		/// Tauri command and event carrying one framed channel message.
		pub const TAURI_CHANNEL_FRAME_COMMAND:&str = #TAURI_CHANNEL_FRAME_COMMAND;

		/// Tombstone registry channel stamped on a Wind cancel envelope.
		pub const TAURI_CANCEL_CHANNEL:&str = #TAURI_CANCEL_CHANNEL;

		/// Cancel envelope kind.
		pub const TAURI_CANCEL_KIND:&str = #TAURI_CANCEL_KIND;

		/// Cancel envelope type.
		pub const TAURI_CANCEL_TYPE:&str = #TAURI_CANCEL_TYPE;

		/// Tauri request correlation field.
		pub const TAURI_CORRELATION_FIELD:&str = #TAURI_CORRELATION_FIELD;

		/// Tauri request method field.
		pub const TAURI_METHOD_FIELD:&str = #TAURI_METHOD_FIELD;

		/// Tauri request parameters field.
		pub const TAURI_PARAMETERS_FIELD:&str = #TAURI_PARAMETERS_FIELD;

		/// Tauri optional origin field.
		pub const TAURI_ORIGIN_FIELD:&str = #TAURI_ORIGIN_FIELD;

		/// Tauri cancel envelope channel field.
		pub const TAURI_CANCEL_CHANNEL_FIELD:&str = #TAURI_CANCEL_CHANNEL_FIELD;

		/// Tauri cancel envelope kind field.
		pub const TAURI_CANCEL_KIND_FIELD:&str = #TAURI_CANCEL_KIND_FIELD;

		/// Tauri cancel envelope type field.
		pub const TAURI_CANCEL_TYPE_FIELD:&str = #TAURI_CANCEL_TYPE_FIELD;

		/// Tauri cancel envelope correlation field.
		pub const TAURI_CANCEL_CORRELATION_FIELD:&str = #TAURI_CANCEL_CORRELATION_FIELD;

		/// Tauri cancel envelope reason field.
		pub const TAURI_CANCEL_REASON_FIELD:&str = #TAURI_CANCEL_REASON_FIELD;

		/// WebSocket request correlation field.
		pub const WEB_SOCKET_ID_FIELD:&str = #WEB_SOCKET_ID_FIELD;

		/// WebSocket request method field.
		pub const WEB_SOCKET_METHOD_FIELD:&str = #WEB_SOCKET_METHOD_FIELD;

		/// WebSocket request parameters field.
		pub const WEB_SOCKET_PARAMETERS_FIELD:&str = #WEB_SOCKET_PARAMETERS_FIELD;

		/// WebSocket response result field.
		pub const WEB_SOCKET_RESULT_FIELD:&str = #WEB_SOCKET_RESULT_FIELD;

		/// WebSocket response error field.
		pub const WEB_SOCKET_ERROR_FIELD:&str = #WEB_SOCKET_ERROR_FIELD;
	};

	let Body = Hosted::Code::Try_Pretty::Fn(Tokens).map_err(|Why| {
		format!(
			"Common::Communication::Transport::Policy::Render::Rust: generated Rust projection does not parse as one Rust file: {Why}"
		)
	})?;

	Ok([Header, Body.as_str()].join("\n"))
}

#[cfg(test)]
mod Test {
	use super::Fn;

	#[test]
	fn Renders_One_Parsable_Rust_File() {
		let Wires = vec![
			String::from("sky://example/alpha"),
			String::from("sky://example/beta"),
		];

		let Rendered =
			Fn(&Wires).expect("the policy table renders one Rust file");

		syn::parse_str::<syn::File>(&Rendered)
			.expect("the rendered projection parses as one Rust file");

		assert!(Rendered.contains("pub const Schema"));
	}
}

use quote::quote;

use super::{
	super::{
		Identity::{Schema, Version},
		Limit,
		Row::{CoalescingPolicy, EnvelopeField, TransportCarrierPolicy},
		Vocabulary::{
			Backpressure, Cancellation, Coalescing, Correlation, EnvelopeKind,
			ErrorShape, FieldRole, Framing, TransportCarrier,
		},
		Wire,
	},
	Writer::{RustColumn, RustEnum, Rust_Literal, SortedWireOrder},
};
