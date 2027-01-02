//! # Transport::Policy::Render::TypeScript: render the generated TypeScript channel projection
//!
//! ## Contract
//!
//! - `Fn(&[String]) -> String`: renders the main `TransportPolicy.ts` channel
//!   projection from `Wires`, re-exporting the compact policy and constants
//!   modules through typed `Section::Export_All` rows, composed through
//!   `Syntactic::TypeScript::Emit::Module` from typed `Section` rows and printed
//!   by OXC; only the authored header stays `Section::Text`.
//! - `CHANNEL_POLICIES` is a typed `Section::Const_Expression` OXC expression
//!   (`CHANNEL_WIRES.map((Wire) => ({ ... }))` built through
//!   `Syntactic::TypeScript::Emit::Body::Ctx`) and `ResolveChannel` is a typed `Section::Arrow`
//!   whose block body is built as OXC statements; no `Model::Value::Raw` text
//!   remains.
//!
//! ## Limits
//!
//! - Emits TypeScript source only; does not read or write files.

/// Render the generated TypeScript transport-policy projection.
///
/// The carrier, envelope-field and coalescing policy rows live in the compact
/// `TransportPolicy/Policy.ts` module re-exported here; this projection owns
/// the channel policy rows projected from the Common IPC channel registry and
/// re-exports the scalar constants module for existing consumers.
pub fn Fn(Wires: &[String]) -> String {
	const Header: &str = r#"/**
 * # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy
 *
 * Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script.
 * Consume through `@codeeditorland/common/Generated/TransportPolicy.js`. Do not edit by hand.
 *
 * ## Contract
 *
 * - The carrier, envelope-field and coalescing policy rows and resolvers live in `TransportPolicy/Policy.ts` and are re-exported here for existing consumers.
 * - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.
 * - The limit constants are the single authored frame, queue, budget and timeout numbers; they live in `TransportPolicy/Constants.ts` and are re-exported here for constant-only consumers.
 *
 * ## Limits
 *
 * - Declares policy only; carrier adapters own their I/O loops.
 */

"#;

	let Order = SortedWireOrder::Fn(Wires);

	let Wire_Values: Vec<Value> = Wires
		.iter()
		.map(|Wire| Value::String(Wire.clone()))
		.collect();

	let Order_Values: Vec<Value> = Order
		.iter()
		.map(|Index| Value::Number(*Index as f64))
		.collect();

	let Allocator = Allocator::default();

	let Oxc = Body::Ctx::New(&Allocator);

	let Channel_Policies = Oxc.Map_Identifier(
		"CHANNEL_WIRES",
		"Wire",
		vec![
			("Wire", Oxc.Identifier("Wire")),
			(
				"TransportCarrier",
				Oxc.Member(Oxc.Identifier("TransportCarrier"), "TauriIPC"),
			),
			(
				"Backpressure",
				Oxc.Member(Oxc.Identifier("Backpressure"), "DropOldest"),
			),
			("Capacity", Oxc.Number(1024.0)),
			(
				"Coalescing",
				Oxc.Member(Oxc.Identifier("Coalescing"), "None"),
			),
		],
	);

	let Resolve_Channel = Oxc.Block_Arrow(vec![
		Oxc.Declare(VariableDeclarationKind::Let, "Low", Oxc.Number(0.0)),
		Oxc.Declare(
			VariableDeclarationKind::Let,
			"High",
			Oxc.Binary(
				Oxc.Member(Oxc.Identifier("CHANNEL_ORDER"), "length"),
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
					"Index",
					Oxc.Non_Null(Oxc.Computed(
						Oxc.Identifier("CHANNEL_ORDER"),
						Oxc.Identifier("Middle"),
					)),
				),
				Oxc.Declare(
					VariableDeclarationKind::Const,
					"Current",
					Oxc.Non_Null(Oxc.Computed(
						Oxc.Identifier("CHANNEL_WIRES"),
						Oxc.Identifier("Index"),
					)),
				),
				Oxc.If(
					Oxc.Binary(
						Oxc.Identifier("Current"),
						BinaryOperator::StrictEquality,
						Oxc.Identifier("Wire"),
					),
					Oxc.Return(Oxc.Computed(
						Oxc.Identifier("CHANNEL_POLICIES"),
						Oxc.Identifier("Index"),
					)),
					None,
				),
				Oxc.If(
					Oxc.Binary(
						Oxc.Identifier("Current"),
						BinaryOperator::LessThan,
						Oxc.Identifier("Wire"),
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
		Section::Text(Header),
		Section::Import(
			&["Backpressure", "TransportCarrier", "Coalescing"],
			"./TransportPolicy/Policy.js",
			false,
		),
		Section::Export_All("./TransportPolicy/Policy.js"),
		TypeScript_Interface::Fn(
			"ChannelPolicy",
			&[
				("Wire", "string"),
				("TransportCarrier", "TransportCarrier"),
				("Backpressure", "Backpressure"),
				("Capacity", "number"),
				("Coalescing", "Coalescing"),
			],
		),
		Section::Const(
			"CHANNEL_WIRES",
			false,
			None,
			Some("readonly string[]"),
			Value::Array(Wire_Values),
		),
		Section::Const(
			"CHANNEL_ORDER",
			false,
			None,
			Some("readonly number[]"),
			Value::Array(Order_Values),
		),
		Section::Const_Expression(
			"CHANNEL_POLICIES",
			true,
			None,
			Some("readonly ChannelPolicy[]"),
			Channel_Policies,
			&Allocator,
		),
		Section::Arrow(
			"ResolveChannel",
			true,
			None,
			&[Function_Param::New("Wire", "string")],
			Some("ChannelPolicy | undefined"),
			Resolve_Channel,
			&Allocator,
		),
		Section::Export_All("./TransportPolicy/Constants.js"),
	];

	Module::Fn(Sections).expect("Transport::Policy TypeScript channel module renders")
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn Renders_Typed_Channel_Policies_And_Resolver_That_Parse() {
		let Wires = vec![
			String::from("cocoon:notification"),
			String::from("commands:execute"),
		];

		let Text = Fn(&Wires);

		assert!(
			Text.contains("export const CHANNEL_POLICIES: readonly ChannelPolicy[] = CHANNEL_WIRES.map((Wire) => ({"),
			"{Text}"
		);

		assert!(Text.contains("\tWire,\n"), "{Text}");

		assert!(
			Text.contains("TransportCarrier: TransportCarrier.TauriIPC,"),
			"{Text}"
		);

		assert!(Text.contains("Capacity: 1024,"), "{Text}");

		assert!(Text.contains("Coalescing: Coalescing.None"), "{Text}");

		assert!(
			Text.contains("export const ResolveChannel = (Wire: string): ChannelPolicy | undefined => {"),
			"{Text}"
		);

		assert!(Text.contains("let Low = 0;"), "{Text}");

		assert!(Text.contains("let High = CHANNEL_ORDER.length - 1;"), "{Text}");

		assert!(Text.contains("const Middle = Low + High >>> 1;"), "{Text}");

		assert!(Text.contains("const Index = CHANNEL_ORDER[Middle]!;"), "{Text}");

		assert!(Text.contains("const Current = CHANNEL_WIRES[Index]!;"), "{Text}");

		assert!(
			Text.contains("if (Current === Wire) return CHANNEL_POLICIES[Index];"),
			"{Text}"
		);

		assert!(Text.contains("if (Current < Wire) Low = Middle + 1;"), "{Text}");

		assert!(Text.contains("else High = Middle - 1;"), "{Text}");

		assert!(Text.contains("return undefined;"), "{Text}");

		let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

		let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
			&Allocator,
			&Text,
			Syntactic::TypeScript::Oxc::SourceType::ts(),
		);

		assert!(
			Parsed.diagnostics.is_empty(),
			"rendered TransportPolicy.ts parses"
		);
	}
}

use Syntactic::TypeScript::{
	Emit::{Body, Declaration::Param::Function_Param, Module, Section},
	Model::Value::ModelValueEnum as Value,
	Oxc::{Allocator, Ast::ast::VariableDeclarationKind, Syntax::operator::BinaryOperator},
};

use super::Writer::{SortedWireOrder, TypeScript_Interface};
