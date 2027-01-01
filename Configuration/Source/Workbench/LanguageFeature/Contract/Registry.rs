//! # LanguageFeature::Registry: the language-feature provider registry contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync`: the single
//!   capability for registering, unregistering and invoking every
//!   language-feature provider.
//! - `ProvideDocumentColors`, `ProvideTypeDefinition`, `ProvideImplementation`,
//!   `ProvideDeclaration`, `ProvideDocumentRangeSemanticTokens`,
//!   `ProvideEvaluatableExpression`, `ProvideInlineValues`,
//!   `ProvideDocumentRangesFormattingEdits`, `ProvideColorPresentations`,
//!   `ProvideMultiDocumentHighlights`, `ProvideNewSymbolNames`,
//!   `ProvideStructuralDiff`, `ProvideDocumentOnDropEdits`,
//!   `PrepareDocumentPaste` and `ProvidePasteEdits` are provided methods
//!   defaulting to `Ok(None)` so an implementation that does not wire a
//!   provider family still satisfies the contract; an implementation that
//!   supports the family overrides the method.
//! - `ProvideInlineEdits` and `ProvideMappedEdits` are provided methods
//!   defaulting to `Ok(None)`; `Match`, `ComputeFullSyntaxHighlighting`,
//!   `CreateLanguageStatusItem`, `UpdateLanguageStatusItem`,
//!   `DisposeLanguageStatusItem` and `GetLanguageStatusItems` default to honest
//!   empty/absent answers or `Common::Enum::NotImplemented`.
//! - `RegisterProvider(...) -> Result<u32, Common::Enum>`: registers one
//!   provider and returns its unique handle; `UnregisterProvider(Handle) ->
//!   Result<(), Common::Enum>` removes that registration.
//! - `GetLanguages`, `GetEncodedLanguageID`, `SetTextDocumentLanguage` and
//!   `SetLanguageConfiguration` are provided methods defaulting to an empty
//!   list or `Common::Enum::NotImplemented` so an implementation that does not
//!   wire the language registry still satisfies the contract.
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
//! - Does not deliver event payloads itself: `OnDidChangeLanguageStatus`,
//!   `OnDidChangeSyntaxHighlighting` and `OnDidChangeLanguages` record a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel and extension host proxies.

