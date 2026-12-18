//! # Common::Assembly: the Common Element's Composite assembly
//!
//! ## What this is
//!
//! The `Composite::Assembly` for Common: the materials it implements and the
//! provider keys it requires and provides.
//!
//! ## Why it exists
//!
//! Every Element is an assembly over Materials. Naming them here lets the
//! backplane fold Common into the same graph as every other Element.
//!
//! ## What it refuses
//!
//! - A material whose Operation is outside its Division.
//! - An assembly with an unnamed material or a duplicate key.

Connective::Element_Assembly! {
	Name: "Common",

	Materials: [
		("Document", Notation, "Encode", "document", "text"),

		("Workspace", Archive, "Index", "root", "workspace"),

		("FileSystem", Archive, "Store", "path", "entry"),

		("Command", Exchange, "Deliver", "request", "response"),

		("ExtensionManagement", Formation, "Bind", "parts", "extension"),

		("Terminal", Motion, "Invoke", "command", "process"),

		("Webview", Interaction, "Render", "view", "frame"),

		("IPC", Exchange, "Route", "message", "channel"),

		("Diagnostic", Evidence, "Explain", "source", "report"),

		("Telemetry", Evidence, "Measure", "sample", "series"),

		("Keybinding", Formation, "Bind", "key", "command")
	],

	Requires: ["clock"],

	Provides: ["contracts"],
}
