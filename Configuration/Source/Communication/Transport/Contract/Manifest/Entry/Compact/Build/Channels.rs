//! # Transport::Manifest::Entry::Compact::Build::Channels: build the owned manifest channels from the compact borrowed rows

/// Build one owned manifest channel per compact row, in declaration order.
pub fn Fn(Rows:&[super::super::Channel::Struct]) -> Vec<Channel> {
	Rows.iter()
		.map(|Row| {
			Channel {
				ID:ChannelID::New(Row.ID),

				Wire:Row.Wire,

				NumericID:Row.NumericID,

				Kind:Row.Kind,

				Methods:Row
					.Methods
					.iter()
					.map(|Name| String::from(*Name))
					.collect(),

				Events:Row
					.Events
					.iter()
					.map(|Name| String::from(*Name))
					.collect(),

				Proxy:Row
					.Proxy
					.map(|Proxy| ProxyRef::New(Proxy.ID, Proxy.Interface)),

				Handler:Row.Handler.map(|Handler| {
					HandlerRef::New(
						Handler.Wire,
						Handler.Module,
						Handler.Function,
					)
				}),

				Cancellation:Cancellation::None(),

				Backpressure:Backpressure::None(),

				Reconnect:Reconnect::None(),
			}
		})
		.collect()
}

use crate::Transport::Manifest::Entry::{
	Backpressure,
	Cancellation,
	Channel,
	ChannelID,
	HandlerRef,
	ProxyRef,
	Reconnect,
};
