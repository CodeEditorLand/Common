//! # IPC::ChannelStub::Declared: Looks up the declared value for one stub method without executing it

/// Looks up the declared value for one stub method without executing it.
///
/// Returns the declared JSON value verbatim (including `{"__Stub":...}`
/// sentinels) or refuses with `Common::Enum::IPCError` when the channel has no
/// row or the row does not declare `Method`.
pub fn Fn(Channel:&str, Method:&str) -> Result<Value, Common::Enum> {

	let (_, Methods) = super::Table::Const
		.iter()
		.find(|(Name, _)| *Name == Channel)
		.ok_or_else(|| {
			Common::Enum::IPCError {
				Description:format!(
					"No stub row for channel '{Channel}'; unhandled-channel dispatch \
				 belongs to Wind's IPC/ChannelStub.ts and Mountain's IPC router"
				),
			}
		})?;

	let Parsed:Value =
		serde_json::from_str(Methods).map_err(Common::Enum::from)?;

	Parsed.get(Method).cloned().ok_or_else(|| {
		Common::Enum::IPCError {
			Description:format!(
				"Channel '{Channel}' declares no stub method '{Method}'; refusing \
			 rather than answering silently"
			),
		}
	})
}

use serde_json::Value;

use crate::Error::Common;
