//! # IPC::Channel::Test::ScraperIgnoresCommentedOutChannels: a comment is not a channel

/// The scraper must not turn a comment into a channel. Proves the
/// comment-stripping step works on both comment forms and on a doc
/// comment that quotes a wire string in backticks.
#[test]
fn Fn() {

	let Wires = ScrapeTypeScriptWires(include_str!("../Commented.ts"));

	assert_eq!(
		Wires,

		vec!["live:channel".to_string()],

		"a comment contributed a phantom channel: {:?}",

		Wires
	);
}

use crate::IPC::TypeScriptRegistry::Scan::Wires::Fn as ScrapeTypeScriptWires;