/// An abstract service contract for an environment component that can
/// register, unregister, and invoke all types of language feature providers
/// (e.g., for completions, hovers, definitions).
/// By consolidating all features into a single registry, we avoid the need for
/// dozens of separate provider traits, simplifying the overall architecture.
#[async_trait]
pub trait ContractRegistryTrait:
	Environment::RuntimeEnvironment + Send + Sync {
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

		SideCarIdentifier: String,

		ProviderTypeValue: ProviderType::DTOProviderType,

		SelectorDTO: Value,

		ExtensionIdentifierDTO: Value,

		OptionsDTO: Option<Value /* ProviderOptionsDTO */>,
	) -> Result<u32, Common::ErrorCommon>;

	/// Unregisters a previously registered provider.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the provider registration to remove.
	async fn UnregisterProvider(
		&self,

		Handle: u32,
	) -> Result<(), Common::ErrorCommon>;

	// --- Language registry ---

	/// Returns the known languages as opaque `LanguageDTO` values.
	///
	/// Defaults to an empty list when the implementation does not expose a
	/// language registry.
	async fn GetLanguages(&self) -> Result<Vec<Value>, Common::ErrorCommon> {
		Ok(Vec::new())
	}

	/// Returns the numeric language identifier encoded for `LanguageID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not encode language identifiers.
	async fn GetEncodedLanguageID(
		&self,

		LanguageID: String,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = LanguageID;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::GetEncodedLanguageID".to_string(),
		})
	}

	/// Changes the language identifier of the document at `DocumentURI`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire language changes.
	async fn SetTextDocumentLanguage(
		&self,

		DocumentURI: Url,

		LanguageID: String,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = (DocumentURI, LanguageID);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::SetTextDocumentLanguage".to_string(),
		})
	}

	/// Sets the language configuration for `LanguageID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire language configuration.
	async fn SetLanguageConfiguration(
		&self,

		LanguageID: String,

		Configuration: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (LanguageID, Configuration);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::SetLanguageConfiguration"
				.to_string(),
		})
	}

	// --- Invocation Methods ---

	/// Provides code actions for a document range or selection.
	async fn ProvideCodeActions(
		&self,

		DocumentURI: Url,

		// Range DTO
		RangeOrSelectionDTO: Value,

		// CodeActionContextDTO
		ContextDTO: Value,
	) -> Result<Option<Value /* CodeActionListDTO */>, Common::ErrorCommon>;

	/// Provides code lenses for the given document.
	async fn ProvideCodeLenses(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value /* CodeLensListDTO */>, Common::ErrorCommon>;

	/// Provides completion items at the given position.
	async fn ProvideCompletions(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,

		ContextDTO: CompletionContext::DTOCompletionContext,

		CancellationTokenValue: Option<Value>,
	) -> Result<Option<CompletionList::DTOCompletionList>, Common::ErrorCommon>;

	/// Provides go-to-definition locations at the given position.
	async fn ProvideDefinition(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Common::ErrorCommon>;

	/// Provides type-definition locations at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// type-definition provider.
	async fn ProvideTypeDefinition(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Common::ErrorCommon> {
		let _ = (DocumentURI, PositionDTO);

		Ok(None)
	}

	/// Provides implementation locations at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire an
	/// implementation provider.
	async fn ProvideImplementation(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Common::ErrorCommon> {
		let _ = (DocumentURI, PositionDTO);

		Ok(None)
	}

	/// Provides declaration locations at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// declaration provider.
	async fn ProvideDeclaration(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Common::ErrorCommon> {
		let _ = (DocumentURI, PositionDTO);

		Ok(None)
	}

	/// Provides whole-document formatting edits.
	async fn ProvideDocumentFormattingEdits(
		&self,

		DocumentURI: Url,

		// FormattingOptions DTO
		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Common::ErrorCommon>;

	/// Provides document highlights for the symbol at the given position.
	async fn ProvideDocumentHighlights(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<
		Option<Value /* Vec<DocumentHighlightDTO> */>,
		Common::ErrorCommon,
	>;

	/// Provides document links for the given document.
	async fn ProvideDocumentLinks(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value /* LinksListDTO */>, Common::ErrorCommon>;

	/// Provides color information for the given document.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a color
	/// provider.
	async fn ProvideDocumentColors(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value /* Vec<ColorInformationDTO> */>, Common::ErrorCommon>
	{
		let _ = DocumentURI;

		Ok(None)
	}

	/// Provides formatting edits for a range of a document.
	async fn ProvideDocumentRangeFormattingEdits(
		&self,

		DocumentURI: Url,

		// Range DTO
		RangeDTO: Value,

		// FormattingOptions DTO
		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Common::ErrorCommon>;

	/// Provides formatting edits for several ranges of a document in one
	/// call.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// multi-range formatting provider.
	async fn ProvideDocumentRangesFormattingEdits(
		&self,

		DocumentURI: Url,

		// Range DTOs
		RangesDTO: Value,

		// FormattingOptions DTO
		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Common::ErrorCommon> {
		let _ = (DocumentURI, RangesDTO, OptionsDTO);

		Ok(None)
	}

	/// Provides hover information at the given position.
	async fn ProvideHover(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<HoverResult::DTOHoverResult>, Common::ErrorCommon>;

	/// Provides reference locations for the symbol at the given position.
	async fn ProvideReferences(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,

		// ReferenceContext DTO
		ContextDTO: Value,
	) -> Result<Option<Vec<Location::DTOLocation>>, Common::ErrorCommon>;

	/// Prepares a rename at the given position.
	async fn PrepareRename(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<Value>, Common::ErrorCommon>;

	/// Provides rename edits for a symbol at the given position.
	async fn ProvideRenameEdits(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,

		NewName: String,
	) -> Result<Option<Value /* WorkSpaceEditDTO */>, Common::ErrorCommon>;

	/// Provides document symbols (outline) for the given document.
	async fn ProvideDocumentSymbols(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value /* Vec<DocumentSymbolDTO> */>, Common::ErrorCommon>;

	/// Provides workspace symbols matching the given query.
	async fn ProvideWorkSpaceSymbols(
		&self,

		Query: String,
	) -> Result<Option<Value /* Vec<WorkSpaceSymbolDTO> */>, Common::ErrorCommon>;

	/// Provides signature help at the given position.
	async fn ProvideSignatureHelp(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,

		ContextDTO: Value,
	) -> Result<Option<Value /* SignatureHelpDTO */>, Common::ErrorCommon>;

	/// Provides folding ranges for the given document.
	async fn ProvideFoldingRanges(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value /* Vec<FoldingRangeDTO> */>, Common::ErrorCommon>;

	/// Provides selection ranges at the given positions.
	async fn ProvideSelectionRanges(
		&self,

		DocumentURI: Url,

		Positions: Vec<Position::DTOPosition>,
	) -> Result<Option<Value /* Vec<SelectionRangeDTO> */>, Common::ErrorCommon>;

	/// Provides semantic tokens for the full document.
	async fn ProvideSemanticTokensFull(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value /* SemanticTokensDTO */>, Common::ErrorCommon>;

	/// Provides semantic tokens for a document range.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// range-semantic-tokens provider.
	async fn ProvideDocumentRangeSemanticTokens(
		&self,

		DocumentURI: Url,

		RangeDTO: Value,
	) -> Result<Option<Value /* SemanticTokensDTO */>, Common::ErrorCommon>
	{
		let _ = (DocumentURI, RangeDTO);

		Ok(None)
	}

	/// Provides the evaluatable expression at the given position.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire an
	/// evaluatable-expression provider.
	async fn ProvideEvaluatableExpression(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<Value /* EvaluatableExpressionDTO */>, Common::ErrorCommon>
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

		DocumentURI: Url,

		RangeDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value /* Vec<InlineValueDTO> */>, Common::ErrorCommon>
	{
		let _ = (DocumentURI, RangeDTO, ContextDTO);

		Ok(None)
	}

	/// Provides inlay hints within the given range.
	async fn ProvideInlayHints(
		&self,

		DocumentURI: Url,

		RangeDTO: Value,
	) -> Result<Option<Value /* Vec<InlayHintDTO> */>, Common::ErrorCommon>;

	/// Provides the color presentations for a color in a document.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a color
	/// provider.
	async fn ProvideColorPresentations(
		&self,

		DocumentURI: Url,

		// ColorInformation DTO
		ColorInfoDTO: Value,
	) -> Result<
		Option<Value /* Vec<ColorPresentationDTO> */>,
		Common::ErrorCommon,
	> {
		let _ = (DocumentURI, ColorInfoDTO);

		Ok(None)
	}

	/// Provides document highlights for the symbol at the given position
	/// across several documents.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// multi-document highlight provider.
	async fn ProvideMultiDocumentHighlights(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,

		// Other document URIs DTO
		OtherDocumentsDTO: Value,
	) -> Result<
		Option<Value /* Vec<MultiDocumentHighlightDTO> */>,
		Common::ErrorCommon,
	> {
		let _ = (DocumentURI, PositionDTO, OtherDocumentsDTO);

		Ok(None)
	}

	/// Provides candidate new symbol names for a range.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// new-symbol-names provider.
	async fn ProvideNewSymbolNames(
		&self,

		DocumentURI: Url,

		// Range DTO
		RangeDTO: Value,

		// NewSymbolNameTriggerKind DTO
		TriggerKindDTO: Value,
	) -> Result<Option<Value /* Vec<NewSymbolNameDTO> */>, Common::ErrorCommon>
	{
		let _ = (DocumentURI, RangeDTO, TriggerKindDTO);

		Ok(None)
	}

	/// Provides a structural diff between an original and a modified
	/// document.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// structural-diff provider.
	async fn ProvideStructuralDiff(
		&self,

		OriginalURI: Url,

		// Original document version DTO
		OriginalVersionDTO: Value,

		ModifiedURI: Url,

		// Modified document version DTO
		ModifiedVersionDTO: Value,

		// StructuralDiffContext DTO
		ContextDTO: Value,
	) -> Result<Option<Value /* StructuralDiffDTO */>, Common::ErrorCommon>
	{
		let _ = (
			OriginalURI,
			OriginalVersionDTO,
			ModifiedURI,
			ModifiedVersionDTO,
			ContextDTO,
		);

		Ok(None)
	}

	/// Provides edit results for a drag-and-drop operation into a document.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// document-drop-edit provider.
	async fn ProvideDocumentOnDropEdits(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,

		// DataTransfer DTO
		DataTransferDTO: Value,
	) -> Result<Option<Value /* DocumentDropEditDTO */>, Common::ErrorCommon>
	{
		let _ = (DocumentURI, PositionDTO, DataTransferDTO);

		Ok(None)
	}

	/// Prepares a paste edit operation for a set of ranges.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// document-paste-edit provider.
	async fn PrepareDocumentPaste(
		&self,

		DocumentURI: Url,

		// Range DTOs
		RangesDTO: Value,

		// DataTransfer DTO
		DataTransferDTO: Value,
	) -> Result<Option<Value /* DocumentPasteEditDTO */>, Common::ErrorCommon>
	{
		let _ = (DocumentURI, RangesDTO, DataTransferDTO);

		Ok(None)
	}

	/// Provides paste edits for a set of ranges.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// document-paste-edit provider.
	async fn ProvidePasteEdits(
		&self,

		DocumentURI: Url,

		// Range DTOs
		RangesDTO: Value,

		// DataTransfer DTO
		DataTransferDTO: Value,

		// DocumentPasteContext DTO
		ContextDTO: Value,
	) -> Result<Option<Value /* DocumentPasteEditDTO */>, Common::ErrorCommon>
	{
		let _ = (DocumentURI, RangesDTO, DataTransferDTO, ContextDTO);

		Ok(None)
	}

	/// Provides type hierarchy supertypes for the given item.
	async fn ProvideTypeHierarchySupertypes(
		&self,

		ItemDTO: Value,
	) -> Result<
		Option<Value /* Vec<TypeHierarchyItemDTO> */>,
		Common::ErrorCommon,
	>;

	/// Prepares a call hierarchy session at the given position.
	/// Returns the root items as `Vec<CallHierarchyItemDTO>` (inside a
	/// `Value`), or `None` if the provider has no hierarchy at that location.
	/// This is the entry point call; callers must issue it before requesting
	/// incoming or outgoing calls.
	async fn PrepareCallHierarchy(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<
		Option<Value /* Vec<CallHierarchyItemDTO> */>,
		Common::ErrorCommon,
	>;

	/// Prepares a type hierarchy session at the given position.
	/// Returns the root items as `Vec<TypeHierarchyItemDTO>` (inside a
	/// `Value`), or `None`.
	async fn PrepareTypeHierarchy(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<
		Option<Value /* Vec<TypeHierarchyItemDTO> */>,
		Common::ErrorCommon,
	>;

	/// Provides type hierarchy subtypes for the given item.
	async fn ProvideTypeHierarchySubtypes(
		&self,

		ItemDTO: Value,
	) -> Result<
		Option<Value /* Vec<TypeHierarchyItemDTO> */>,
		Common::ErrorCommon,
	>;

	/// Provides call hierarchy incoming calls for the given item.
	async fn ProvideCallHierarchyIncomingCalls(
		&self,

		ItemDTO: Value,
	) -> Result<
		Option<Value /* Vec<CallHierarchyCallDTO> */>,
		Common::ErrorCommon,
	>;

	/// Provides call hierarchy outgoing calls for the given item.
	async fn ProvideCallHierarchyOutgoingCalls(
		&self,

		ItemDTO: Value,
	) -> Result<
		Option<Value /* Vec<CallHierarchyCallDTO> */>,
		Common::ErrorCommon,
	>;

	/// Provides linked editing ranges at the given position.
	async fn ProvideLinkedEditingRanges(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,
	) -> Result<Option<Value /* LinkedEditingRangesDTO */>, Common::ErrorCommon>;

	/// Provides file decoration (badge, tooltip, colour) for a resource URI.
	/// Called by the file explorer / SCM tree when rendering resource state.
	async fn ProvideFileDecoration(
		&self,

		ResourceURI: Url,
	) -> Result<Option<Value>, Common::ErrorCommon>;

	/// Provides inline completion items (ghost text) consumed by extensions
	/// such as GitHub Copilot, Roo Code, and Continue.
	async fn ProvideInlineCompletionItems(
		&self,

		DocumentURI: Url,

		PositionDTO_: Position::DTOPosition,

		ContextDTO: Value,
	) -> Result<Option<Value>, Common::ErrorCommon>;

	/// Provides on-type formatting edits.
	async fn ProvideOnTypeFormattingEdits(
		&self,

		DocumentURI: Url,

		PositionDTO: Position::DTOPosition,

		Character: String,

		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Common::ErrorCommon>;

	/// Provides inline edits for the range at `DocumentURI`.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire an
	/// inline-edit provider.
	async fn ProvideInlineEdits(
		&self,

		DocumentURI: Url,

		// Range DTO
		RangeDTO: Value,

		// InlineEditContext DTO
		ContextDTO: Value,
	) -> Result<Option<Value /* InlineEditDTO */>, Common::ErrorCommon> {
		let _ = (DocumentURI, RangeDTO, ContextDTO);

		Ok(None)
	}

	/// Provides mapped edits for `CodeBlocks` in the document at
	/// `DocumentURI`.
	///
	/// Defaults to `Ok(None)` when the implementation does not wire a
	/// mapped-edits provider.
	async fn ProvideMappedEdits(
		&self,

		DocumentURI: Url,

		CodeBlocks: Vec<String>,

		// MappedEditsContext DTO
		ContextDTO: Value,
	) -> Result<Option<Value /* WorkSpaceEditDTO */>, Common::ErrorCommon> {
		let _ = (DocumentURI, CodeBlocks, ContextDTO);

		Ok(None)
	}

	/// Returns the match score of `SelectorDTO` against the document at
	/// `URI` with `LanguageID` (`languages.match`).
	///
	/// Defaults to `0` (no match) when the implementation does not wire
	/// selector matching.
	async fn Match(
		&self,

		SelectorDTO: Value,

		URI: Url,

		LanguageID: String,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = (SelectorDTO, URI, LanguageID);

		Ok(0)
	}

	/// Computes full-document syntax highlighting for `Source` as
	/// `LanguageID` (`languages.computeFullSyntaxHighlighting`).
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire syntax highlighting.
	async fn ComputeFullSyntaxHighlighting(
		&self,

		Source: String,

		LanguageID: String,
	) -> Result<SyntaxHighlighting::DTOSyntaxHighlighting, Common::ErrorCommon>
	{
		let _ = (Source, LanguageID);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::ComputeFullSyntaxHighlighting"
				.to_string(),
		})
	}

	/// Creates a language status item and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire language status items.
	async fn CreateLanguageStatusItem(
		&self,

		ID: String,

		SelectorDTO: Value,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = (ID, SelectorDTO);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::CreateLanguageStatusItem"
				.to_string(),
		})
	}

	/// Updates the language status item identified by `Handle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire language status items.
	async fn UpdateLanguageStatusItem(
		&self,

		Handle: u32,

		Item: LanguageStatusItem::DTOLanguageStatusItem,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (Handle, Item);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::UpdateLanguageStatusItem"
				.to_string(),
		})
	}

	/// Disposes the language status item identified by `Handle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire language status items.
	async fn DisposeLanguageStatusItem(
		&self,

		Handle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Handle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::DisposeLanguageStatusItem"
				.to_string(),
		})
	}

	/// Returns every language status item.
	async fn GetLanguageStatusItems(
		&self,
	) -> Result<
		Vec<LanguageStatusItem::DTOLanguageStatusItem>,
		Common::ErrorCommon,
	> {
		Ok(Vec::new())
	}

	/// Subscribes to language status item changes for `ListenerHandle`.
	async fn OnDidChangeLanguageStatus(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::OnDidChangeLanguageStatus"
				.to_string(),
		})
	}

	/// Subscribes to `languages.onDidChangeSyntaxHighlighting` for
	/// `ListenerHandle`.
	async fn OnDidChangeSyntaxHighlighting(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::OnDidChangeSyntaxHighlighting"
				.to_string(),
		})
	}

	/// Subscribes to language registration changes for `ListenerHandle`.
	async fn OnDidChangeLanguages(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "LanguageFeature::OnDidChangeLanguages".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{
	Environment,
	Error::Common,
	LanguageFeature::DTO::{
		CompletionContext,
		CompletionList,
		HoverResult,
		LanguageStatusItem,
		Location,
		Position,
		ProviderType,
		SyntaxHighlighting,
		TextEdit,
	},
};
