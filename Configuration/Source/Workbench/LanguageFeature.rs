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

/// type/call hierarchy, linked-editing, on-type-formatting and highlight effect
/// constructors
pub mod Hierarchy;

/// code-action, inline, mapped, paste and drop edit effect constructors
pub mod Edit;

pub use Contract::{DTO, Registry};

pub use Provider::{RegisterProvider, UnregisterProvider};

pub use Completion::{

	ProvideCompletions,

	ProvideDefinition,

	ProvideDocumentSymbols,

	ProvideHover,

	ProvideReferences,

	ProvideRenameEdits,

	ProvideWorkSpaceSymbols,
};

pub use Format::{

	ProvideCodeLenses,

	ProvideDocumentFormatting,

	ProvideFoldingRanges,

	ProvideInlayHints,

	ProvideSelectionRanges,

	ProvideSemanticTokens,

	ProvideSignatureHelp,
};

pub use Hierarchy::{

	ProvideCallHierarchy,

	ProvideDocumentHighlights,

	ProvideLinkedEditingRanges,

	ProvideOnTypeFormatting,

	ProvideTypeHierarchy,
};

pub use Edit::{

	PrepareDocumentPaste,

	ProvideCodeActions,

	ProvideDocumentOnDropEdits,

	ProvideInlineEdits,

	ProvideMappedEdits,

	ProvidePasteEdits,
};
