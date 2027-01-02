//! # Telemetry::Schema::Mark::ProbeProperties: detail property table for the browser probe mark

/// Detail property table for the one browser mark that carries
/// `detail.available`.
pub const Const: &[Property] =
	&[Flag::Fn("available", false, Privacy::Operational, "available")];

use super::super::Construct::Flag;
use super::super::Row::Property::Struct as Property;
use super::super::Vocabulary::Privacy::Enum as Privacy;
