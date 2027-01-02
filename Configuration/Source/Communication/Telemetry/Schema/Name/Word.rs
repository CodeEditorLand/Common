//! # Telemetry::Schema::Name::Word: canonical word spelling helper for one mark id segment

pub(super) fn Fn(Segment: &str) -> String {
	let Lower = Segment.to_ascii_lowercase();

	(match Lower.as_str() {
		"browserproxy" => "BrowserProxy",

		"browsertest" => "BrowserTest",

		"browser" => "Browser",

		"skybridge" => "SkyBridge",

		"workbench" => "Workbench",

		"preload" => "Preload",

		"electron" => "Electron",

		"bundled" => "Bundled",

		"sessions" => "Sessions",

		"mountain" => "Mountain",

		"bootstrap" => "Bootstrap",

		"installed" => "Installed",

		"disabled" => "Disabled",

		"missing" => "Missing",

		"resolved" => "Resolved",

		"skipped" => "Skipped",

		"eventually" => "Eventually",

		"unavailable" => "Unavailable",

		"restored" => "Restored",

		"imported" => "Imported",

		"loaded" => "Loaded",

		"import" => "Import",

		"start" => "Start",

		"done" => "Done",

		"error" => "Error",

		"proxy" => "Proxy",

		"probe" => "Probe",

		"phase" => "Phase",

		"script" => "Script",

		"invoke" => "Invoke",

		"wind" => "Wind",

		"mode" => "Mode",

		"tauri" => "Tauri",

		"check" => "Check",

		_ => {
			return {
				let mut Out = String::new();

				let mut First = true;

				for Part in Lower.split('_') {
					if Part.is_empty() {
						continue;
					}

					let mut Chars = Part.chars();

					if let Some(FirstChar) = Chars.next() {
						if First {
							Out.extend(FirstChar.to_uppercase());
						} else {
							Out.push(FirstChar);
						}

						First = false;

						Out.push_str(Chars.as_str());
					}
				}

				Out
			};
		},
	})
	.to_string()
}
