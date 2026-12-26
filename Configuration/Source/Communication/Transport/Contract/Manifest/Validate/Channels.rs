//! # Transport::Manifest::Validate::Channels: validate a collection of channels

/// Validate a collection of channels: each row, unique channel ids and unique
/// non-zero numeric channel ids.
pub fn Fn(Channels:&[Channel]) -> Result<(), String> {

	let mut Seen:HashSet<&str> = HashSet::new();

	let mut Numeric:HashMap<u32, &str> = HashMap::new();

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

use std::collections::{HashMap, HashSet};

use crate::Transport::Manifest::Entry::Channel;
