//! # LanguageFeature::Edit: code-action, inline, mapped, paste and drop edit effect constructors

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
