//! # IPC::TypeScriptRegistry::Scan::Wires: scrape the wire strings out of a TS registry object

/// Scrape the wire strings out of a TS registry object.
///
/// Kept as the narrow reader used by the IPC parity tests; `Compare::Fn` reads
/// the property pairing through `Scan::Entries::Fn`.
pub(crate) fn Fn(Source:&str) -> Vec<String> {

	C!(Mapped_Into(super::Entries::Fn(Source), |(_, Wire)| Wire))
}
