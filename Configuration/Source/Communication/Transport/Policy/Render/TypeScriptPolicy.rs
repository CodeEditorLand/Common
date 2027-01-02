//! # Transport::Policy::Render::TypeScriptPolicy: render the compact generated TypeScript policy module
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders `TransportPolicy/Policy.ts` with the enums,
//!   carrier rows, envelope fields, coalescing rows and binary-search
//!   resolvers, composed through `Syntactic::TypeScript::Emit::{Module, Section}`
//!   from typed OXC values and printed by OXC.
//! - Each enum value section and its paired `(typeof X)[keyof typeof X]`
//!   type-alias section render in their own module pass because the model
//!   refuses duplicate declaration names while TypeScript declares one value
//!   and one type under the same name.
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
	const Header: &str = r#"/**
 * # TransportPolicy/Policy: generated carrier, envelope-field and coalescing policy.
 *
 * Projected from `Common::Transport::Policy` by Common's build script; consume
 * through `@codeeditorland/common/Generated/TransportPolicy/Policy.js`.
 * Do not edit by hand. The main `TransportPolicy.ts` projection re-exports this
 * module so existing consumers keep one import path; `CHANNEL_POLICIES` and
 * `ResolveChannel` stay in the main projection because they are projected from
 * the Common IPC channel registry.
 *
 * ## Contract
 *
 * - `TRANSPORT_CARRIER_POLICIES` holds one row per carrier; `ResolveTransportCarrier` returns its row.
 * - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.
 * - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.
 *
 * ## Limits
 *
 * - Declares policy only; carrier adapters own their I/O loops.
 */

