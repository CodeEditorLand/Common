//! # Telemetry::Schema::Render::Packed: packed event and property columns shared by both generated projections

/// Packed event and property columns shared by both generated projections.
pub(super) struct Struct {
	pub(super) Pool: Vec<String>,

	pub(super) Event_ID: Vec<u16>,

	pub(super) Event_Variant: Vec<u16>,

	pub(super) Event_Kind: Vec<u16>,

	pub(super) Event_Severity: Vec<u16>,

	pub(super) Event_Privacy: Vec<u16>,

	pub(super) Event_OTel: Vec<u16>,

	pub(super) Event_OneDS: Vec<u16>,

	pub(super) Event_Prop_Start: Vec<u16>,

	pub(super) Prop_Key: Vec<u16>,

	pub(super) Prop_Type: Vec<u16>,

	pub(super) Prop_Required: Vec<u16>,

	pub(super) Prop_Privacy: Vec<u16>,

	pub(super) Prop_OTel: Vec<u16>,

	pub(super) Prop_OneDS: Vec<u16>,

	pub(super) Event_Count: usize,

	pub(super) Property_Count: usize,
}
