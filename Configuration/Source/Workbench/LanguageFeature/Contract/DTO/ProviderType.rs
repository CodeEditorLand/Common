//! # LanguageFeature::DTO::ProviderType: language-feature provider identifiers
//!
//! ## Contract
//!
//! - `DTOProviderType`: provider-type identifier with fixed `#[repr(u8)]`
//!   discriminants from `Completion = 0` to `StructuralDiff = 54`.
//! - `MUST NOT` renumber a variant: Cocoon and Mountain both read the
//!   discriminants as a wire contract.
//! - `MUST` serialize `URIHandler` as `"UriHandler"` and `ExternalURIOpener` as
//!   `"ExternalUriOpener"` (mechanism: serde `rename`).
//! - Refuses an unknown discriminant (mechanism: serde enum deserialization).
//!
//! ## Limits
//!
//! - Nothing at this level: the registry owns provider-type matching; `Display`
//!   prints the Rust variant name, not the wire name.

/// An enum that provides a unique identifier for each type of language feature.
/// This is used to register and query for specific provider implementations.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DTOProviderType {
	/// Provider for completion items.
	Completion = 0,

	/// Provider for hover information.
	Hover = 1,

	/// Provider for signature help.
	SignatureHelp = 2,

	/// Provider for go-to-definition locations.
	Definition = 3,

	/// Provider for type-definition locations.
	TypeDefinition = 4,

	/// Provider for implementation locations.
	Implementation = 5,

	/// Provider for reference locations.
	References = 6,

	/// Provider for document highlights.
	DocumentHighlight = 7,

	/// Provider for document symbols.
	DocumentSymbol = 8,

	/// Provider for workspace symbols.
	WorkspaceSymbol = 9,

	/// Provider for code actions.
	CodeAction = 10,

	/// Provider for code lenses.
	CodeLens = 11,

	/// Provider for whole-document formatting.
	DocumentFormatting = 12,

	/// Provider for range formatting.
	DocumentRangeFormatting = 13,

	/// Provider for on-type formatting.
	OnTypeFormatting = 14,

	/// Provider for rename edits.
	Rename = 15,

	/// Provider for document links.
	DocumentLink = 16,

	/// Provider for color information.
	Color = 17,

	/// Provider for folding ranges.
	FoldingRange = 18,

	/// Provider for declaration locations.
	Declaration = 19,

	/// Provider for selection ranges.
	SelectionRange = 20,

	/// Provider for inlay hints.
	InlayHint = 21,

	/// Provider for call hierarchy.
	CallHierarchy = 22,

	/// Provider for semantic tokens.
	SemanticTokens = 23,

	/// Provider for linked editing ranges.
	LinkedEditingRange = 24,

	/// Provider for type hierarchy.
	TypeHierarchy = 25,

	/// Provider for evaluatable expressions.
	EvaluatableExpression = 26,

	/// Provider for inline values.
	InlineValues = 27,

	/// Provider for tasks.
	Task = 28,

	/// Provider for authentication.
	Authentication = 29,

	/// Provider for tree views.
	TreeView = 30,

	/// Provider for source control.
	SourceControl = 31,

	/// Provider for debug adapters.
	DebugAdapter = 32,

	/// Provider for debug configurations.
	DebugConfiguration = 33,

	/// Provider for text document content.
	TextDocumentContent = 34,

	/// Provider for the file system.
	FileSystem = 35,

	/// Provider for URI handling; serialized as `"UriHandler"`.
	#[serde(rename = "UriHandler")]
	URIHandler = 36,

	/// Provider for document paste edits.
	DocumentPasteEdit = 37,

	/// Provider for document drop edits.
	DocumentDropEdit = 38,

	/// Provider for notebook serialization.
	NotebookSerializer = 39,

	/// Provider for terminal profiles.
	TerminalProfile = 40,

	/// Provider for terminal links.
	TerminalLink = 41,

	/// Provider for inline completions.
	InlineCompletion = 42,

	/// Provider for file decorations.
	FileDecoration = 43,

	/// Provider for external URI opening; serialized as `"ExternalUriOpener"`.
	#[serde(rename = "ExternalUriOpener")]
	ExternalURIOpener = 44,

	/// Provider for inline edits.
	InlineEdit = 45,

	/// Provider for mapped edits.
	MappedEdits = 46,

	/// Provider for multi-document highlights.
	MultiDocumentHighlight = 47,

	/// Provider for notebook content.
	NotebookContent = 48,

	/// Provider for remote authority resolution.
	RemoteAuthorityResolver = 49,

	/// Provider for resource label formatting.
	ResourceLabelFormatter = 50,

	/// Provider for source-control resource groups.
	SCMResourceGroup = 51,

	/// Provider for semantic tokens limited to a document range.
	DocumentRangeSemanticTokens = 52,

	/// Provider for new symbol names.
	NewSymbolNames = 53,

	/// Provider for structural diffs.
	StructuralDiff = 54,
}

#[path = "ProviderType/ImplDisplay.rs"]
mod ImplDisplay;

/// Proves the numeric discriminants and the two wire renames stay pinned, and
/// that `Display` prints the Rust name rather than the wire name.
#[cfg(test)]
mod Test {
	/// The discriminants are an owned wire contract: Cocoon and Mountain both
	/// read them, so a renumbering would silently route a callback to the wrong
	/// provider kind.
	#[test]
	fn DiscriminantsAreTheDeclaredNumbers() {
		assert_eq!(DTOProviderType::Completion as u8, 0);

		assert_eq!(DTOProviderType::Hover as u8, 1);

		assert_eq!(DTOProviderType::URIHandler as u8, 36);

		assert_eq!(DTOProviderType::ExternalURIOpener as u8, 44);

		assert_eq!(DTOProviderType::SCMResourceGroup as u8, 51);

		assert_eq!(DTOProviderType::DocumentRangeSemanticTokens as u8, 52);

		assert_eq!(DTOProviderType::NewSymbolNames as u8, 53);

		assert_eq!(DTOProviderType::StructuralDiff as u8, 54);
	}

	/// Two variants rename on the wire because the upstream spelling differs
	/// from the Rust identifier. The rename is part of the contract.
	#[test]
	fn WireNamesPreserveTheTwoRenames() {
		assert_eq!(
			serde_json::to_string(&DTOProviderType::URIHandler)
				.expect("serialise"),
			"\"UriHandler\""
		);

		assert_eq!(
			serde_json::to_string(&DTOProviderType::ExternalURIOpener)
				.expect("serialise"),
			"\"ExternalUriOpener\""
		);

		assert_eq!(
			serde_json::to_string(&DTOProviderType::Hover).expect("serialise"),
			"\"Hover\""
		);
	}

	/// `Display` is the Rust spelling, not the wire name. A caller that needs
	/// the wire name serialises; a caller that needs a diagnostic prints.
	#[test]
	fn DisplayIsNotTheWireName() {
		assert_eq!(format!("{}", DTOProviderType::URIHandler), "URIHandler");

		assert_eq!(
			format!("{}", DTOProviderType::ExternalURIOpener),
			"ExternalURIOpener"
		);
	}

	use super::DTOProviderType;
}

use std::fmt;

use serde::{Deserialize, Serialize};
