//! # Workspace::DTO::Match::DeGlobList: Deserialises a glob list sent as either one string or an array of strings

/// Deserialises a glob list sent as either one string or an array of strings.
///
/// Returns `None` when the field is absent, null, empty, or an empty array;
/// non-string array entries are dropped.
pub(super) fn Fn<'de, D>(
	Deserializer:D,
) -> Result<Option<Vec<String>>, D::Error>
where
	D: serde::Deserializer<'de>, {

	use serde::de::Error as _;

	match Option::<Value>::deserialize(Deserializer)? {
		None | Some(Value::Null) => Ok(None),

		Some(Value::String(Text)) if !Text.is_empty() => Ok(Some(vec![Text])),

		Some(Value::String(_)) => Ok(None),

		Some(Value::Array(Entries)) => {
			let Globs = Entries
				.into_iter()
				.filter_map(|Entry| Entry.as_str().map(str::to_owned))
				.filter(|Glob| !Glob.is_empty())
				.collect::<Vec<_>>();

			Ok(if Globs.is_empty() { None } else { Some(Globs) })
		},

		Some(Other) => {
			Err(D::Error::custom(format!(
				"expected string or string[]; got {}",

				Other
			)))
		},
	}
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
