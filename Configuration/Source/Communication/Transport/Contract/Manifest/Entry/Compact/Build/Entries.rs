//! # Transport::Manifest::Entry::Compact::Build::Entries: build the owned manifest entries from the compact borrowed rows

/// Build one owned manifest entry per compact row, in declaration order.
pub fn Fn(Rows:&[super::super::Entry::Struct]) -> Vec<Entry> {
	Rows.iter()
		.map(|Row| {
			Entry {
				ID:String::from(Row.ID),

				Kind:Row.Kind,

				Direction:Row.Direction,

				Wire:Row.Wire,

				Shape:match Row.Shape {
					Some(Shape) => {
						ShapeRef::New(Shape.Name, Shape.SchemaID, Shape.Source)
					},

					None => ShapeRef::None(),
				},

				Proxy:Row
					.Proxy
					.map(|Proxy| ProxyRef::New(Proxy.ID, Proxy.Interface)),

				Handler:HandlerRef::New(
					Row.Handler.Wire,
					Row.Handler.Module,
					Row.Handler.Function,
				),

				EffectClaim:Row.EffectClaim.map(|Claim| {
					EffectClaimRef::New(Claim.Domain, Claim.Method)
				}),

				ChannelID:Row.ChannelID.map(|ID| ChannelID::New(ID)),

				Cancellation:Cancellation::None(),

				Priority:Row.Priority,

				Owner:Row.Owner,

				Transports:Row.Transports.to_vec(),
			}
		})
		.collect()
}

use crate::Transport::Manifest::Entry::{
	Cancellation,
	ChannelID,
	EffectClaimRef,
	Entry,
	HandlerRef,
	ProxyRef,
	ShapeRef,
};
