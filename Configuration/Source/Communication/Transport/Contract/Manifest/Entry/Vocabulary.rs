//! # Transport::Manifest::Entry::Vocabulary: the manifest row vocabulary enums

/// What a manifest row describes.
pub mod Kind;

/// Which way a manifest row flows between client and host.
pub mod Direction;

/// The concrete carrier a manifest row can use.
pub mod Wire;

/// The product plane that owns a manifest row.
pub mod Plane;

/// Where a shape reference is owned.
pub mod ShapeSource;

/// How a channel handles a slow consumer.
pub mod BackpressureMode;

/// What kind of channel a `Channel` row describes.
pub mod ChannelKind;
