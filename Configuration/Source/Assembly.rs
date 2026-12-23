//! # Common::Assembly: the Common Element's Composite assembly
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly!` declares the `Common` assembly: twelve
//!   materials, `Requires: ["clock"]` and `Provides: ["contracts"]`.
//! - `MUST` keep every material's `Operation` inside its `Division`: the macro
//!   asserts it at compile time (`const _: () = assert!(...)`).
//! - Refuses a duplicate material or key edge when the graph is folded
//!   (mechanism: `Graph() -> Result<Connective, String>`).
//!
//! ## Limits
//!
//! - Does not implement a material: it names the Division/Operation pair and
//!   leaves the body to the material's context.
//!
//! Because: naming the materials here lets the backplane fold Common into the
//! same graph as every other Element.

Compositional::Element_Assembly! {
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

		("Keybinding", Formation, "Bind", "key", "command"),

		("Surface", Formation, "Bind", "identity", "path")
	],

	Requires: ["clock"],

	Provides: ["contracts"],
}
