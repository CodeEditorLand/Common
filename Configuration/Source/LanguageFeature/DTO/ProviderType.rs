//! # ProviderType DTO
//!
//! ## What this is
//!
//! The enum identifying each language feature provider type (completion=0
//! through the remaining VS Code provider kinds), used to register and query
//! providers.
//!
//! ## What it refuses
//!
//! - Nothing at this level: serde rejects unknown discriminants; the registry
//!   owns provider-type matching.

use std::fmt;

use serde::{Deserialize, Serialize};

/// An enum that provides a unique identifier for each type of language feature.
/// This is used to register and query for specific provider implementations.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
	Completion = 0,

	Hover = 1,

	SignatureHelp = 2,

	Definition = 3,

	TypeDefinition = 4,

	Implementation = 5,

	References = 6,

	DocumentHighlight = 7,

	DocumentSymbol = 8,

	WorkspaceSymbol = 9,

	CodeAction = 10,

	CodeLens = 11,

	DocumentFormatting = 12,

	DocumentRangeFormatting = 13,

	OnTypeFormatting = 14,

	Rename = 15,

	DocumentLink = 16,

	Color = 17,

	FoldingRange = 18,

	Declaration = 19,

	SelectionRange = 20,

	InlayHint = 21,

	CallHierarchy = 22,

	SemanticTokens = 23,

	LinkedEditingRange = 24,

	TypeHierarchy = 25,

	EvaluatableExpression = 26,

	InlineValues = 27,

	Task = 28,

	Authentication = 29,

	TreeView = 30,

	SourceControl = 31,

	DebugAdapter = 32,

	DebugConfiguration = 33,

	TextDocumentContent = 34,

	FileSystem = 35,

	#[serde(rename = "UriHandler")]
	URIHandler = 36,

	DocumentPasteEdit = 37,

	DocumentDropEdit = 38,

	NotebookSerializer = 39,

	TerminalProfile = 40,

	TerminalLink = 41,

	InlineCompletion = 42,

	FileDecoration = 43,

	#[serde(rename = "ExternalUriOpener")]
	ExternalURIOpener = 44,

	InlineEdit = 45,

	MappedEdits = 46,

	MultiDocumentHighlight = 47,

	NotebookContent = 48,

	RemoteAuthorityResolver = 49,

	ResourceLabelFormatter = 50,

	SCMResourceGroup = 51,
}

impl fmt::Display for Enum {
	fn fmt(&self, f:&mut fmt::Formatter) -> fmt::Result {
		write!(f, "{:?}", self)
	}
}

#[cfg(test)]
mod Test {

	use super::Enum;

	/// The discriminants are an owned wire contract: Cocoon and Mountain both
	/// read them, so a renumbering would silently route a callback to the wrong
	/// provider kind.
	#[test]
	fn DiscriminantsAreTheDeclaredNumbers() {
		assert_eq!(Enum::Completion as u8, 0);

		assert_eq!(Enum::Hover as u8, 1);

		assert_eq!(Enum::URIHandler as u8, 36);

		assert_eq!(Enum::ExternalURIOpener as u8, 44);

		assert_eq!(Enum::SCMResourceGroup as u8, 51);
	}

	/// Two variants rename on the wire because the upstream spelling differs
	/// from the Rust identifier. The rename is part of the contract.
	#[test]
	fn WireNamesPreserveTheTwoRenames() {
		assert_eq!(
			serde_json::to_string(&Enum::URIHandler).expect("serialise"),
			"\"UriHandler\""
		);

		assert_eq!(
			serde_json::to_string(&Enum::ExternalURIOpener).expect("serialise"),
			"\"ExternalUriOpener\""
		);

		assert_eq!(
			serde_json::to_string(&Enum::Hover).expect("serialise"),
			"\"Hover\""
		);
	}

	/// `Display` is the Rust spelling, not the wire name. A caller that needs
	/// the wire name serialises; a caller that needs a diagnostic prints.
	#[test]
	fn DisplayIsNotTheWireName() {
		assert_eq!(format!("{}", Enum::URIHandler), "URIHandler");

		assert_eq!(format!("{}", Enum::ExternalURIOpener), "ExternalURIOpener");
	}
}
