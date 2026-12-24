//! # LanguageFeature: the language-feature service interface
//!
//! ## Contract
//!
//! - Schema index: declares the `LanguageFeature` namespace and its child
//!   modules only.
//! - `MUST NOT` define items here; each child owns its trait, DTO or effect
//!   constructor and its refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child module owns its
//!   behaviour and errors.


/// language-feature registry trait and DTO module
pub mod Contract;

/// provider registration and unregistration effect constructors
pub mod Provider;

/// completion, hover, definition, reference and symbol effect constructors
pub mod Completion;

/// formatting, signature, lens, range, token and inlay-hint effect constructors
pub mod Format;

/// type/call hierarchy, linked-editing, on-type-formatting and highlight effect constructors
pub mod Hierarchy;

/// code-action, inline, mapped, paste and drop edit effect constructors
pub mod Edit;

pub use Contract::{Registry, DTO};
pub use Provider::{RegisterProvider, UnregisterProvider};
pub use Completion::{ProvideCompletions, ProvideHover, ProvideDefinition, ProvideReferences, ProvideDocumentSymbols, ProvideWorkSpaceSymbols, ProvideRenameEdits};
pub use Format::{ProvideDocumentFormatting, ProvideSignatureHelp, ProvideCodeLenses, ProvideFoldingRanges, ProvideSelectionRanges, ProvideSemanticTokens, ProvideInlayHints};
pub use Hierarchy::{ProvideTypeHierarchy, ProvideCallHierarchy, ProvideLinkedEditingRanges, ProvideOnTypeFormatting, ProvideDocumentHighlights};
pub use Edit::{ProvideCodeActions, ProvideInlineEdits, ProvideMappedEdits, ProvidePasteEdits, ProvideDocumentOnDropEdits, PrepareDocumentPaste};
