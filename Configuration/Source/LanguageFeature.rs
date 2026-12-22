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

// --- Trait Definition ---
/// Trait for registering and unregistering language feature providers.
pub mod Registry;

// --- Data Transfer Objects ---
/// DTOs for language feature APIs.
pub mod DTO;

// --- Effect Constructors ---

// Provider Management
/// Effect constructor for registering a language feature provider.
pub mod RegisterProvider;

/// Effect constructor for unregistering a language feature provider.
pub mod UnregisterProvider;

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

/// Effect constructor for providing document formatting.
pub mod ProvideDocumentFormatting;

/// Effect constructor for providing signature help.
pub mod ProvideSignatureHelp;

/// Effect constructor for providing code lens results.
pub mod ProvideCodeLenses;

/// Effect constructor for providing folding ranges.
pub mod ProvideFoldingRanges;

/// Effect constructor for providing selection ranges.
pub mod ProvideSelectionRanges;

/// Effect constructor for providing semantic tokens.
pub mod ProvideSemanticTokens;

/// Effect constructor for providing inlay hints.
pub mod ProvideInlayHints;

/// Effect constructor for providing type hierarchy.
pub mod ProvideTypeHierarchy;

/// Effect constructor for providing call hierarchy.
pub mod ProvideCallHierarchy;

/// Effect constructor for providing linked editing ranges.
pub mod ProvideLinkedEditingRanges;

/// Effect constructor for providing on-type formatting.
pub mod ProvideOnTypeFormatting;

/// Effect constructor for providing document highlights.
pub mod ProvideDocumentHighlights;

/// Effect constructor for providing code actions.
pub mod ProvideCodeActions;

/// Effect constructor for providing inline edits.
pub mod ProvideInlineEdits;

/// Effect constructor for providing mapped edits.
pub mod ProvideMappedEdits;

/// Effect constructor for providing paste edits.
pub mod ProvidePasteEdits;

/// Effect constructor for providing document drop edits.
pub mod ProvideDocumentOnDropEdits;

/// Effect constructor for preparing a document paste.
pub mod PrepareDocumentPaste;
