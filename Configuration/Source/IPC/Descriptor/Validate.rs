//! # IPC::Descriptor::Validate: table invariants for the descriptor owner
//!
//! ## Contract
//!
//! - `Rows(&[Row::Struct]) -> Vec<String>`: validates unique Channel variants/wires,
//!   unique Event variants/wires and `sky://` scheme, unique Route/Binding/
//!   Renderer rows, closed route kind/reason/owner fields, non-empty required
//!   fields, DisabledWire referents against Channel wires, and Binding/
//!   RendererEvent referents against SkyEvent wires.
//! - `Fn() -> Vec<String>`: validates `Table::Rows()`.
//! - Pure and read-only; no filesystem, no gate registration (task-249 owns the
//!   single coverage validator entry).
//!
//! ## Limits
//!
//! - This slice validates the populated identity/event/route/binding/renderer
//!   rows; Channel dispatch-target and CommandSpec invariants arrive with
//!   their rows.

use std::collections::BTreeSet;

use super::Row::{self, Binding, Kind, Renderer, Route};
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

				if Each.Route.is_some() || Each.Binding.is_some() || Each.Renderer.is_some() || Each.Command.is_some() {
					Findings.push(format!("descriptor: Channel row `{}` carries a non-channel payload", Each.Key));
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
					Route::Alias { Channel, Prefix } => {
						if Channel.trim().is_empty() || Prefix.trim().is_empty() {
							Findings.push(format!("descriptor: Alias row `{}` needs channel and prefix", Each.Key));
						}
					},
					Route::Predicate { Prefix } => {
						if Prefix.trim().is_empty() { Findings.push(format!("descriptor: empty Predicate `{}`", Each.Key)); }
					},
					Route::Tier { Prefix, Capability } => {
						if Prefix.trim().is_empty() || Capability.trim().is_empty() {
							Findings.push(format!("descriptor: Tier row `{}` needs prefix and capability", Each.Key));
						}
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

	for Each in Input {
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

