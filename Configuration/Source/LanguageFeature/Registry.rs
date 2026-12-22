//! # LanguageFeature::Registry: the language-feature provider registry contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync`: the single capability for
//!   registering, unregistering and invoking every language-feature provider.
//! - `ProvideDocumentColors`, `ProvideTypeDefinition`, `ProvideImplementation`,
//!   `ProvideDeclaration`, `ProvideDocumentRangeSemanticTokens`,
//!   `ProvideEvaluatableExpression` and `ProvideInlineValues` are provided
//!   methods defaulting to `Ok(None)` so an implementation that does not wire a
//!   provider family still satisfies the contract; an implementation that
//!   supports the family overrides the method.
//! - `RegisterProvider(...) -> Result<u32, Common::Enum>`: registers one
//!   provider and returns its unique handle; `UnregisterProvider(Handle) ->
//!   Result<(), Common::Enum>` removes that registration.
//! - `MUST` make every operation fallible: registration, invocation and lookup
//!   return `Result<_, Common::Enum>` so a provider that cannot answer surfaces
//!   its error rather than an empty result (mechanism: `Result`).
//! - Refuses a failed registration, invocation or lookup: the provider's
//!   `Common::Enum` is propagated (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not choose which provider answers a request, cache results or own
//!   registration state: the implementation holds the handles and dispatches.
//! - Nothing at this level: abstract trait only; implementations own the
//!   provider map and its error text.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use super::DTO::{
	CompletionContext,
	CompletionList,
	HoverResult,
	Location,
	Position,
	ProviderType,
	TextEdit,
};
use crate::{Environment, Error::Common};

