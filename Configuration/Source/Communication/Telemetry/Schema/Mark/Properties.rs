//! # Telemetry::Schema::Mark::Properties: optional detail property table for a browser mark id

/// Optional detail property table for a browser mark id.
pub fn Fn(ID: &str) -> &'static [Property] {
	if ID == "land:browserproxy:proxy:probe" {
		super::ProbeProperties::Const
	} else {
		&[]
	}
}

use super::super::Row::Property::Struct as Property;
