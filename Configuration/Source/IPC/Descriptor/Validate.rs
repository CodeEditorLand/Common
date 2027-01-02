//! # IPC::Descriptor::Validate: table invariants for the descriptor owner
//!
//! ## Contract
//!
//! - `Rows(&[Row::Struct]) -> Vec<String>`: validates unique Channel variants/wires,
//!   unique Event variants/wires and `sky://` scheme, unique Route/Binding/
//!   Renderer rows, closed route kind/reason/owner fields, non-empty required
//!   fields, DisabledWire referents against Channel wires, Binding/
//!   RendererEvent referents against SkyEvent wires, mandatory Channel Dispatch/
//!   Target fields, and CommandSpec channel/args/target/capability/context/contract
//!   invariants. Metadata rows are validated too: unique non-empty
//!   `DispatchGate` prefixes must be `Route::Tier` prefixes; unique non-empty
//!   `HighFrequencyWire` wires; unique non-empty `CustomTarget`
//!   wire/target/context/arguments rows whose wires have no Channel row; one
//!   unique `HandlerSignature` per MountainHandler Channel wire whose
//!   target/Async|Sync/context/arguments are non-empty and whose target equals
//!   the Channel target; and unique `AliasSpelling` variant/target pairs whose
//!   variant is a Channel variant.
//! - `Fn() -> Vec<String>`: validates `Table::Rows()`.
//! - Pure and read-only; no filesystem, no gate registration (task-249 owns the
//!   single coverage validator entry).
//!
//! ## Limits
//!
//! - Validates the table rows; the single cross-tree projection/handler
//!   freshness check remains task-249/347/353 (folded by deletion/simplification,
//!   not a new gate from this owner).

use std::collections::{BTreeMap, BTreeSet};

use super::Row::{self, Binding, Dispatch, Kind, Renderer, Route};
use super::Table;

fn Route_Tag(Route: Route) -> &'static str {
	match Route {
		Route::Alias { .. } => "Alias",
		Route::Predicate { .. } => "Predicate",
		Route::Tier { .. } => "Tier",
		Route::Swallow { .. } => "Swallow",
		Route::StockChannel { .. } => "StockChannel",
		Route::DisabledWire { .. } => "DisabledWire",
		Route::Pinned { .. } => "Pinned",
	}
}

fn Renderer_Tag(Renderer: Renderer) -> &'static str {
	match Renderer {
		Renderer::Send { .. } => "Send",
		Renderer::Event { .. } => "Event",
		Renderer::Internal { .. } => "Internal",
	}
}