/// An abstract service contract for an environment component that can
/// register, unregister, and invoke all types of language feature providers
/// (e.g., for completions, hovers, definitions).
/// By consolidating all features into a single registry, we avoid the need for
/// dozens of separate provider traits, simplifying the overall architecture.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	// --- Provider Management ---

	/// Registers a new language feature provider.
	///
	/// # Parameters
	/// * `SideCarIdentifier`: The ID of the sidecar hosting the provider.
	/// * `ProviderType`: The type of feature this provider implements.
	/// * `SelectorDTO`: The document selector that determines which documents
	///   this provider applies to.
	/// * `ExtensionIdentifierDTO`: The ID of the extension contributing the
	///   provider.
	/// * `OptionsDTO`: Optional, feature-specific options.
	///
	/// # Returns
	/// A `Result` containing a unique handle (u32) for the new registration.
	async fn RegisterProvider(
		&self,

		SideCarIdentifier:String,

		ProviderTypeValue:ProviderType::Enum,

		SelectorDTO:Value,

		ExtensionIdentifierDTO:Value,

		OptionsDTO:Option<Value /* ProviderOptionsDTO */>,
	) -> Result<u32, Common::Enum>;

	/// Unregisters a previously registered provider.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the provider registration to remove.
	async fn UnregisterProvider(&self, Handle:u32) -> Result<(), Common::Enum>;

	// --- Invocation Methods ---

	/// Provides code actions for a document range or selection.
	async fn ProvideCodeActions(
		&self,

		DocumentURI:Url,

		// Range DTO
		RangeOrSelectionDTO:Value,

		// CodeActionContextDTO
		ContextDTO:Value,
	) -> Result<Option<Value /* CodeActionListDTO */>, Common::Enum>;

	/// Provides code lenses for the given document.
	async fn ProvideCodeLenses(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value /* CodeLensListDTO */>, Common::Enum>;

	/// Provides completion items at the given position.
	async fn ProvideCompletions(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,

		ContextDTO:CompletionContext::Struct,

		CancellationTokenValue:Option<Value>,
	) -> Result<Option<CompletionList::Struct>, Common::Enum>;

	/// Provides go-to-definition locations at the given position.
	async fn ProvideDefinition(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum>;

	/// Provides type-definition locations at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// type-definition provider.
	async fn ProvideTypeDefinition(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
		let _ = (DocumentURI, PositionDTO);

		Ok(None)
	}

	/// Provides implementation locations at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire an
	/// implementation provider.
	async fn ProvideImplementation(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
		let _ = (DocumentURI, PositionDTO);

		Ok(None)
	}

	/// Provides declaration locations at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// declaration provider.
	async fn ProvideDeclaration(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
		let _ = (DocumentURI, PositionDTO);

		Ok(None)
	}

	/// Provides whole-document formatting edits.
	async fn ProvideDocumentFormattingEdits(
		&self,

		DocumentURI:Url,

		// FormattingOptions DTO
		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum>;

	/// Provides document highlights for the symbol at the given position.
	async fn ProvideDocumentHighlights(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Value /* Vec<DocumentHighlightDTO> */>, Common::Enum>;

	/// Provides document links for the given document.
	async fn ProvideDocumentLinks(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value /* LinksListDTO */>, Common::Enum>;

	/// Provides color information for the given document.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a color
	/// provider.
	async fn ProvideDocumentColors(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value /* Vec<ColorInformationDTO> */>, Common::Enum>
	{
		let _ = DocumentURI;

		Ok(None)
	}

	/// Provides formatting edits for a range of a document.
	async fn ProvideDocumentRangeFormattingEdits(
		&self,

		DocumentURI:Url,

		// Range DTO
		RangeDTO:Value,

		// FormattingOptions DTO
		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum>;

	/// Provides hover information at the given position.
	async fn ProvideHover(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<HoverResult::Struct>, Common::Enum>;

	/// Provides reference locations for the symbol at the given position.
	async fn ProvideReferences(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,

		// ReferenceContext DTO
		ContextDTO:Value,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum>;

	/// Prepares a rename at the given position.
	async fn PrepareRename(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Value>, Common::Enum>;

	/// Provides rename edits for a symbol at the given position.
	async fn ProvideRenameEdits(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,

		NewName:String,
	) -> Result<Option<Value /* WorkSpaceEditDTO */>, Common::Enum>;

	/// Provides document symbols (outline) for the given document.
	async fn ProvideDocumentSymbols(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value /* Vec<DocumentSymbolDTO> */>, Common::Enum>;

	/// Provides workspace symbols matching the given query.
	async fn ProvideWorkSpaceSymbols(
		&self,

		Query:String,
	) -> Result<Option<Value /* Vec<WorkSpaceSymbolDTO> */>, Common::Enum>;

	/// Provides signature help at the given position.
	async fn ProvideSignatureHelp(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value /* SignatureHelpDTO */>, Common::Enum>;

	/// Provides folding ranges for the given document.
	async fn ProvideFoldingRanges(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value /* Vec<FoldingRangeDTO> */>, Common::Enum>;

	/// Provides selection ranges at the given positions.
	async fn ProvideSelectionRanges(
		&self,

		DocumentURI:Url,

		Positions:Vec<Position::Struct>,
	) -> Result<Option<Value /* Vec<SelectionRangeDTO> */>, Common::Enum>;

	/// Provides semantic tokens for the full document.
	async fn ProvideSemanticTokensFull(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value /* SemanticTokensDTO */>, Common::Enum>;

	/// Provides semantic tokens for a document range.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// range-semantic-tokens provider.
	async fn ProvideDocumentRangeSemanticTokens(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,
	) -> Result<Option<Value /* SemanticTokensDTO */>, Common::Enum> {
		let _ = (DocumentURI, RangeDTO);

		Ok(None)
	}

	/// Provides the evaluatable expression at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire an
	/// evaluatable-expression provider.
	async fn ProvideEvaluatableExpression(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Value /* EvaluatableExpressionDTO */>, Common::Enum>
	{
		let _ = (DocumentURI, PositionDTO);

		Ok(None)
	}

	/// Provides inline values for the given viewport range and context.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire an
	/// inline-values provider.
	async fn ProvideInlineValues(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value /* Vec<InlineValueDTO> */>, Common::Enum> {
		let _ = (DocumentURI, RangeDTO, ContextDTO);

		Ok(None)
	}

	/// Provides inlay hints within the given range.
	async fn ProvideInlayHints(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,
	) -> Result<Option<Value /* Vec<InlayHintDTO> */>, Common::Enum>;

	/// Provides type hierarchy supertypes for the given item.
	async fn ProvideTypeHierarchySupertypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value /* Vec<TypeHierarchyItemDTO> */>, Common::Enum>;

	/// Prepares a call hierarchy session at the given position.
	/// Returns the root items as `Vec<CallHierarchyItemDTO>` (inside a
	/// `Value`), or `None` if the provider has no hierarchy at that location.
	/// This is the entry point call; callers must issue it before requesting
	/// incoming or outgoing calls.
	async fn PrepareCallHierarchy(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Value /* Vec<CallHierarchyItemDTO> */>, Common::Enum>;

	/// Prepares a type hierarchy session at the given position.
	/// Returns the root items as `Vec<TypeHierarchyItemDTO>` (inside a
	/// `Value`), or `None`.
	async fn PrepareTypeHierarchy(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Value /* Vec<TypeHierarchyItemDTO> */>, Common::Enum>;

	/// Provides type hierarchy subtypes for the given item.
	async fn ProvideTypeHierarchySubtypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value /* Vec<TypeHierarchyItemDTO> */>, Common::Enum>;

	/// Provides call hierarchy incoming calls for the given item.
	async fn ProvideCallHierarchyIncomingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value /* Vec<CallHierarchyCallDTO> */>, Common::Enum>;

	/// Provides call hierarchy outgoing calls for the given item.
	async fn ProvideCallHierarchyOutgoingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value /* Vec<CallHierarchyCallDTO> */>, Common::Enum>;

	/// Provides linked editing ranges at the given position.
	async fn ProvideLinkedEditingRanges(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,
	) -> Result<Option<Value /* LinkedEditingRangesDTO */>, Common::Enum>;

	/// Provides file decoration (badge, tooltip, colour) for a resource URI.
	/// Called by the file explorer / SCM tree when rendering resource state.
	async fn ProvideFileDecoration(
		&self,

		ResourceURI:Url,
	) -> Result<Option<Value>, Common::Enum>;

	/// Provides inline completion items (ghost text) consumed by extensions
	/// such as GitHub Copilot, Roo Code, and Continue.
	async fn ProvideInlineCompletionItems(
		&self,

		DocumentURI:Url,

		PositionDTO_:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Common::Enum>;

	/// Provides on-type formatting edits.
	async fn ProvideOnTypeFormattingEdits(
		&self,

		DocumentURI:Url,

		PositionDTO:Position::Struct,

		Character:String,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum>;
}
