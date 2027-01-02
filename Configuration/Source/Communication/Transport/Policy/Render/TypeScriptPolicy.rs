//! # Transport::Policy::Render::TypeScriptPolicy: render the compact generated TypeScript policy module
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders `TransportPolicy/Policy.ts` with the enums,
//!   carrier rows, envelope fields, coalescing rows and binary-search
//!   resolvers.
//!
//! ## Limits
//!
//! - Emits TypeScript source only; does not read or write files.

/// Render the generated TypeScript carrier, envelope-field and coalescing
/// policy module.
///
/// This compact module carries the enums, the `TRANSPORT_CARRIER_POLICIES`,
/// `ENVELOPE_FIELDS` and `COALESCING_POLICIES` rows as positional column
/// tuples decoded into the exported row arrays, and their resolvers; the
/// main `TransportPolicy.ts` projection re-exports it, while
/// `CHANNEL_POLICIES` stays in the main projection because it is projected
/// from the Common IPC channel registry.
pub fn Fn() -> String {
	let mut Out = String::new();

	Out.push_str("/**\n * # TransportPolicy/Policy: generated carrier, envelope-field and coalescing policy.\n *\n * Projected from `Common::Transport::Policy` by Common's build script; consume\n * through `@codeeditorland/common/Generated/TransportPolicy/Policy.js`.\n * Do not edit by hand. The main `TransportPolicy.ts` projection re-exports this\n * module so existing consumers keep one import path; `CHANNEL_POLICIES` and\n * `ResolveChannel` stay in the main projection because they are projected from\n * the Common IPC channel registry.\n *\n * ## Contract\n *\n * - `TRANSPORT_CARRIER_POLICIES` holds one row per carrier; `ResolveTransportCarrier` returns its row.\n * - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.\n * - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.\n *\n * ## Limits\n *\n * - Declares policy only; carrier adapters own their I/O loops.\n */\n\n");

	Out.push_str("export const Schema = \"");

	Out.push_str(Schema::Const);

	Out.push_str("\";\n\nexport const Version = \"");

	Out.push_str(Version::Const);

	Out.push_str("\";\n\n");

	TypeScriptEnum::Fn(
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

	TypeScriptEnum::Fn(
		&mut Out,
		"Framing",
		&[
			("gRPCLengthPrefixed", Framing::Enum::gRPCLengthPrefixed.As_Str()),
			("LengthPrefixed", Framing::Enum::LengthPrefixed.As_Str()),
			("StructuredMessage", Framing::Enum::StructuredMessage.As_Str()),
		],
	);

	TypeScriptEnum::Fn(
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

	TypeScriptEnum::Fn(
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

	TypeScriptEnum::Fn(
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

	TypeScriptEnum::Fn(
		&mut Out,
		"ErrorShape",
		&[
			("RPCError", ErrorShape::Enum::RPCError.As_Str()),
			("JSONError", ErrorShape::Enum::JSONError.As_Str()),
			("StructuredError", ErrorShape::Enum::StructuredError.As_Str()),
			("OpaqueBytes", ErrorShape::Enum::OpaqueBytes.As_Str()),
		],
	);

	TypeScriptEnum::Fn(
		&mut Out,
		"Backpressure",
		&[
			("Bounded", Backpressure::Enum::Bounded.As_Str()),
			("DropOldest", Backpressure::Enum::DropOldest.As_Str()),
			("None", Backpressure::Enum::None.As_Str()),
		],
	);

	TypeScriptEnum::Fn(
		&mut Out,
		"Coalescing",
		&[
			("MergeByKey", Coalescing::Enum::MergeByKey.As_Str()),
			("Bounded", Coalescing::Enum::Bounded.As_Str()),
			("None", Coalescing::Enum::None.As_Str()),
		],
	);

	TypeScriptEnum::Fn(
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

	Out.push_str("export interface TransportCarrierPolicy {\n\treadonly TransportCarrier: TransportCarrier;\n\n\treadonly Framing: Framing;\n\n\treadonly Envelope: EnvelopeKind;\n\n\treadonly Correlation: Correlation;\n\n\treadonly Cancellation: Cancellation;\n\n\treadonly ErrorShape: ErrorShape;\n\n\treadonly Backpressure: Backpressure;\n\n\treadonly Capacity: number;\n\n\treadonly Coalescing: Coalescing;\n}\n\n");

	Out.push_str("const TransportCarrierPolicyColumns: readonly (readonly [TransportCarrier, Framing, EnvelopeKind, Correlation, Cancellation, ErrorShape, Backpressure, number, Coalescing])[] = [\n");

	for Row in TransportCarrierPolicy::Table::Const {
		let _ = write!(
			Out,
			"\t[\"{}\", \"{}\", \"{}\", \"{}\", \"{}\", \"{}\", \"{}\", {}, \"{}\"],\n",
			Hosted::Escape::Rust::Fn(Row.TransportCarrier.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Framing.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Envelope.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Correlation.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Cancellation.As_Str()),
			Hosted::Escape::Rust::Fn(Row.ErrorShape.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Backpressure.As_Str()),
			Row.Capacity,
			Hosted::Escape::Rust::Fn(Row.Coalescing.As_Str()),
		);
	}

	Out.push_str("];\n\nexport const TRANSPORT_CARRIER_POLICIES: readonly TransportCarrierPolicy[] = TransportCarrierPolicyColumns.map(([TransportCarrierValue, FramingValue, EnvelopeValue, CorrelationValue, CancellationValue, ErrorShapeValue, BackpressureValue, Capacity, CoalescingValue]) => ({ TransportCarrier: TransportCarrierValue, Framing: FramingValue, Envelope: EnvelopeValue, Correlation: CorrelationValue, Cancellation: CancellationValue, ErrorShape: ErrorShapeValue, Backpressure: BackpressureValue, Capacity, Coalescing: CoalescingValue }));\n\n");

	Out.push_str("export const ResolveTransportCarrier = (Value: TransportCarrier): TransportCarrierPolicy => TRANSPORT_CARRIER_POLICIES.find((Row) => Row.TransportCarrier === Value) ?? TRANSPORT_CARRIER_POLICIES[0]!;\n\n");

	Out.push_str("export interface EnvelopeField {\n\treadonly TransportCarrier: TransportCarrier;\n\n\treadonly Role: FieldRole;\n\n\treadonly Field: string;\n\n\treadonly Type: string;\n\n\treadonly Optional: boolean;\n}\n\n");

	Out.push_str("const EnvelopeFieldColumns: readonly (readonly [TransportCarrier, FieldRole, string, string, number])[] = [\n");

	for Row in EnvelopeField::Table::Const {
		let _ = write!(
			Out,
			"\t[\"{}\", \"{}\", \"{}\", \"{}\", {}],\n",
			Hosted::Escape::Rust::Fn(Row.TransportCarrier.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Role.As_Str()),
			Hosted::Escape::Rust::Fn(Row.Field),
			Hosted::Escape::Rust::Fn(Row.Type),
			if Row.Optional { 1 } else { 0 },
		);
	}

	Out.push_str("];\n\nexport const ENVELOPE_FIELDS: readonly EnvelopeField[] = EnvelopeFieldColumns.map(([TransportCarrierValue, RoleValue, FieldValue, TypeValue, OptionalValue]) => ({ TransportCarrier: TransportCarrierValue, Role: RoleValue, Field: FieldValue, Type: TypeValue, Optional: OptionalValue === 1 }));\n\n");

	let mut Envelope_Order: Vec<usize> =
		(0..EnvelopeField::Table::Const.len()).collect();

	Envelope_Order.sort_by(|Left, Right| {
		(
			EnvelopeField::Table::Const[*Left].TransportCarrier.As_Str(),
			EnvelopeField::Table::Const[*Left].Role.As_Str(),
		)
			.cmp(&(
				EnvelopeField::Table::Const[*Right].TransportCarrier.As_Str(),
				EnvelopeField::Table::Const[*Right].Role.As_Str(),
			))
	});

	Out.push_str("const EnvelopeOrder: readonly number[] = [");

	for (Position, Index) in Envelope_Order.iter().enumerate() {
		if Position > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{Index}");
	}

	Out.push_str("];\n\nexport const ResolveField = (TransportCarrierValue: TransportCarrier, RoleValue: FieldRole): EnvelopeField | undefined => {\n\tlet Low = 0;\n\tlet High = EnvelopeOrder.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Row = ENVELOPE_FIELDS[EnvelopeOrder[Middle]!]!;\n\t\tif (Row.TransportCarrier === TransportCarrierValue && Row.Role === RoleValue) return Row;\n\t\tif (Row.TransportCarrier < TransportCarrierValue || (Row.TransportCarrier === TransportCarrierValue && Row.Role < RoleValue)) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n};\n\n");

	Out.push_str("export interface CoalescingPolicy {\n\treadonly Channel: string;\n\n\treadonly Mode: Coalescing;\n\n\treadonly Capacity: number;\n\n\treadonly WindowMilliseconds: number;\n\n\treadonly MaxItems: number;\n\n\treadonly MaxBytes: number;\n}\n\n");

	Out.push_str("const CoalescingPolicyColumns: readonly (readonly [string, Coalescing, number, number, number, number])[] = [\n");

	for Row in CoalescingPolicy::Table::Const {
		let _ = write!(
			Out,
			"\t[\"{}\", \"{}\", {}, {}, {}, {}],\n",
			Hosted::Escape::Rust::Fn(Row.Channel),
			Hosted::Escape::Rust::Fn(Row.Mode.As_Str()),
			Row.Capacity,
			Row.WindowMilliseconds,
			Row.MaxItems,
			Row.MaxBytes,
		);
	}

	Out.push_str("];\n\nexport const COALESCING_POLICIES: readonly CoalescingPolicy[] = CoalescingPolicyColumns.map(([Channel, ModeValue, Capacity, WindowMilliseconds, MaxItems, MaxBytes]) => ({ Channel, Mode: ModeValue, Capacity, WindowMilliseconds, MaxItems, MaxBytes }));\n\n");

	let mut Coalescing_Order: Vec<usize> =
		(0..CoalescingPolicy::Table::Const.len()).collect();

	Coalescing_Order.sort_by(|Left, Right| {
		CoalescingPolicy::Table::Const[*Left]
			.Channel
			.cmp(CoalescingPolicy::Table::Const[*Right].Channel)
	});

	Out.push_str("const CoalescingOrder: readonly number[] = [");

	for (Position, Index) in Coalescing_Order.iter().enumerate() {
		if Position > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{Index}");
	}

	Out.push_str("];\n\nexport const ResolveCoalescing = (Channel: string): CoalescingPolicy | undefined => {\n\tlet Low = 0;\n\tlet High = CoalescingOrder.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Row = COALESCING_POLICIES[CoalescingOrder[Middle]!]!;\n\t\tif (Row.Channel === Channel) return Row;\n\t\tif (Row.Channel < Channel) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n};\n\n");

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
	Writer::TypeScriptEnum,
};