/// Validate one descriptor row slice.
pub fn Rows(Input: &[Row::Struct]) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	if Input.is_empty() {
		Findings.push(String::from("descriptor: table is empty"));

		return Findings;
	}

	let mut Channel_Variants: BTreeSet<&'static str> = BTreeSet::new();

	let mut Channel_Wires: BTreeSet<&'static str> = BTreeSet::new();

	let mut Event_Variants: BTreeSet<&'static str> = BTreeSet::new();

	let mut Event_Wires: BTreeSet<&'static str> = BTreeSet::new();

	let mut Routes: BTreeSet<(&'static str, &'static str)> = BTreeSet::new();

	let mut Bindings: BTreeSet<(&'static str, &'static str)> = BTreeSet::new();

	let mut Renderers: BTreeSet<(&'static str, &'static str)> = BTreeSet::new();

	let mut Aliases: BTreeSet<(&'static str, &'static str)> = BTreeSet::new();

	let mut Dispatch_Gates: BTreeSet<&'static str> = BTreeSet::new();

	let mut Route_Tier_Prefixes: BTreeSet<&'static str> = BTreeSet::new();

	let mut High_Frequency_Wires: BTreeSet<&'static str> = BTreeSet::new();

	let mut Custom_Target_Wires: BTreeSet<&'static str> = BTreeSet::new();

	let mut Handler_Targets: BTreeMap<&'static str, &'static str> = BTreeMap::new();

	let mut Handler_Signatures: BTreeMap<&'static str, &'static str> = BTreeMap::new();

	for Each in Input {
		if Each.Key.trim().is_empty() {
			Findings.push(format!("descriptor: {:?} row has an empty Key", Each.Kind));
		}

		match Each.Kind {
			Kind::Channel => {
				if Each.Variant.trim().is_empty() || Each.Wire.trim().is_empty() {
					Findings.push(String::from("descriptor: Channel row missing variant or wire"));
				}

				if !Channel_Variants.insert(Each.Variant) {
					Findings.push(format!("descriptor: duplicate Channel variant `{}`", Each.Variant));
				}

				if !Channel_Wires.insert(Each.Wire) {
					Findings.push(format!("descriptor: duplicate Channel wire `{}`", Each.Wire));
				}

				if Each.Route.is_some() || Each.Binding.is_some() || Each.Renderer.is_some() {
					Findings.push(format!("descriptor: Channel row `{}` carries a non-channel payload", Each.Key));
				}

				if Each.Dispatch.is_none() {
					Findings.push(format!("descriptor: Channel row `{}` has no Dispatch class", Each.Key));
				}

				if Each.Dispatch == Some(Dispatch::MountainHandler) {
					Handler_Targets.insert(Each.Wire, Each.Target);
				}

				if Each.Target.trim().is_empty() {
					Findings.push(format!("descriptor: Channel row `{}` has an empty Target", Each.Key));
				}

				if let Some(Command) = Each.Command {
					if Command.Channel != Each.Variant {
						Findings.push(format!("descriptor: CommandSpec `{}` channel field disagrees with row `{}`", Command.Channel, Each.Key));
					}

					if Command.ResultLayout.trim().is_empty() || Command.Target.trim().is_empty() || Command.Capability.trim().is_empty() || Command.Context.trim().is_empty() || Command.Contract.trim().is_empty() {
						Findings.push(format!("descriptor: CommandSpec `{}` is missing result/target/capability/context/contract", Each.Key));
					}

					for Arg in Command.Args {
						if Arg.Name.trim().is_empty() || Arg.Source.trim().is_empty() || Arg.Kind.trim().is_empty() {
							Findings.push(format!("descriptor: CommandSpec `{}` has an incomplete argument", Each.Key));
						}
					}
				}
			},

			Kind::Event => {
				if Each.Variant.trim().is_empty() || !Each.Wire.starts_with("sky://") {
					Findings.push(format!("descriptor: Event row `{}` needs a variant and a sky:// wire", Each.Key));
				}

				if !Event_Variants.insert(Each.Variant) {
					Findings.push(format!("descriptor: duplicate Event variant `{}`", Each.Variant));
				}

				if !Event_Wires.insert(Each.Wire) {
					Findings.push(format!("descriptor: duplicate Event wire `{}`", Each.Wire));
				}

				if Each.Direction != super::Row::Direction::HostToClient {
					Findings.push(format!("descriptor: Event row `{}` must be HostToClient", Each.Key));
				}
			},

			Kind::Route => {
				let Some(Route) = Each.Route else {
					Findings.push(format!("descriptor: Route row `{}` has no Route payload", Each.Key));

					continue;
				};

				if !Routes.insert((Route_Tag(Route), Each.Key)) {
					Findings.push(format!("descriptor: duplicate Route row `{}`/`{}`", Route_Tag(Route), Each.Key));
				}

				match Route {
					Route::Tier { Prefix, Capability } => {
						Route_Tier_Prefixes.insert(Prefix);
						if Prefix.trim().is_empty() || Capability.trim().is_empty() {
							Findings.push(format!("descriptor: Tier row `{}` needs prefix and capability", Each.Key));
						}
					},

					Route::Alias { Channel, Prefix } => {
						if Channel.trim().is_empty() || Prefix.trim().is_empty() {
							Findings.push(format!("descriptor: Alias row `{}` needs channel and prefix", Each.Key));
						}
					},
					Route::Predicate { Prefix } => {
						if Prefix.trim().is_empty() { Findings.push(format!("descriptor: empty Predicate `{}`", Each.Key)); }
					},
					Route::Swallow { Channel, Kind, Owner } => {
						if Channel.trim().is_empty() || Owner.trim().is_empty() || !matches!(Kind, "Native" | "Discard") {
							Findings.push(format!("descriptor: Swallow row `{}` needs channel, Native/Discard kind and owner", Each.Key));
						}
					},
					Route::StockChannel { Channel, Reason } => {
						if Channel.trim().is_empty() || Reason.trim().is_empty() {
							Findings.push(format!("descriptor: StockChannel row `{}` needs channel and reason", Each.Key));
						}
					},
					Route::DisabledWire { Wire, Reason } => {
						if Wire.trim().is_empty() || Reason.trim().is_empty() {
							Findings.push(format!("descriptor: DisabledWire row `{}` needs wire and reason", Each.Key));
						}
					},
					Route::Pinned { Prefix } => {
						if Prefix.trim().is_empty() { Findings.push(format!("descriptor: empty Pinned `{}`", Each.Key)); }
					},
				}
			},

			Kind::Binding => {
				let Some(Binding::ChannelEvent { Channel, Event, Wire }) = Each.Binding else {
					Findings.push(format!("descriptor: Binding row `{}` has no ChannelEvent payload", Each.Key));

					continue;
				};

				if Channel.trim().is_empty() || Event.trim().is_empty() || Wire.trim().is_empty() {
					Findings.push(format!("descriptor: Binding row `{}` needs channel, event and wire", Each.Key));
				}

				if !Bindings.insert((Channel, Event)) {
					Findings.push(format!("descriptor: duplicate Binding `{Channel}.{Event}`"));
				}
			},

			Kind::DispatchGate => {
				if Each.Variant.trim().is_empty() || !Dispatch_Gates.insert(Each.Variant) {
					Findings.push(format!("descriptor: DispatchGate row `{}` is empty or duplicated", Each.Key));
				}
			},

			Kind::HighFrequencyWire => {
				if Each.Wire.trim().is_empty() || !High_Frequency_Wires.insert(Each.Wire) {
					Findings.push(format!("descriptor: HighFrequencyWire row `{}` is empty or duplicated", Each.Key));
				}
			},

			Kind::CustomTarget => {
				if Each.Wire.trim().is_empty()
					|| Each.Target.trim().is_empty()
					|| Each.Context.trim().is_empty()
					|| Each.Arguments.trim().is_empty()
					|| !Custom_Target_Wires.insert(Each.Wire)
				{
					Findings.push(format!("descriptor: CustomTarget row `{}` needs wire/target/context/arguments and must be unique", Each.Key));
				}
			},

			Kind::HandlerSignature => {
				if Each.Wire.trim().is_empty()
					|| Each.Target.trim().is_empty()
					|| !matches!(Each.Variant, "Async" | "Sync")
					|| Each.Context.trim().is_empty()
					|| Each.Arguments.trim().is_empty()
					|| Handler_Signatures.insert(Each.Wire, Each.Target).is_some()
				{
					Findings.push(format!(
						"descriptor: HandlerSignature row `{}` needs wire/target/Async|Sync/context/arguments and must be unique",
						Each.Key
					));
				}
			},

			Kind::AliasSpelling => {
				if Each.Variant.trim().is_empty() || Each.Target.trim().is_empty() {
					Findings.push(format!("descriptor: AliasSpelling row `{}` needs variant and TypeScript spelling", Each.Key));
				}

				if !Aliases.insert((Each.Variant, Each.Target)) {
					Findings.push(format!("descriptor: duplicate AliasSpelling `{}`", Each.Variant));
				}
			},

			Kind::Renderer => {
				let Some(Renderer) = Each.Renderer else {
					Findings.push(format!("descriptor: Renderer row `{}` has no Renderer payload", Each.Key));

					continue;
				};

				let Name = match Renderer {
					Renderer::Send { Name, .. } | Renderer::Event { Name, .. } | Renderer::Internal { Name } => Name,
				};

				if Name.trim().is_empty() {
					Findings.push(format!("descriptor: Renderer row `{}` has an empty Name", Each.Key));
				}

				if !Renderers.insert((Renderer_Tag(Renderer), Name)) {
					Findings.push(format!("descriptor: duplicate Renderer `{}`/`{Name}`", Renderer_Tag(Renderer)));
				}
			},
		}
	}

	for Prefix in &Dispatch_Gates {
		if !Route_Tier_Prefixes.contains(Prefix) {
			Findings.push(format!("descriptor: DispatchGate prefix `{Prefix}` is not a Route::Tier prefix"));
		}
	}

	for (Wire, Target) in &Handler_Targets {
		match Handler_Signatures.get(Wire) {
			Some(Signature_Target) if *Signature_Target == *Target => {},

			Some(Signature_Target) => {
				Findings.push(format!(
					"descriptor: HandlerSignature target `{Signature_Target}` for wire `{Wire}` differs from Channel target `{Target}`"
				));
			},

			None => {
				Findings.push(format!(
					"descriptor: MountainHandler wire `{Wire}` has no HandlerSignature row"
				));
			},
		}
	}

	for Wire in Handler_Signatures.keys() {
		if !Handler_Targets.contains_key(Wire) {
			Findings.push(format!(
				"descriptor: HandlerSignature wire `{Wire}` is not a MountainHandler Channel wire"
			));
		}
	}

	for Wire in &Custom_Target_Wires {
		if Channel_Wires.contains(Wire) {
			Findings.push(format!(
				"descriptor: CustomTarget wire `{Wire}` already has a Channel row"
			));
		}
	}

	for Each in Input {
		if Each.Kind == Kind::AliasSpelling && !Channel_Variants.contains(Each.Variant) {
			Findings.push(format!("descriptor: AliasSpelling `{}` is not a Channel variant", Each.Variant));
		}

		if let Some(Route::DisabledWire { Wire, .. }) = Each.Route {
			if !Channel_Wires.contains(Wire) {
				Findings.push(format!("descriptor: DisabledWire `{Wire}` is not a Channel wire"));
			}
		}

		if let Some(Binding::ChannelEvent { Wire, .. }) = Each.Binding {
			if !Event_Wires.contains(Wire) {
				Findings.push(format!("descriptor: Binding wire `{Wire}` is not a SkyEvent wire"));
			}
		}

		if let Some(Renderer::Event { Wire, .. }) = Each.Renderer {
			if !Event_Wires.contains(Wire) {
				Findings.push(format!("descriptor: RendererEvent wire `{Wire}` is not a SkyEvent wire"));
			}
		}
	}

	Findings
}

/// Validate the authored descriptor table.
pub fn Fn() -> Vec<String> { Rows(Table::Rows()) }

