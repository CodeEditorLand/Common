//! # Telemetry::Schema::Name::KeyVariant: canonical generated constant name for one property key

/// Canonical generated constant name for a property key.
pub fn Fn(Key: &str) -> String {
	let mut Out = String::new();

	for Part in Key.split(|C| C == '.' || C == '_' || C == '-') {
		if Part.is_empty() {
			continue;
		}

		let Lower = Part.to_ascii_lowercase();

		let Canonical = match Lower.as_str() {
			"ipc" => "IPC",

			"rpc" => "RPC",

			"uris" => "URIs",

			"id" => "ID",

			"os" => "OS",

			"pid" => "PID",

			"exthost" => "ExtHost",

			"sidecar" => "SideCar",

			_ => {
				let mut Chars = Lower.chars();

				let mut Word = String::new();

				if let Some(First) = Chars.next() {
					Word.extend(First.to_uppercase());

					Word.push_str(Chars.as_str());
				}

				Out.push_str(&Word);

				continue;
			},
		};

		Out.push_str(Canonical);
	}

	Out
}
