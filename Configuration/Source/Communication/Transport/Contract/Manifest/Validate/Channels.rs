//! # Transport::Manifest::Validate::Channels: validate a collection of channels

/// Validate a collection of channels: each row, unique channel ids and unique
/// non-zero numeric channel ids.
pub fn Fn(Channels:&[Channel]) -> Result<(), String> {

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	let mut Numeric:BBTreeMap<u32, &str> = BBTreeMap::new();

	for Channel in Channels {
		Channel.Validate()?;

		if Channel.NoticeID.as_str() != Channel.Body.ID.AsStr() {
			return Err(format!(
				"channel {}: NoticeID differs from Body.ID {}",

				Channel.NoticeID, Channel.Body.ID
			));
		}

		if !Seen.insert(Channel.NoticeID.as_str()) {
			return Err(format!("duplicate channel id: {}", Channel.NoticeID));
		}

		if Channel.Body.NumericID != 0 {
			if let Some(Other) =
				Numeric.insert(Channel.Body.NumericID, Channel.NoticeID.as_str())

			{
				return Err(format!(
					"duplicate numeric channel id {}: {} and {}",

					Channel.Body.NumericID, Other, Channel.NoticeID
				));
			}
		}
	}

	Ok(())
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Transport::Manifest::Entry::Channel;
