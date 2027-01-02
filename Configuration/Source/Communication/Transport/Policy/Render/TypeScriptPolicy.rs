//! # Transport::Policy::Render::TypeScriptPolicy: render the compact generated TypeScript policy module
//!
//! ## Contract
//!
//! - `Fn() -> String`: renders `TransportPolicy/Policy.ts` with the enums,
//!   carrier rows, envelope fields, coalescing rows and binary-search
//!   resolvers, composed through `Syntactic::TypeScript::Emit::{Module, Section}`
//!   from typed OXC values and printed by OXC; the column mappers are typed
//!   `Section::Const_Expression` OXC expressions and the resolvers are typed
//!   `Section::Arrow` OXC block bodies built through `Syntactic::TypeScript::Emit::Body::Ctx`,
//!   with no `Model::Value::Raw` text.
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

	let Allocator = Allocator::default();

	let Oxc = Body::Ctx::New(&Allocator);

	let Transport_Carrier_Policies = Oxc.Map_Destructured(
		"TransportCarrierPolicyColumns",
		&[
			"TransportCarrierValue",
			"FramingValue",
			"EnvelopeValue",
			"CorrelationValue",
			"CancellationValue",
			"ErrorShapeValue",
			"BackpressureValue",
			"Capacity",
			"CoalescingValue",
		],
		vec![
			("TransportCarrier", Oxc.Identifier("TransportCarrierValue")),
			("Framing", Oxc.Identifier("FramingValue")),
			("Envelope", Oxc.Identifier("EnvelopeValue")),
			("Correlation", Oxc.Identifier("CorrelationValue")),
			("Cancellation", Oxc.Identifier("CancellationValue")),
			("ErrorShape", Oxc.Identifier("ErrorShapeValue")),
			("Backpressure", Oxc.Identifier("BackpressureValue")),
			("Capacity", Oxc.Identifier("Capacity")),
			("Coalescing", Oxc.Identifier("CoalescingValue")),
		],
	);

	let Resolve_Transport_Carrier = Oxc.Block_Arrow(vec![
		Oxc.For_Of(
			"Row",
			Oxc.Identifier("TRANSPORT_CARRIER_POLICIES"),
			Oxc.Block(vec![Oxc.If(
				Oxc.Binary(
					Oxc.Member(Oxc.Identifier("Row"), "TransportCarrier"),
					BinaryOperator::StrictEquality,
					Oxc.Identifier("Value"),
				),
				Oxc.Return(Oxc.Identifier("Row")),
				None,
			)]),
		),
		Oxc.Return(Oxc.Non_Null(Oxc.Computed(
			Oxc.Identifier("TRANSPORT_CARRIER_POLICIES"),
			Oxc.Number(0.0),
		))),
	]);

	let Envelope_Fields = Oxc.Map_Destructured(
		"EnvelopeFieldColumns",
		&[
			"TransportCarrierValue",
			"RoleValue",
			"FieldValue",
			"TypeValue",
			"OptionalValue",
		],
		vec![
			("TransportCarrier", Oxc.Identifier("TransportCarrierValue")),
			("Role", Oxc.Identifier("RoleValue")),
			("Field", Oxc.Identifier("FieldValue")),
			("Type", Oxc.Identifier("TypeValue")),
			(
				"Optional",
				Oxc.Binary(
					Oxc.Identifier("OptionalValue"),
					BinaryOperator::StrictEquality,
					Oxc.Number(1.0),
				),
			),
		],
	);

	let Resolve_Field = Oxc.Block_Arrow(vec![
		Oxc.Declare(VariableDeclarationKind::Let, "Low", Oxc.Number(0.0)),
		Oxc.Declare(
			VariableDeclarationKind::Let,
			"High",
			Oxc.Binary(
				Oxc.Member(Oxc.Identifier("EnvelopeOrder"), "length"),
				BinaryOperator::Subtraction,
				Oxc.Number(1.0),
			),
		),
		Oxc.While(
			Oxc.Binary(
				Oxc.Identifier("Low"),
				BinaryOperator::LessEqualThan,
				Oxc.Identifier("High"),
			),
			Oxc.Block(vec![
				Oxc.Declare(
					VariableDeclarationKind::Const,
					"Middle",
					Oxc.Binary(
						Oxc.Binary(
							Oxc.Identifier("Low"),
							BinaryOperator::Addition,
							Oxc.Identifier("High"),
						),
						BinaryOperator::ShiftRightZeroFill,
						Oxc.Number(1.0),
					),
				),
				Oxc.Declare(
					VariableDeclarationKind::Const,
					"Row",
					Oxc.Non_Null(Oxc.Computed(
						Oxc.Identifier("ENVELOPE_FIELDS"),
						Oxc.Non_Null(Oxc.Computed(
							Oxc.Identifier("EnvelopeOrder"),
							Oxc.Identifier("Middle"),
						)),
					)),
				),
				Oxc.If(
					Oxc.Logical(
						Oxc.Binary(
							Oxc.Member(Oxc.Identifier("Row"), "TransportCarrier"),
							BinaryOperator::StrictEquality,
							Oxc.Identifier("TransportCarrierValue"),
						),
						LogicalOperator::And,
						Oxc.Binary(
							Oxc.Member(Oxc.Identifier("Row"), "Role"),
							BinaryOperator::StrictEquality,
							Oxc.Identifier("RoleValue"),
						),
					),
					Oxc.Return(Oxc.Identifier("Row")),
					None,
				),
				Oxc.If(
					Oxc.Logical(
						Oxc.Binary(
							Oxc.Member(Oxc.Identifier("Row"), "TransportCarrier"),
							BinaryOperator::LessThan,
							Oxc.Identifier("TransportCarrierValue"),
						),
						LogicalOperator::Or,
						Oxc.Logical(
							Oxc.Binary(
								Oxc.Member(Oxc.Identifier("Row"), "TransportCarrier"),
								BinaryOperator::StrictEquality,
								Oxc.Identifier("TransportCarrierValue"),
							),
							LogicalOperator::And,
							Oxc.Binary(
								Oxc.Member(Oxc.Identifier("Row"), "Role"),
								BinaryOperator::LessThan,
								Oxc.Identifier("RoleValue"),
							),
						),
					),
					Oxc.Assign(
						"Low",
						Oxc.Binary(
							Oxc.Identifier("Middle"),
							BinaryOperator::Addition,
							Oxc.Number(1.0),
						),
					),
					Some(Oxc.Assign(
						"High",
						Oxc.Binary(
							Oxc.Identifier("Middle"),
							BinaryOperator::Subtraction,
							Oxc.Number(1.0),
						),
					)),
				),
			]),
		),
		Oxc.Return(Oxc.Identifier("undefined")),
	]);

	let Coalescing_Policies = Oxc.Map_Destructured(
		"CoalescingPolicyColumns",
		&[
			"Channel",
			"ModeValue",
			"Capacity",
			"WindowMilliseconds",
			"MaxItems",
			"MaxBytes",
		],
		vec![
			("Channel", Oxc.Identifier("Channel")),
			("Mode", Oxc.Identifier("ModeValue")),
			("Capacity", Oxc.Identifier("Capacity")),
			("WindowMilliseconds", Oxc.Identifier("WindowMilliseconds")),
			("MaxItems", Oxc.Identifier("MaxItems")),
			("MaxBytes", Oxc.Identifier("MaxBytes")),
		],
	);

	let Resolve_Coalescing = Oxc.Block_Arrow(vec![
		Oxc.Declare(VariableDeclarationKind::Let, "Low", Oxc.Number(0.0)),
		Oxc.Declare(
			VariableDeclarationKind::Let,
			"High",
			Oxc.Binary(
				Oxc.Member(Oxc.Identifier("CoalescingOrder"), "length"),
				BinaryOperator::Subtraction,
				Oxc.Number(1.0),
			),
		),
		Oxc.While(
			Oxc.Binary(
				Oxc.Identifier("Low"),
				BinaryOperator::LessEqualThan,
				Oxc.Identifier("High"),
			),
			Oxc.Block(vec![
				Oxc.Declare(
					VariableDeclarationKind::Const,
					"Middle",
					Oxc.Binary(
						Oxc.Binary(
							Oxc.Identifier("Low"),
							BinaryOperator::Addition,
							Oxc.Identifier("High"),
						),
						BinaryOperator::ShiftRightZeroFill,
						Oxc.Number(1.0),
					),
				),
				Oxc.Declare(
					VariableDeclarationKind::Const,
					"Row",
					Oxc.Non_Null(Oxc.Computed(
						Oxc.Identifier("COALESCING_POLICIES"),
						Oxc.Non_Null(Oxc.Computed(
							Oxc.Identifier("CoalescingOrder"),
							Oxc.Identifier("Middle"),
						)),
					)),
				),
				Oxc.If(
					Oxc.Binary(
						Oxc.Member(Oxc.Identifier("Row"), "Channel"),
						BinaryOperator::StrictEquality,
						Oxc.Identifier("Channel"),
					),
					Oxc.Return(Oxc.Identifier("Row")),
					None,
				),
				Oxc.If(
					Oxc.Binary(
						Oxc.Member(Oxc.Identifier("Row"), "Channel"),
						BinaryOperator::LessThan,
						Oxc.Identifier("Channel"),
					),
					Oxc.Assign(
						"Low",
						Oxc.Binary(
							Oxc.Identifier("Middle"),
							BinaryOperator::Addition,
							Oxc.Number(1.0),
						),
					),
					Some(Oxc.Assign(
						"High",
						Oxc.Binary(
							Oxc.Identifier("Middle"),
							BinaryOperator::Subtraction,
							Oxc.Number(1.0),
						),
					)),
				),
			]),
		),
		Oxc.Return(Oxc.Identifier("undefined")),
	]);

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
		Section::Const_Expression(
			"TRANSPORT_CARRIER_POLICIES",
			true,
			None,
			Some("readonly TransportCarrierPolicy[]"),
			Transport_Carrier_Policies,
			&Allocator,
		),
		Section::Arrow(
			"ResolveTransportCarrier",
			true,
			None,
			&[Function_Param::New("Value", "TransportCarrier")],
			Some("TransportCarrierPolicy"),
			Resolve_Transport_Carrier,
			&Allocator,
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
		Section::Const_Expression(
			"ENVELOPE_FIELDS",
			true,
			None,
			Some("readonly EnvelopeField[]"),
			Envelope_Fields,
			&Allocator,
		),
		Section::Const(
			"EnvelopeOrder",
			false,
			None,
			Some("readonly number[]"),
			Value::Array(Envelope_Order_Values),
		),
		Section::Arrow(
			"ResolveField",
			true,
			None,
			&[
				Function_Param::New("TransportCarrierValue", "TransportCarrier"),
				Function_Param::New("RoleValue", "FieldRole"),
			],
			Some("EnvelopeField | undefined"),
			Resolve_Field,
			&Allocator,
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
		Section::Const_Expression(
			"COALESCING_POLICIES",
			true,
			None,
			Some("readonly CoalescingPolicy[]"),
			Coalescing_Policies,
			&Allocator,
		),
		Section::Const(
			"CoalescingOrder",
			false,
			None,
			Some("readonly number[]"),
			Value::Array(Coalescing_Order_Values),
		),
		Section::Arrow(
			"ResolveCoalescing",
			true,
			None,
			&[Function_Param::New("Channel", "string")],
			Some("CoalescingPolicy | undefined"),
			Resolve_Coalescing,
			&Allocator,
		),
	];

	Parts.extend([
		Module::Fn(Sections).expect("Transport::Policy TypeScript policy sections render"),
	]);

	Parts.join("")
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn Renders_Typed_Carrier_Envelope_And_Coalescing_Policy_That_Parses() {
		let Text = Fn();

		assert!(
			Text.contains("export const TRANSPORT_CARRIER_POLICIES: readonly TransportCarrierPolicy[] = TransportCarrierPolicyColumns.map(([TransportCarrierValue, FramingValue, EnvelopeValue, CorrelationValue, CancellationValue, ErrorShapeValue, BackpressureValue, Capacity, CoalescingValue]) => ({"),
			"{Text}"
		);

		assert!(Text.contains("\tCapacity,\n"), "{Text}");

		assert!(
			Text.contains("export const ResolveTransportCarrier = (Value: TransportCarrier): TransportCarrierPolicy => {"),
			"{Text}"
		);

		assert!(Text.contains("for (const Row of TRANSPORT_CARRIER_POLICIES) {"), "{Text}");

		assert!(
			Text.contains("if (Row.TransportCarrier === Value) return Row;"),
			"{Text}"
		);

		assert!(Text.contains("return TRANSPORT_CARRIER_POLICIES[0]!;"), "{Text}");

		assert!(Text.contains("EnvelopeFieldColumns.map(([TransportCarrierValue, RoleValue, FieldValue, TypeValue, OptionalValue]) => ({"), "{Text}");

		assert!(Text.contains("Optional: OptionalValue === 1"), "{Text}");

		assert!(
			Text.contains("export const ResolveField = (TransportCarrierValue: TransportCarrier, RoleValue: FieldRole): EnvelopeField | undefined => {"),
			"{Text}"
		);

		assert!(
			Text.contains("const Row = ENVELOPE_FIELDS[EnvelopeOrder[Middle]!]!;"),
			"{Text}"
		);

		assert!(
			Text.contains("if (Row.TransportCarrier === TransportCarrierValue && Row.Role === RoleValue) return Row;"),
			"{Text}"
		);

		assert!(
			Text.contains("if (Row.TransportCarrier < TransportCarrierValue || Row.TransportCarrier === TransportCarrierValue && Row.Role < RoleValue) Low = Middle + 1;"),
			"{Text}"
		);

		assert!(Text.contains("CoalescingPolicyColumns.map(([Channel, ModeValue, Capacity, WindowMilliseconds, MaxItems, MaxBytes]) => ({"), "{Text}");

		assert!(Text.contains("\tChannel,\n"), "{Text}");

		assert!(
			Text.contains("export const ResolveCoalescing = (Channel: string): CoalescingPolicy | undefined => {"),
			"{Text}"
		);

		assert!(
			Text.contains("const Row = COALESCING_POLICIES[CoalescingOrder[Middle]!]!;"),
			"{Text}"
		);

		assert!(Text.contains("if (Row.Channel === Channel) return Row;"), "{Text}");

		let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,
			&Text,
			Syntactic::TypeScript::Oxc::SourceType::ts(),
		);

		assert!(
			Parsed.diagnostics.is_empty(),
			"rendered TransportPolicy/Policy.ts parses"
		);
	}
}

use Syntactic::TypeScript::{
	Emit::{Body, Declaration::Param::Function_Param, Module, Section},
	Model::Value::ModelValueEnum as Value,
	Oxc::{
		Allocator, Ast::ast::VariableDeclarationKind,
		Syntax::operator::{BinaryOperator, LogicalOperator},
	},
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
