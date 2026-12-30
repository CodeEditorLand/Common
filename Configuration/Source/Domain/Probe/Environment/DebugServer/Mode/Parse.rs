//! # Common::Probe::DebugServer::Mode::Parse: parse the `DebugServer` variable into a Mode

/// Parse the `DebugServer` variable into a `Mode`, defaulting to `Off`.
pub fn Fn() -> Enum {

	match Hosted::Environment::Read::String(
		super::super::Constants::Variable::Const,
	)
	.as_deref()
	.map(str::trim)

	{
		None | Some("") | Some("0") | Some("false") | Some("off")

		| Some("no") => Enum::Off,

		Some(Value) => {
			let Value = Value.to_ascii_lowercase();

			match Value.as_str() {
				"mountain" | "m" | "native" | "rust" => Enum::Mountain,

				"cocoon" | "c" | "eh" | "extension-host" | "node" => {
					Enum::Cocoon
				},

				"both" | "all" | "dual" => Enum::Both,

				// Legacy compat: 1/true/on enables Mountain-only.
				_ if Hosted::Text::Flag::Parse(&Value) == Some(true) => {
					Enum::Mountain
				},

				_ => Enum::Off,
			}
		},
	}
}

use super::Enum;
