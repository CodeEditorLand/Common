//! # Common::Build: emit the generated Common projections
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error>>`: emits the generated
//!   projections with `rerun-if-changed` on their authored sources and
//!   write-if-changed so unchanged inputs stay cached.
//! - `MUST NOT` capture a package-wide build identity here: the identity
//!   inventory watches and hashes `Configuration/`, which contains the
//!   generated projections this script writes, so each regeneration flipped the
//!   identity and forced a rebuild; Cargo supplies `CARGO_PKG_VERSION` and no
//!   Common source consumes `LAND_BUILD_IDENTITY`.
//! - Emits the generated error-taxonomy projections (`Configuration/Source/
//!   Generated/ErrorTaxonomy.rs`, `TypeScript/Function/ErrorTaxonomy.ts` and
//!   the compact `TypeScript/Function/ErrorTaxonomy/Constants.ts` re-exported
//!   by the main projection) from the one authored table in
//!   `Substrate/Hosted/Source/ErrorTaxonomy.rs` (the module barrel and its leaf
//!   tree) with `rerun-if-changed` on both, write-if-changed so unchanged inputs
//!   stay cached.
//! - Calls the `Hosted` owner's public renderers
//!   (`Hosted::ErrorTaxonomy::Render::Rust::Fn`,
//!   `Hosted::ErrorTaxonomy::Render::TypeScript::Fn`,
//!   `Hosted::ErrorTaxonomy::Render::TypeScriptConstants::Fn` and
//!   `Hosted::Provenance::Line::Versioned::Fn`) through the build-dependency;
//!   it never path-includes Hosted source.
//! - Validates the one authored telemetry schema in
//!   `Configuration/Source/Communication/Telemetry/Schema.rs` and its `Schema`
//!   leaf tree, then emits the generated typed Rust and TypeScript projections
//!   (`Configuration/Source/Generated/TelemetrySchema.rs` and
//!   `TypeScript/Generated/TelemetrySchema.ts`), plus the compact
//!   event/attribute constants module
//!   `TypeScript/Generated/TelemetrySchema/Constants.ts` re-exported by the
//!   main projection, with `rerun-if-changed` on the schema barrel and leaf
//!   tree, write-if-changed so unchanged inputs stay cached. An invalid schema
//!   fails this build.
//! - Validates the one authored provider-registration family table in
//!   `Configuration/Source/Provider/Registration.rs`, then emits the generated
//!   typed Rust and TypeScript adapters
//!   (`Configuration/Source/Generated/ProviderRegistration.rs` and
//!   `TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts`) with
//!   `rerun-if-changed` on the table and write-if-changed so unchanged inputs
//!   stay cached. An invalid table fails this build.
//! - Validates the one authored transport policy in
//!   `Configuration/Source/Communication/Transport/Policy.rs` and its `Policy`
//!   leaf tree, projects one
//!   channel policy row per wire in
//!   `Configuration/Source/Workbench/IPC/Channel.rs`, then emits the generated
//!   typed Rust and TypeScript projections
//!   (`Configuration/Source/Generated/TransportPolicy.rs`, the compact
//!   carrier/envelope-field/coalescing module
//!   `TypeScript/Generated/TransportPolicy/Policy.ts`, the main
//!   `TypeScript/Generated/TransportPolicy.ts` channel projection that
//!   re-exports it, and the compact scalar-constant module
//!   `TypeScript/Generated/TransportPolicy/Constants.ts` re-exported by the
//!   main TypeScript projection) with `rerun-if-changed` on the policy barrel,
//!   the policy leaf tree and the channel registry and write-if-changed so
//!   unchanged inputs stay cached.
//! - Refuses an invalid schema, table or policy or a projection write failure
//!   (mechanism: `Result` propagated with `?`).
//!
//! ## Limits
//!
//! - Does not own the taxonomy; `Hosted::ErrorTaxonomy` owns the rows and
//!   renderers and this script only writes the projections.
//! - Does not read `Cargo.toml`; Cargo supplies `CARGO_PKG_VERSION` to the
//!   crate.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

