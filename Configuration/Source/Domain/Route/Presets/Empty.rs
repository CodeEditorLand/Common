//! # Route::Presets::Empty: empty const seed used by the derived views

/// Empty const seed used by the derived views.
pub(super) const Const: super::Row::Struct = super::Row::Struct {
	Name: "",
	Kind: super::Kind::Enum::Preset,
	Shell: "",
	Workbench: "",
	ExtensionHost: "",
	Transport: "",
	Compile: &[],
	Axes: super::super::Routes::Axes::Struct::None,
	Policy: super::super::Routes::PolicyKind::Enum::Disabled,
	Base: "",
	Representative: "",
};
