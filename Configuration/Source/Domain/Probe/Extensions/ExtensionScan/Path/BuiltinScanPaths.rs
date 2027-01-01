//! # Probe::ExtensionScan::Path::BuiltinScanPaths: Ordered built-in executable-relative scan paths

/// Ordered built-in executable-relative scan paths.
pub const Const:&[&str] = &[
	super::ExecutableStaticExtensionsPath::Const,

	super::ExecutableStaticApplicationPath::Const,

	super::StaticApplicationPath::Const,

	super::StaticExtensionsPath::Const,

	super::ResourcesPath::Const,

	super::ResourcesAppPath::Const,

	super::ExtensionsDirectoryName::Const,

	super::SkyTargetPath::Const,

	super::DependencyPath::Const,
];

#[cfg(test)]
#[path = "BuiltinScanPaths/Test.rs"]
mod Test;
