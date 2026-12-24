//! # IPC::Channel::Test::Mirror: TypeScript mirror parity tests

/// The Rust channel table matches its TS mirror.
#[path = "Mirror/RustAndTypeScriptTablesAgree.rs"]
mod RustAndTypeScriptTablesAgree;

/// A swapped mapping keeps set equality and must still fail.
#[path = "Mirror/WitnessDetectsASwappedMapping.rs"]
mod WitnessDetectsASwappedMapping;

/// A declared alias is honoured, an undeclared one is drift.
#[path = "Mirror/WitnessHonoursADeclaredAlias.rs"]
mod WitnessHonoursADeclaredAlias;

/// A duplicate property is a mismatch.
#[path = "Mirror/WitnessDetectsADuplicate.rs"]
mod WitnessDetectsADuplicate;

/// A mirror that was never read is NotEvaluated.
#[path = "Mirror/WitnessReportsAbsenceAsNotEvaluated.rs"]
mod WitnessReportsAbsenceAsNotEvaluated;

/// A comment is not a channel.
#[path = "Mirror/ScraperIgnoresCommentedOutChannels.rs"]
mod ScraperIgnoresCommentedOutChannels;

/// Every Mountain dispatch wire is registered.
#[path = "Mirror/EveryMountainDispatchWireIsInTheRegistry.rs"]
mod EveryMountainDispatchWireIsInTheRegistry;