const TaxonomySource: &str =
	"../../../Substrate/Hosted/Source/ErrorTaxonomy.rs";

const TaxonomyTree: &str =
	"../../../Substrate/Hosted/Source/ErrorTaxonomy";

const TelemetrySchemaSource: &str =
	"Configuration/Source/Communication/Telemetry/Schema.rs";

const TelemetrySchemaTree: &str =
	"Configuration/Source/Communication/Telemetry/Schema";

const ProviderRegistrationSource: &str =
	"Configuration/Source/Provider/Registration.rs";

const TransportPolicySource: &str =
	"Configuration/Source/Communication/Transport/Policy.rs";

const TransportPolicyTree: &str =
	"Configuration/Source/Communication/Transport/Policy";

const ChannelRegistrySource: &str =
	"Configuration/Source/Workbench/IPC/Channel.rs";

fn main() -> Result<(), Box<dyn std::error::Error>> {
	EmitErrorTaxonomy()?;

	EmitTelemetrySchema()?;

	EmitProviderRegistration()?;

	EmitTransportPolicy()?;

	Ok(())
}

fn EmitErrorTaxonomy() -> Result<(), Box<dyn std::error::Error>> {
	Watch_Existing(TaxonomySource);

	Watch_Existing(TaxonomyTree);

	EmitProjection(
		{
			let Eliminated: &str =
				"Configuration/Source/Generated/ErrorTaxonomy.rs";
			Eliminated
		},
		&Hosted::ErrorTaxonomy::Render::Rust::Fn(),
	)?;

	EmitProjection(
		{
			let Eliminated: &str = "TypeScript/Function/ErrorTaxonomy.ts";
			Eliminated
		},
		&Hosted::ErrorTaxonomy::Render::TypeScript::Fn(),
	)?;

	EmitProjection(
		{
			let Eliminated: &str =
				"TypeScript/Function/ErrorTaxonomy/Constants.ts";
			Eliminated
		},
		&Hosted::ErrorTaxonomy::Render::TypeScriptConstants::Fn(),
	)?;

	Ok(())
}

/// Emit a `rerun-if-changed` directive only for an existing path: Cargo treats
/// a watched missing path as stale on every build.
fn Watch_Existing(At: &str) {
	if std::path::Path::new(At).exists() {
		println!("cargo:rerun-if-changed={At}");
	}
}

fn EmitProjection(Path: &str, Content: &str) -> std::io::Result<()> {
	let Banner = Hosted::Provenance::Line::Versioned::Fn("Common Build", "1");

	let Content = match Content.starts_with(&Banner) {
		true => Content.to_string(),

		false => format!("{Banner}\n{Content}"),
	};

	Hosted::File::WriteChanged::Fn(std::path::Path::new(Path), &Content)
		.map(|_| ())
		.map_err(|Cause| std::io::Error::new(std::io::ErrorKind::Other, Cause))
}

fn EmitTelemetrySchema() -> Result<(), Box<dyn std::error::Error>> {
	Watch_Existing(TelemetrySchemaSource);

	Watch_Existing(TelemetrySchemaTree);

	TelemetrySchema::Validate::Table::Fn().map_err(|Reason| {
		std::io::Error::new(std::io::ErrorKind::InvalidData, Reason)
	})?;

	EmitProjection(
		{
			let Eliminated: &str =
				"Configuration/Source/Generated/TelemetrySchema.rs";
			Eliminated
		},
		&TelemetrySchema::Render::Rust::Fn(),
	)?;

	EmitProjection(
		{
			let Eliminated: &str = "TypeScript/Generated/TelemetrySchema.ts";
			Eliminated
		},
		&TelemetrySchema::Render::TypeScript::Fn(),
	)?;

	EmitProjection(
		{
			let Eliminated: &str =
				"TypeScript/Generated/TelemetrySchema/Constants.ts";
			Eliminated
		},
		&TelemetrySchema::Render::TypeScriptConstants::Fn(),
	)?;

	Ok(())
}

