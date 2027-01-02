//! # IPC::Descriptor::DomMirrorChannels: the typed DOMMirrorChannels selector view over the descriptor SkyEvent rows
//!
//! ## Contract
//!
//! - `Selector`: the 8 descriptor mirror wires in `DOMMirrorChannels` order:
//!   `sky://diagnostics/changed`, `sky://editor/applyEdits`,
//!   `sky://editor/openDocument`, `sky://editor/saveAll`,
//!   `sky://output/replace`, `sky://statusbar/dispose`,
//!   `sky://statusbar/dispose-entry`, `sky://statusbar/set-entry`.
//! - `Rows() -> Vec<Row>`: select each `Selector` wire from
//!   `Table::Event_By_Wire` and return the typed `Variant`, `Wire` and
//!   `DomEvent` (`sky://` -> `cel:`, `/` -> `:`) rows in `Selector` order.
//! - `MUST` keep this selector the one owner for StateAuthority's
//!   `DOMMirrorChannels` table and the generated Wind `SkyEvent.ts`
//!   `DOMMirrorChannels` projection; consumers do not repeat the wire list or
//!   a regex.
//! - Pure and read-only; excludes the separate 22-wire
//!   `Common::Workbench::IPC::SkyEvent::DomMirrors` SkyChannels column.
//!
//! ## Limits
//!
//! - Preserves the historical StateAuthority selection semantics: a selector
//!   wire with no matching `Kind::Event` row or without the `sky://` scheme is
//!   skipped; tests pin the exact 8 rows and their descriptor referents.

/// One typed DOMMirrorChannels row: SkyEvent variant, descriptor wire and
/// derived `cel:*` DOM event name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Row {
	pub Variant: &'static str,
	pub Wire: &'static str,
	pub DomEvent: String,
}

/// The descriptor mirror wires in `DOMMirrorChannels` order.
pub const Selector: &[&str] = &[
	"sky://diagnostics/changed",
	"sky://editor/applyEdits",
	"sky://editor/openDocument",
	"sky://editor/saveAll",
	"sky://output/replace",
	"sky://statusbar/dispose",
	"sky://statusbar/dispose-entry",
	"sky://statusbar/set-entry",
];

/// The typed DOMMirrorChannels rows selected from `Table::Events()`.
pub fn Rows() -> Vec<Row> {
	let mut Out = Vec::new();

	for &Wire in Selector {
		let Some(Event) = Table::Event_By_Wire(Wire) else {
			continue;
		};

		let Some(DomEvent) = Dom_Event_Of(Event.Wire) else {
			continue;
		};

		Out.push(Row {
			Variant: Event.Variant,
			Wire: Event.Wire,
			DomEvent,
		});
	}

	Out
}

/// Derive the `cel:*` DOM event name from one descriptor wire by convention.
fn Dom_Event_Of(Wire: &str) -> Option<String> {
	let Rest = Wire.strip_prefix("sky://")?;

	Some(format!("cel:{}", Rest.replace('/', ":")))
}

use super::Table;
