//! # Common::Assembly: the Common Element's Materia assembly
//!
//! ## What this is
//!
//! The `Materia::Assembly` for Common: the materials it implements and the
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

use Backplane::Backplane as Graph_Type;
use Materia::{Assembly as Declaration_Type, Catalogue::Division, Material};

/// The materials Common implements.
pub fn Materials() -> Vec<Material> {
	vec![
		Material::New(
			"Document",
			Division::Notation,
			"Encode",
			"document",
			"text",
		),
		Material::New(
			"Workspace",
			Division::Archive,
			"Index",
			"root",
			"workspace",
		),
		Material::New(
			"FileSystem",
			Division::Archive,
			"Store",
			"path",
			"entry",
		),
		Material::New(
			"Command",
			Division::Exchange,
			"Deliver",
			"request",
			"response",
		),
		Material::New(
			"ExtensionManagement",
			Division::Formation,
			"Bind",
			"parts",
			"extension",
		),
		Material::New(
			"Terminal",
			Division::Motion,
			"Invoke",
			"command",
			"process",
		),
		Material::New(
			"Webview",
			Division::Interaction,
			"Render",
			"view",
			"frame",
		),
		Material::New("IPC", Division::Exchange, "Route", "message", "channel"),
		Material::New(
			"Diagnostic",
			Division::Evidence,
			"Explain",
			"source",
			"report",
		),
		Material::New(
			"Telemetry",
			Division::Evidence,
			"Measure",
			"sample",
			"series",
		),
		Material::New(
			"Keybinding",
			Division::Formation,
			"Bind",
			"key",
			"command",
		),
	]
}

/// The Division/Operation address of each material Common implements.
pub fn Addresses() -> Vec<String> { Materia::Addresses(&Materials()) }

/// Common's assembly over its materials.
pub fn Declaration() -> Declaration_Type {
	Declaration_Type::From_Materials(
		"Common",
		&Materials(),
		&["clock"],
		&["contracts"],
	)
}

/// Fold Common's assembly into a backplane graph.
pub fn Graph() -> Result<Graph_Type, String> {
	let Declaration = Declaration();

	let Out = Backplane::Assembly_Graph(
		&Declaration.Name,
		&Declaration.Materials,
		&Declaration.Requires,
		&Declaration.Provides,
	)
	.map_err(|Why| Why.Text())?;

	Out.Validate()?;

	Ok(Out)
}