fn EmitProviderRegistration() -> Result<(), Box<dyn std::error::Error>> {
	Watch_Existing(ProviderRegistrationSource);

	ProviderRegistration::Validate().map_err(|Reason| {
		std::io::Error::new(std::io::ErrorKind::InvalidData, Reason)
	})?;

	EmitProjection(
		{
			let Eliminated: &str =
				"Configuration/Source/Generated/ProviderRegistration.rs";
			Eliminated
		},
		&ProviderRegistration::Render_Rust(),
	)?;

	EmitProjection(
		{
			let Eliminated: &str = "TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts";
			Eliminated
		},
		&ProviderRegistration::Render_TypeScript(),
	)?;

	Ok(())
}

fn EmitTransportPolicy() -> Result<(), Box<dyn std::error::Error>> {
	Watch_Existing(TransportPolicySource);

	Watch_Existing(TransportPolicyTree);

	Watch_Existing(ChannelRegistrySource);

	TransportPolicy::Validate::Table::Fn().map_err(|Reason| {
		std::io::Error::new(std::io::ErrorKind::InvalidData, Reason)
	})?;

	let Wires = ReadChannelWires()?;

	TransportPolicy::Validate::Wire::Fn(&Wires).map_err(|Reason| {
		std::io::Error::new(std::io::ErrorKind::InvalidData, Reason)
	})?;

	EmitProjection(
		{
			let Eliminated: &str =
				"Configuration/Source/Generated/TransportPolicy.rs";
			Eliminated
		},
		&TransportPolicy::Render::Rust::Fn(&Wires),
	)?;

	EmitProjection(
		{
			let Eliminated: &str = "TypeScript/Generated/TransportPolicy.ts";
			Eliminated
		},
		&TransportPolicy::Render::TypeScript::Fn(&Wires),
	)?;

	EmitProjection(
		{
			let Eliminated: &str =
				"TypeScript/Generated/TransportPolicy/Policy.ts";
			Eliminated
		},
		&TransportPolicy::Render::TypeScriptPolicy::Fn(),
	)?;

	EmitProjection(
		{
			let Eliminated: &str =
				"TypeScript/Generated/TransportPolicy/Constants.ts";
			Eliminated
		},
		&TransportPolicy::Render::TypeScriptConstants::Fn(),
	)?;

	Ok(())
}

fn ReadChannelWires() -> Result<Vec<String>, Box<dyn std::error::Error>> {
	let Text = std::fs::read_to_string(ChannelRegistrySource)?;

	let mut Wires = Vec::new();

	let mut Inside = false;

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if !Inside {
			if Trimmed == "DefineChannels! {" {
				Inside = true;
			}

			continue;
		}

		if Line.starts_with('}') {
			break;
		}

		if Trimmed.is_empty() || Trimmed.starts_with("//") {
			continue;
		}

		let Some((_, Right)) = Trimmed.split_once("=>") else {
			continue;
		};

		let Literal = Right.trim().trim_end_matches(',').trim();

		let Some(Wire) =
			Literal.strip_prefix('"').and_then(|Each| Each.strip_suffix('"'))
		else {
			return Err(std::io::Error::new(
				std::io::ErrorKind::InvalidData,
				format!(
					"transport policy: malformed channel wire row `{Trimmed}`"
				),
			)
			.into());
		};

		Wires.push(Wire.to_string());
	}

	if Wires.is_empty() {
		return Err(std::io::Error::new(
			std::io::ErrorKind::InvalidData,
			"transport policy: no channel wires were read",
		)
		.into());
	}

	Ok(Wires)
}

#[path = "Source/Communication/Telemetry/Schema.rs"]
mod TelemetrySchema;

#[path = "Source/Provider/Registration.rs"]
mod ProviderRegistration;

#[path = "Source/Communication/Transport/Policy.rs"]
mod TransportPolicy;
