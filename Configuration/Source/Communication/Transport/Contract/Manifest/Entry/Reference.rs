//! # Transport::Manifest::Entry::Reference: reference structs used by manifest rows

/// A reference to the payload shape of a manifest row.
pub mod ShapeRef;

/// A reference to one extension-host RPC proxy.
pub mod ProxyRef;

/// A reference to one handler row.
pub mod HandlerRef;

/// A reference to one effect claim.
pub mod EffectClaimRef;

/// A channel identifier.
pub mod ChannelId;
