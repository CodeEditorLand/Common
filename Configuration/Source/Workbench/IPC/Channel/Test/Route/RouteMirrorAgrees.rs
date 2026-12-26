//! # IPC::Channel::Test::RouteMirrorAgrees: Route matches its TypeScript mirror

/// Guards against drift between `Route` and its TS mirror at
/// `Element/Wind/Source/IPC/ChannelRouteMap.ts`. A standalone Common
/// checkout has no Wind sibling: that is `NotEvaluated`, never agreement.
#[test]
fn Fn() {

	let At = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../Wind/Source/IPC/ChannelRouteMap.ts");

	let Text = C!(Take_Ok(std::fs::read_to_string(&At), Each, _, {
		println!("NotEvaluated: {} missing", At.display());

		return;
	}));

	for (Channel, Prefix) in Route::Alias {
		assert!(
			Text.contains(&format!("	{Channel}: \"{Prefix}\"")),

			"route alias {Channel} -> {Prefix} missing from \
			 ChannelRouteMap.ts"
		);
	}

	let ExpectedPredicate = format!(
		"export const RoutePredicatePrefixes: readonly string[] = [{}];",

		Route::Predicate
			.iter()
			.map(|Each| format!("\"{Each}\""))
			.collect::<Vec<_>>()
			.join(", ")
	);

	for Prefix in Route::Predicate {
		assert!(
			ExpectedPredicate.contains(&format!("\"{Prefix}\"")),

			"route predicate prefix {Prefix} missing from \
			 ChannelRouteMap.ts"
		);
	}

	for (Prefix, Capability) in Route::Tier {
		assert!(
			Text.contains(&format!("	{Prefix}: \"{Capability}\"")),

			"route tier {Prefix} -> {Capability} missing from \
			 ChannelRouteMap.ts"
		);
	}

	for (Channel, Kind, Owner) in Route::Swallow {
		assert!(
			Text.contains(&format!(
				"\t\t\"{Channel}\",\n\t\t\"{Kind}\",\n\t\t\"{Owner}\"\n\t]"
			)),

			"route swallow {Channel} -> {Kind}/{Owner} missing from \
			 ChannelRouteMap.ts"
		);
	}

	let AliasSection = Text
		.split("export const RoutePredicatePrefixes")
		.next()
		.unwrap_or(&Text);

	let AfterPredicate =
		Text.split("export const RoutePredicatePrefixes").nth(1).unwrap_or("");

	let TierSection = AfterPredicate
		.split("export const ChannelRouteTier")
		.nth(1)
		.unwrap_or("");

	assert_eq!(
		AliasSection
			.lines()
			.filter(|Line| Line.starts_with('\t') && Line.contains(": \""))
			.count(),

		Route::Alias.len()
	);

	assert!(
		Text.contains(&ExpectedPredicate),

		"route predicate mirror is not the OXC-rendered array"
	);

	assert_eq!(
		TierSection
			.split("export const ChannelRouteSwallow")
			.next()
			.unwrap_or(TierSection)
			.lines()
			.filter(|Line| Line.starts_with('\t') && Line.contains(": \""))
			.count(),

		Route::Tier.len()
	);

	assert_eq!(
		Text.split("export const ChannelRouteSwallow")
			.nth(1)
			.unwrap_or("")
			.lines()
			.filter(|Line| Line.trim() == "[")
			.count(),

		Route::Swallow.len()
	);
}

use std::path::PathBuf;

use super::super::super::Route;
