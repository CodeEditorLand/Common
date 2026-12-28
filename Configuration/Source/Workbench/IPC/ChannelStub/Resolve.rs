//! # IPC::ChannelStub::Resolve: Refuses to execute a stub method, naming the lane-owned Elements that own

/// Refuses to execute a stub method, naming the lane-owned Elements that own
/// the behaviour.
///
/// `Table::Const` rows are inert workbench stubs: Common cannot dispatch them.
/// Hydration belongs to Wind's `IPC/ChannelStub.ts` and real handlers belong
/// to Mountain's IPC router. A listed row returns
/// `Common::Enum::NotImplemented`; an unlisted channel or method returns
/// `Common::Enum::IPCError` from `Declared::Fn`.
pub fn Fn(Channel:&str, Method:&str) -> Result<Value, Common::Enum> {

	super::Declared::Fn(Channel, Method)?;

	Err(Common::Enum::NotImplemented {
		FeatureName:format!(
			"IPC channel '{Channel}' method '{Method}' (inert workbench stub; \
			 hydration is owned by Wind's IPC/ChannelStub.ts and real handlers \
			 are owned by Mountain's IPC router)"
		),
	})
}

use serde_json::Value;

use crate::Error::Common;
