//! # IPC::Channel::Test::Mirror: TypeScript mirror parity tests

/// The Rust channel table matches its TS mirror.
mod RustAndTypeScriptTablesAgree;

/// A swapped mapping keeps set equality and must still fail.
mod WitnessDetectsASwappedMapping;

/// A declared alias is honoured, an undeclared one is drift.
mod WitnessHonoursADeclaredAlias;

/// A duplicate property is a mismatch.
mod WitnessDetectsADuplicate;

/// A mirror that was never read is NotEvaluated.
mod WitnessReportsAbsenceAsNotEvaluated;

/// A comment is not a channel.
mod ScraperIgnoresCommentedOutChannels;

/// Every Mountain dispatch wire is registered.
mod EveryMountainDispatchWireIsInTheRegistry;
