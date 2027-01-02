//! # Transport::Policy::Render::TypeScript: render the generated TypeScript channel projection
//!
//! ## Contract
//!
//! - `Fn(&[String]) -> String`: renders the main `TransportPolicy.ts` channel
//!   projection from `Wires`, re-exporting the compact policy and constants
//!   modules through typed `Section::Export_All` rows, composed through
//!   `Syntactic::TypeScript::Emit::Module` from typed `Section` rows and printed
//!   by OXC; only the authored header stays `Section::Text`.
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
		Section::Const(
			"CHANNEL_POLICIES",
			true,
			None,
			Some("readonly ChannelPolicy[]"),
			Value::Raw(
				"CHANNEL_WIRES.map((Wire) => ({ Wire, TransportCarrier: TransportCarrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None }))".to_string(),
			),
		),
		Section::Const(
			"ResolveChannel",
			true,
			None,
			None,
			Value::Raw(
				r#"(Wire: string): ChannelPolicy | undefined => {
	let Low = 0;
	let High = CHANNEL_ORDER.length - 1;
	while (Low <= High) {
		const Middle = (Low + High) >>> 1;
		const Index = CHANNEL_ORDER[Middle]!;
		const Current = CHANNEL_WIRES[Index]!;
		if (Current === Wire) return CHANNEL_POLICIES[Index];
		if (Current < Wire) Low = Middle + 1;
		else High = Middle - 1;
	}
	return undefined;
}"#.to_string(),
			),
		),
		Section::Export_All("./TransportPolicy/Constants.js"),
	];

	Module::Fn(Sections).expect("Transport::Policy TypeScript channel module renders")
}

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::Value::ModelValueEnum as Value,
};

use super::Writer::{SortedWireOrder, TypeScript_Interface};
