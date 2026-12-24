//! # LanguageFeature::Format: formatting, signature, lens, range, token and inlay-hint effect constructors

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