"#;

	let mut Parts: Vec<String> = vec![
		Module::Fn(vec![
			Section::Text(Header),
			Section::Const(
				"Schema",
				true,
				None,
				None,
				Value::String(Schema::Const.to_string()),
			),
			Section::Const(
				"Version",
				true,
				None,
				None,
				Value::String(Version::Const.to_string()),
			),
		])
		.expect("Transport::Policy TypeScript schema sections render"),
	];

	let Enums: Vec<(&str, Vec<(&str, &str)>)> = vec![
		(
			"TransportCarrier",
			vec![
				("gRPC", TransportCarrier::Enum::gRPC.As_Str()),
				("WebSocket", TransportCarrier::Enum::WebSocket.As_Str()),
				("MessagePort", TransportCarrier::Enum::MessagePort.As_Str()),
				("TauriIPC", TransportCarrier::Enum::TauriIPC.As_Str()),
				("Stdio", TransportCarrier::Enum::Stdio.As_Str()),
				("IPC", TransportCarrier::Enum::IPC.As_Str()),
			],
		),
		(
			"Framing",
			vec![
				("gRPCLengthPrefixed", Framing::Enum::gRPCLengthPrefixed.As_Str()),
				("LengthPrefixed", Framing::Enum::LengthPrefixed.As_Str()),
				("StructuredMessage", Framing::Enum::StructuredMessage.As_Str()),
			],
		),
		(
			"EnvelopeKind",
			vec![
				("Vine", EnvelopeKind::Enum::Vine.As_Str()),
				("JSONRPC", EnvelopeKind::Enum::JSONRPC.As_Str()),
				("Tauri", EnvelopeKind::Enum::Tauri.As_Str()),
				("JSONMessage", EnvelopeKind::Enum::JSONMessage.As_Str()),
				("OpaqueBytes", EnvelopeKind::Enum::OpaqueBytes.As_Str()),
			],
		),
		(
			"Correlation",
			vec![
				("RequestIdentifier", Correlation::Enum::RequestIdentifier.As_Str()),
				("CorrelationID", Correlation::Enum::CorrelationID.As_Str()),
				("NumericID", Correlation::Enum::NumericID.As_Str()),
				("MessageID", Correlation::Enum::MessageID.As_Str()),
				("None", Correlation::Enum::None.As_Str()),
			],
		),
		(
			"Cancellation",
			vec![
				("gRPCCancel", Cancellation::Enum::gRPCCancel.As_Str()),
				("TauriCancelEnvelope", Cancellation::Enum::TauriCancelEnvelope.As_Str()),
				("None", Cancellation::Enum::None.As_Str()),
			],
		),
		(
			"ErrorShape",
			vec![
				("RPCError", ErrorShape::Enum::RPCError.As_Str()),
				("JSONError", ErrorShape::Enum::JSONError.As_Str()),
				("StructuredError", ErrorShape::Enum::StructuredError.As_Str()),
				("OpaqueBytes", ErrorShape::Enum::OpaqueBytes.As_Str()),
			],
		),
		(
			"Backpressure",
			vec![
				("Bounded", Backpressure::Enum::Bounded.As_Str()),
				("DropOldest", Backpressure::Enum::DropOldest.As_Str()),
				("None", Backpressure::Enum::None.As_Str()),
			],
		),
		(
			"Coalescing",
			vec![
				("MergeByKey", Coalescing::Enum::MergeByKey.As_Str()),
				("Bounded", Coalescing::Enum::Bounded.As_Str()),
				("None", Coalescing::Enum::None.As_Str()),
			],
		),
		(
			"FieldRole",
			vec![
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

	for (Name, Variants) in Enums {
		Parts.extend(TypeScriptEnum::Fn(Name, &Variants).into_iter().map(|Each| {
			Module::Fn(vec![Each])
				.expect("Transport::Policy TypeScript enum section renders")
		}));
	}

	let Carrier_Row_Values: Vec<Value> = TransportCarrierPolicy::Table::Const
		.iter()
		.map(|Row| {
			Value::InlineArray(vec![
				Value::String(Row.TransportCarrier.As_Str().to_string()),
				Value::String(Row.Framing.As_Str().to_string()),
				Value::String(Row.Envelope.As_Str().to_string()),
				Value::String(Row.Correlation.As_Str().to_string()),
				Value::String(Row.Cancellation.As_Str().to_string()),
				Value::String(Row.ErrorShape.As_Str().to_string()),
				Value::String(Row.Backpressure.As_Str().to_string()),
				Value::Number(Row.Capacity as f64),
				Value::String(Row.Coalescing.As_Str().to_string()),
			])
		})
		.collect();

	let Envelope_Row_Values: Vec<Value> = EnvelopeField::Table::Const
		.iter()
		.map(|Row| {
			Value::InlineArray(vec![
				Value::String(Row.TransportCarrier.As_Str().to_string()),
				Value::String(Row.Role.As_Str().to_string()),
				Value::String(Row.Field.to_string()),
				Value::String(Row.Type.to_string()),
				Value::Number(if Row.Optional { 1.0 } else { 0.0 }),
			])
		})
		.collect();

	let Coalescing_Row_Values: Vec<Value> = CoalescingPolicy::Table::Const
		.iter()
		.map(|Row| {
			Value::InlineArray(vec![
				Value::String(Row.Channel.to_string()),
				Value::String(Row.Mode.As_Str().to_string()),
				Value::Number(Row.Capacity as f64),
				Value::Number(Row.WindowMilliseconds as f64),
				Value::Number(Row.MaxItems as f64),
				Value::Number(Row.MaxBytes as f64),
			])
		})
		.collect();

	let Envelope_Order_Values: Vec<Value> = {
		let mut Order: Vec<usize> = (0..EnvelopeField::Table::Const.len()).collect();

		Order.sort_by(|Left, Right| {
			(
				EnvelopeField::Table::Const[*Left].TransportCarrier.As_Str(),
				EnvelopeField::Table::Const[*Left].Role.As_Str(),
			)
				.cmp(&(
					EnvelopeField::Table::Const[*Right].TransportCarrier.As_Str(),
					EnvelopeField::Table::Const[*Right].Role.As_Str(),
				))
		});

		Order.iter().map(|Index| Value::Number(*Index as f64)).collect()
	};

	let Coalescing_Order_Values: Vec<Value> = {
		let mut Order: Vec<usize> = (0..CoalescingPolicy::Table::Const.len()).collect();

		Order.sort_by(|Left, Right| {
			CoalescingPolicy::Table::Const[*Left]
				.Channel
				.cmp(CoalescingPolicy::Table::Const[*Right].Channel)
		});

		Order.iter().map(|Index| Value::Number(*Index as f64)).collect()
	};

	let Sections = vec![
		TypeScript_Interface::Fn(
			"TransportCarrierPolicy",
			&[
				("TransportCarrier", "TransportCarrier"),
				("Framing", "Framing"),
				("Envelope", "EnvelopeKind"),
				("Correlation", "Correlation"),
				("Cancellation", "Cancellation"),
				("ErrorShape", "ErrorShape"),
				("Backpressure", "Backpressure"),
				("Capacity", "number"),
				("Coalescing", "Coalescing"),
			],
		),
		Section::Const(
			"TransportCarrierPolicyColumns",
			false,
			None,
			Some("readonly (readonly [TransportCarrier, Framing, EnvelopeKind, Correlation, Cancellation, ErrorShape, Backpressure, number, Coalescing])[]"),
			Value::Array(Carrier_Row_Values),
		),
		Section::Const(
			"TRANSPORT_CARRIER_POLICIES",
			true,
			None,
			Some("readonly TransportCarrierPolicy[]"),
			Value::Raw(
				"TransportCarrierPolicyColumns.map(([TransportCarrierValue, FramingValue, EnvelopeValue, CorrelationValue, CancellationValue, ErrorShapeValue, BackpressureValue, Capacity, CoalescingValue]) => ({ TransportCarrier: TransportCarrierValue, Framing: FramingValue, Envelope: EnvelopeValue, Correlation: CorrelationValue, Cancellation: CancellationValue, ErrorShape: ErrorShapeValue, Backpressure: BackpressureValue, Capacity, Coalescing: CoalescingValue }))".to_string(),
			),
		),
		Section::Const(
			"ResolveTransportCarrier",
			true,
			None,
			None,
			Value::Raw(
				r#"(Value: TransportCarrier): TransportCarrierPolicy => {
	for (const Row of TRANSPORT_CARRIER_POLICIES) {
		if (Row.TransportCarrier === Value) return Row;
	}
	return TRANSPORT_CARRIER_POLICIES[0]!;
}"#.to_string(),
			),
		),
		TypeScript_Interface::Fn(
			"EnvelopeField",
			&[
				("TransportCarrier", "TransportCarrier"),
				("Role", "FieldRole"),
				("Field", "string"),
				("Type", "string"),
				("Optional", "boolean"),
			],
		),
		Section::Const(
			"EnvelopeFieldColumns",
			false,
			None,
			Some("readonly (readonly [TransportCarrier, FieldRole, string, string, number])[]"),
			Value::Array(Envelope_Row_Values),
		),
		Section::Const(
			"ENVELOPE_FIELDS",
			true,
			None,
			Some("readonly EnvelopeField[]"),
			Value::Raw(
				"EnvelopeFieldColumns.map(([TransportCarrierValue, RoleValue, FieldValue, TypeValue, OptionalValue]) => ({ TransportCarrier: TransportCarrierValue, Role: RoleValue, Field: FieldValue, Type: TypeValue, Optional: OptionalValue === 1 }))".to_string(),
			),
		),
		Section::Const(
			"EnvelopeOrder",
			false,
			None,
			Some("readonly number[]"),
			Value::Array(Envelope_Order_Values),
		),
		Section::Const(
			"ResolveField",
			true,
			None,
			None,
			Value::Raw(
				r#"(TransportCarrierValue: TransportCarrier, RoleValue: FieldRole): EnvelopeField | undefined => {
	let Low = 0;
	let High = EnvelopeOrder.length - 1;
	while (Low <= High) {
		const Middle = (Low + High) >>> 1;
		const Row = ENVELOPE_FIELDS[EnvelopeOrder[Middle]!]!;
		if (Row.TransportCarrier === TransportCarrierValue && Row.Role === RoleValue) return Row;
		if (Row.TransportCarrier < TransportCarrierValue || (Row.TransportCarrier === TransportCarrierValue && Row.Role < RoleValue)) Low = Middle + 1;
		else High = Middle - 1;
	}
	return undefined;
}"#.to_string(),
			),
		),
		TypeScript_Interface::Fn(
			"CoalescingPolicy",
			&[
				("Channel", "string"),
				("Mode", "Coalescing"),
				("Capacity", "number"),
				("WindowMilliseconds", "number"),
				("MaxItems", "number"),
				("MaxBytes", "number"),
			],
		),
		Section::Const(
			"CoalescingPolicyColumns",
			false,
			None,
			Some("readonly (readonly [string, Coalescing, number, number, number, number])[]"),
			Value::Array(Coalescing_Row_Values),
		),
		Section::Const(
			"COALESCING_POLICIES",
			true,
			None,
			Some("readonly CoalescingPolicy[]"),
			Value::Raw(
				"CoalescingPolicyColumns.map(([Channel, ModeValue, Capacity, WindowMilliseconds, MaxItems, MaxBytes]) => ({ Channel, Mode: ModeValue, Capacity, WindowMilliseconds, MaxItems, MaxBytes }))".to_string(),
			),
		),
		Section::Const(
			"CoalescingOrder",
			false,
			None,
			Some("readonly number[]"),
			Value::Array(Coalescing_Order_Values),
		),
		Section::Const(
			"ResolveCoalescing",
			true,
			None,
			None,
			Value::Raw(
				r#"(Channel: string): CoalescingPolicy | undefined => {
	let Low = 0;
	let High = CoalescingOrder.length - 1;
	while (Low <= High) {
		const Middle = (Low + High) >>> 1;
		const Row = COALESCING_POLICIES[CoalescingOrder[Middle]!]!;
		if (Row.Channel === Channel) return Row;
		if (Row.Channel < Channel) Low = Middle + 1;
		else High = Middle - 1;
	}
	return undefined;
}"#.to_string(),
			),
		),
	];

	Parts.extend([
		Module::Fn(Sections).expect("Transport::Policy TypeScript policy sections render"),
	]);

	Parts.join("")
}

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::Value::ModelValueEnum as Value,
};

use super::{
	super::{
		Identity::{Schema, Version},
		Row::{CoalescingPolicy, EnvelopeField, TransportCarrierPolicy},
		Vocabulary::{
			Backpressure, Cancellation, Coalescing, Correlation, EnvelopeKind,
			ErrorShape, FieldRole, Framing, TransportCarrier,
		},
	},
	Writer::{TypeScriptEnum, TypeScript_Interface},
};
