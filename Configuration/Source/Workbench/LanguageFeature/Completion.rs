//! # LanguageFeature::Completion: completion, hover, definition, reference and symbol effect constructors

// Feature Invocation
/// Effect constructor for providing code completions.
pub mod ProvideCompletions;

/// Effect constructor for providing hover information.
pub mod ProvideHover;

/// Effect constructor for providing go-to-definition results.
pub mod ProvideDefinition;

/// Effect constructor for providing reference locations.
pub mod ProvideReferences;

/// Effect constructor for providing document symbols.
pub mod ProvideDocumentSymbols;

/// Effect constructor for providing workspace symbols.
pub mod ProvideWorkSpaceSymbols;

/// Effect constructor for providing rename edits.
pub mod ProvideRenameEdits;
