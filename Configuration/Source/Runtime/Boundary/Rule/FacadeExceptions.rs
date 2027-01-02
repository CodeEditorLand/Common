//! # Common::Boundary::Rule::FacadeExceptions: legitimate cross-crate re-exports

/// Legitimate cross-crate re-exports as `(root-relative file, external root)`.
///
/// Only these explicit pairs are allowed; every other cross-plane `pub use`
/// stays a facade violation.
pub const Const: [(&str, &str); 12] = [
	("DecisionPolicy/Source/Policy.rs", "Hosted"),
	("Configuration/Source/Derivation/Catalog.rs", "Generator"),
	("Configuration/Source/Derivation/SourceInventory/File_Facts.rs", "Store"),
	("Configuration/Source/Derivation/SourceInventory/Query.rs", "Store"),
	("Configuration/Source/Fact/Scan/Cache/Store.rs", "Store"),
	("Configuration/Source/Format/Rule/Blank.rs", "Style"),
	("Configuration/Source/Format/Rule/Keys.rs", "Style"),
	("Configuration/Source/Knowledge.rs", "Store"),
	("Configuration/Source/RunTime/Execute/ReactorLanes/Capacity.rs", "Hosted"),
	("Configuration/Source/RunTime/Execute/ReactorLanes/Handle.rs", "Hosted"),
	("Configuration/Source/Validate/Check/Acronym_Naming.rs", "Store"),
	("FeatureCore/Source/Model.rs", "Common"),
];
