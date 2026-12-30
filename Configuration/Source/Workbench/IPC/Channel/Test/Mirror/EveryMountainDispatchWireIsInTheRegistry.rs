//! # IPC::Channel::Test::EveryMountainDispatchWireIsInTheRegistry: every Mountain dispatch wire is registered

/// Every wire Mountain's `DispatchMatch.rs` handles must be in the
/// registry: a wire handled by Mountain but missing here cannot be named
/// by any consumer and drifts silently.
///
/// An `Ack` reason (`Reason::New("Commands:EventAck")`) is the
/// acknowledgement label, not an IPC wire, and is skipped; Mountain's
/// dispatch wires are `Store::Foundation::Vocabulary::IPC::*` constants plus
/// the few lowercase literal match arms.
///
/// A standalone Common checkout has no Mountain sibling; that is
/// `NotEvaluated`, never agreement.
#[test]
fn Fn() {
	let Path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
	);

	let Ok(Text) = std::fs::read_to_string(&Path) else {
		println!("NotEvaluated: {} is absent", Path.display());

		return;
	};

	let Known:BBTreeSet<String> =
		Enum::All().iter().map(|Variant| Variant.AsStr().to_string()).collect();

	let mut Missing:Vec<String> = Vec::new();

	let mut Rest = Text.as_str();

	while let Some(Start) = Rest.find('"') {
		let After = &Rest[Start + 1..];

		let Some(End) = After.find('"') else {
			break;
		};

		let Part = &After[..End];

		let Before = Rest[..Start].trim_end();

		Rest = &After[End + 1..];

		if Before.ends_with("Reason::New(") {
			continue;
		}

		let Some((Prefix, Method)) = Part.split_once(':') else {
			continue;
		};

		if !(Prefix
			.chars()
			.next()
			.is_some_and(|First| First.is_ascii_lowercase())
			&& Prefix.chars().all(|Each| Each.is_ascii_alphanumeric()))
			|| !(!Method.is_empty()
				&& Method
					.chars()
					.all(|Each| Each.is_ascii_alphanumeric() || Each == '_'))
		{
			continue;
		}

		if !Known.contains(Part) {
			Missing.push(Part.to_string());
		}
	}

	Missing.sort();

	Missing.dedup();

	assert!(
		Missing.is_empty(),
		"Mountain dispatches wires missing from Channel.rs: {:?}",
		Missing
	);
}

use bbtree::unsync::BBTreeSet;

use super::super::super::Enum;
