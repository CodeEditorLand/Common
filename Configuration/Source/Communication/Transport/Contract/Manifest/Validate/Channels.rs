//! # Transport::Manifest::Validate::Channels: validate a collection of channels

/// Validate a collection of channels: each row, unique channel ids and unique
/// non-zero numeric channel ids.
pub fn Fn(Channels:&[Channel]) -> Result<(), String> {

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	let mut Numeric:BBTreeMap<u32, &str> = BBTreeMap::new();

	for Channel in Channels {
		Channel.Validate()?;

		if !Seen.insert(Channel.ID.AsStr()) {
			return Err(format!("duplicate channel id: {}", Channel.ID));
		}

		if Channel.NumericID != 0 {
			if let Some(Other) =
				Numeric.insert(Channel.NumericID, Channel.ID.AsStr())

			{
				return Err(format!(
					"duplicate numeric channel id {}: {} and {}",

					Channel.NumericID, Other, Channel.ID
				));
			}
		}
	}

	Ok(())
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Transport::Manifest::Entry::Channel;
