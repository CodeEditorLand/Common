//! # Common::Probe::DebugServer::Mode::Parse: parse the `DebugServer` variable into a Mode

/// Parse the `DebugServer` variable into a `Mode`, defaulting to `Off`.
pub fn Fn() -> DebugServerModeEnum {
	match Hosted::Environment::Read::String(
		super::super::Constants::Variable::Const,
	)
	.as_deref()
	.map(str::trim)
	{
		None | Some("") | Some("0") | Some("false") | Some("off")
		| Some("no") => DebugServerModeEnum::Off,

		Some(Value) => {
			let Value = Value.to_ascii_lowercase();

			match Value.as_str() {
				"mountain" | "m" | "native" | "rust" => {
					DebugServerModeEnum::Mountain
				},

				"cocoon" | "c" | "eh" | "extension-host" | "node" => {
					DebugServerModeEnum::Cocoon
				},

				"both" | "all" | "dual" => DebugServerModeEnum::Both,

				// Legacy compat: 1/true/on enables Mountain-only.
				_ if Hosted::Text::Flag::Parse(&Value) == Some(true) => {
					DebugServerModeEnum::Mountain
				},

				_ => DebugServerModeEnum::Off,
			}
		},
	}
}

use super::DebugServerModeEnum;
