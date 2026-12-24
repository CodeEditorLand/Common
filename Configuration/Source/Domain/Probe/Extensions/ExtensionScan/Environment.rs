//! # Probe::ExtensionScan::Environment: extension-scanner environment keys and enabled values

/// Environment key enabling test-only extensions.
pub mod TestEnvKey;

/// Environment key skipping all built-in scan paths.
pub mod SkipEnvKey;

/// Environment key overriding the built-in scan paths with one directory.
pub mod ShipEnvKey;

/// Environment key overriding the user-scope extensions root.
pub mod LodgeEnvKey;

/// Environment key adding platform-separated extra scan paths.
pub mod ExtendEnvKey;

/// Environment key adding a development extensions path.
pub mod ProbeEnvKey;

/// Values of a switch environment key that mean enabled.
pub mod EnabledValues;
