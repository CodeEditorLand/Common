//! # IPC::Channel::Route::Predicate: prefixes served by a starts_with predicate

/// Prefixes served by a `starts_with("prefix:")` predicate
/// (`DispatchMatch.rs`) rather than a literal wire in the registry.
pub const Const: &[&str] = &["extensionHostStarter", "localPty"];
