//! # Transport::Policy::Render::TypeScript: render the generated TypeScript channel projection
//!
//! ## Contract
//!
//! - `Fn(&[String]) -> String`: renders the main `TransportPolicy.ts` channel
//!   projection from `Wires`, re-exporting the compact policy and constants
//!   modules.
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
	let mut Out = String::new();

	Out.push_str("/**\n * # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy\n *\n * Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script.\n * Consume through `@codeeditorland/common/Generated/TransportPolicy.js`. Do not edit by hand.\n *\n * ## Contract\n *\n * - The carrier, envelope-field and coalescing policy rows and resolvers live in `TransportPolicy/Policy.ts` and are re-exported here for existing consumers.\n * - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.\n * - The limit constants are the single authored frame, queue, budget and timeout numbers; they live in `TransportPolicy/Constants.ts` and are re-exported here for constant-only consumers.\n *\n * ## Limits\n *\n * - Declares policy only; carrier adapters own their I/O loops.\n */\n\n");

	Out.push_str("import {\n\tBackpressure,\n\tTransportCarrier,\n\tCoalescing,\n} from \"./TransportPolicy/Policy.js\";\n\nexport * from \"./TransportPolicy/Policy.js\";\n\n");

	Out.push_str("export interface ChannelPolicy {\n\treadonly Wire: string;\n\n\treadonly TransportCarrier: TransportCarrier;\n\n\treadonly Backpressure: Backpressure;\n\n\treadonly Capacity: number;\n\n\treadonly Coalescing: Coalescing;\n}\n\n");

	Out.push_str("const CHANNEL_WIRES: readonly string[] = [\n");

	for Wire in Wires {
		Out.push_str("\t\"");

		Out.push_str(&Hosted::Escape::Rust::Fn(Wire));

		Out.push_str("\",\n");
	}

	Out.push_str("];\n\nconst CHANNEL_ORDER: readonly number[] = [\n");

	let Order = SortedWireOrder::Fn(Wires);

	for Index in &Order {
		let _ = writeln!(Out, "\t{Index},");
	}

	Out.push_str("];\n\nexport const CHANNEL_POLICIES: readonly ChannelPolicy[] = CHANNEL_WIRES.map((Wire) => ({ Wire, TransportCarrier: TransportCarrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None }));\n\n");

	Out.push_str("export const ResolveChannel = (Wire: string): ChannelPolicy | undefined => {\n\tlet Low = 0;\n\tlet High = CHANNEL_ORDER.length - 1;\n\twhile (Low <= High) {\n\t\tconst Middle = (Low + High) >>> 1;\n\t\tconst Index = CHANNEL_ORDER[Middle]!;\n\t\tconst Current = CHANNEL_WIRES[Index]!;\n\t\tif (Current === Wire) return CHANNEL_POLICIES[Index];\n\t\tif (Current < Wire) Low = Middle + 1;\n\t\telse High = Middle - 1;\n\t}\n\treturn undefined;\n};\n\n");

	Out.push_str("export * from \"./TransportPolicy/Constants.js\";\n");

	Out
}

use std::fmt::Write as _;

use super::Writer::SortedWireOrder;
