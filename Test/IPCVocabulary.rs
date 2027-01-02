//! # Common::Test::IPCVocabulary: dispatch vocabulary vs the channel registry
//!
//! ## Contract
//!
//! - `EveryVocabularyConstantThatNamesAChannelMatchesItsWire`: every
//!   `Store::Foundation::Contracts::Vocabulary::IPC` constant whose name (underscores
//!   removed, case-insensitive) matches a `Common::IPC::Channel::Enum` variant
//!   MUST hold that variant's `AsStr()` wire (mechanism: the `Constants::Const`
//!   table and the normalized-name lookup, with `Aliases::Const` for the one
//!   channel whose spellings differ).
//! - `MUST` keep the 434 shared wire strings identical in both files: the
//!   channel registry owns them and `Store::Foundation::Contracts::Vocabulary::IPC`
//!   mirrors them for Mountain and Rest dispatch (mechanism: the `Shared` count
//!   and equality against `Matched`).
//! - `MUST` keep `Store::Foundation::Contracts::Vocabulary::IPC` values unique and
//!   non-empty (mechanism: `BBTreeSet` over `Constants::Const`).
//!
//! ## Limits
//!
//! - `Store` sits below `Common`, so `Store::Foundation::Contracts::Vocabulary::IPC`
//!   cannot import `Channel`; `Channel.rs`'s `Variant => "wire"` rows are also
//!   read at source level by `Derive::Channel::Extract::Fn::Fn` and
//!   `Mountain::Lower::Protocol::Wire::Channel::Declared::Fn`, which require
//!   string literals. This test guards value parity; it does not remove the two
//!   declarations.
//! - `Constants::Const` is an explicit mirror of the
//!   `Store::Foundation::Contracts::Vocabulary::IPC` constants: a new constant is covered
//!   once listed here.
//!
//! Because: a channel wire declared once in `Channel.rs` and once in
//! `Vocabulary.rs` can drift silently; pinning every shared value makes the
//! duplicate spelling fail at test time instead of on the wire.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// Every `Store::Foundation::Contracts::Vocabulary::IPC` constant, as `(name, value)`.
#[path = "IPCVocabulary/Constants.rs"]
mod Constants;

/// Constants whose Rust name differs from the channel variant spelling while
/// naming the same channel wire.
#[path = "IPCVocabulary/Aliases.rs"]
mod Aliases;

/// A name with underscores removed and ASCII lowercased.
#[path = "IPCVocabulary/Normalize.rs"]
mod Normalize;

/// Every vocabulary constant that names a channel holds that channel's wire.
#[path = "IPCVocabulary/EveryVocabularyConstantThatNamesAChannelMatchesItsWire.rs"]
mod EveryVocabularyConstantThatNamesAChannelMatchesItsWire;

/// The vocabulary holds no empty or duplicate wire strings.
#[path = "IPCVocabulary/VocabularyConstantsAreUniqueAndNonEmpty.rs"]
mod VocabularyConstantsAreUniqueAndNonEmpty;
