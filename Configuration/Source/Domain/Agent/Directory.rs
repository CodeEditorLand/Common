//! # Common::Agent::Directory: Land's policy for the prompt and agent paths
//!
//! ## Contract
//!
//! - `Type::Rule::TypeRuleRow`: one safeguard row: `Family` (the upstream
//!   declaring array, e.g. `DEFAULT_AGENT_SOURCE_FOLDERS`), `Source` (the
//!   upstream `PromptFileSource` member, e.g. `ClaudePersonal`), `Create`
//!   (Mountain ensures the directory exists at startup) and `Toggle` (the
//!   environment variable that switches creation off).
//! - `Type::Extra::TypeExtra`: one path Land adds beside the upstream fact
//!   rows: `Path` (the home-relative path) and `Toggle`.
//! - `Table::Rules::Const` and `Table::Extras::Const`: the only hand-authored
//!   rows in the family; the upstream paths themselves come from Rest's
//!   `promptLocations` fact (derived from `promptFileLocations.ts`), never from
//!   this file.
//! - `Policy::Enabled::Fn(Toggle) -> bool`: `false` when the named variable is
//!   `0`, `false`, `off` or `no` (case-insensitive); `true` when it is absent
//!   or any other value.
//! - `Policy::Create::Fn(Family, Source) -> (bool, &'static str)`: the matching
//!   rule's `Create` and `Toggle`, or `(false, "")` when no rule names the
//!   pair.
//! - `MUST NOT` name an upstream path in this file (mechanism: only policy
//!   rows; the paths live in the fact).
//!
//! ## Limits
//!
//! - Does not read the environment when `Toggle` is empty.
//! - Does not decide whether a row is benign: every prompt and agent path Rest
//!   infers is benign by construction.
//!
//! Because: the paths are upstream knowledge Rest infers at build time; what
//! Land does with them (create at startup, switch off) is the only thing this
//! file declares.

/// prompt and agent path record types
pub mod Type;

/// family and toggle environment-variable names
pub mod Toggle;

/// the hand-authored safeguard rules and extra rows
pub mod Table;

/// toggle evaluation and rule lookup
pub mod Policy;

#[cfg(test)]
mod tests;
