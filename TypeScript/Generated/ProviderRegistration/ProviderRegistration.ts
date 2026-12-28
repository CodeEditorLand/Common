/**
 * # ProviderRegistration: generated typed provider-registration adapters
 *
 * Projected from `Common::Provider::Registration` by Common's build script.
 * Do not edit by hand.
 */

export const ProviderRegistrationSchema = "Land.ProviderRegistration/1";

export const ProviderRegistrationVersion = "1.0.0";

export type ProviderRegistrationFamily =
	| "languageFeatures"
	| "diagnostics"
	| "decorations"
	| "sourceControlManagement"
	| "quickDiff"
	| "tests"
	| "debug"
	| "webviews"
	| "terminals"
	| "tasks"
	| "comments"
	| "notebooks"
	| "chat";

export type ProviderRegistrationKeyKind = "handle" | "identifier" | "selector";

export interface ProviderRegistrationRow {
	readonly Family: ProviderRegistrationFamily;
	readonly KeyKind: ProviderRegistrationKeyKind;
	readonly Selector: boolean;
	readonly Owner: string;
	readonly Storage: string;
	readonly Docs: string;
}

export const ProviderRegistrationRows: readonly ProviderRegistrationRow[] = [
	{
		Family: "languageFeatures",
		KeyKind: "identifier",
		Selector: true,
		Owner: "Mountain/ExtensionState::ProviderRegistration",
		Storage: "LanguageProviders",
		Docs: "Language-feature providers keyed by scoped identifier (handle:<n> for Mountain provider handles, registry:<registryKey> for Sky registry entries); selector matching stays in ProviderRegistration::GetProvidersForDocument.",
	},
	{
		Family: "diagnostics",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/FeatureState::Diagnostics",
		Storage: "DiagnosticsMap",
		Docs: "Diagnostic collections keyed by owner id; repeated sets by the same owner replace that owner's collection.",
	},
	{
		Family: "decorations",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/FeatureState::Decorations",
		Storage: "KnownTypeKeys",
		Docs: "Decoration type keys lazily registered by the decorations state; the first registration wins and a duplicate is refused.",
	},
	{
		Family: "sourceControlManagement",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/Sky SCM single owner",
		Storage: "none (SCM registration closed)",
		Docs: "SCM provider ids; the SCM single-owner closure removed Mountain SCM state, so the row keeps the typed id key for providers that register through the broker.",
	},
	{
		Family: "quickDiff",
		KeyKind: "identifier",
		Selector: true,
		Owner: "Mountain/MainThread.Services",
		Storage: "QuickDiffProviders",
		Docs: "Quick-diff providers keyed by provider id; the document selector is part of the stored registration.",
	},
	{
		Family: "tests",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/TestProviderState + MainThread.Testing",
		Storage: "Controllers",
		Docs: "Test controllers keyed by controller identifier; the controller mirror is MainThread.Testing.Controllers.",
	},
	{
		Family: "debug",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/FeatureState::Debug",
		Storage: "DebugConfigurationProviders / DebugAdapterDescriptorFactories",
		Docs: "Debug configuration providers and adapter descriptor factories keyed by scoped provider handle (configuration:<handle>, factory:<handle>); per-debug-type order stays in DebugConfigurationProviderLists.",
	},
	{
		Family: "webviews",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/FeatureState::Webviews",
		Storage: "ViewProviders / Serializers",
		Docs: "Webview view providers and panel serializers keyed by view:<id> or serializer:<viewType>; the stored registration carries the sidecar and handle.",
	},
	{
		Family: "terminals",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/MainThread.Services",
		Storage: "TerminalQuickFixProviders / TerminalCompletionProviders",
		Docs: "Terminal quick-fix and completion providers keyed by scoped provider handle; terminal profiles belong to the terminal-profile owner.",
	},
	{
		Family: "tasks",
		KeyKind: "handle",
		Selector: false,
		Owner: "Mountain/FeatureState::Tasks",
		Storage: "TaskProviders",
		Docs: "Ext-host task providers keyed by their numeric provider handle; the task type is the owner identity.",
	},
	{
		Family: "comments",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/MainThread.Services",
		Storage: "CommentControllers",
		Docs: "Comment controllers keyed by their minted handle text; comment threads stay under CommentThreads.",
	},
	{
		Family: "notebooks",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/FeatureState::MainThread.Notebooks",
		Storage: "Serializers / Controllers / Renderers / CellStatusBarProviders / KernelSourceActionProviders",
		Docs: "Notebook serializer, controller, renderer, status-bar and kernel source-action providers keyed by scoped handle or id.",
	},
	{
		Family: "chat",
		KeyKind: "identifier",
		Selector: false,
		Owner: "Mountain/FeatureState::MainThread.Chat + Services",
		Storage: "Agents / AgentCompletionsProviders / ParticipantDetectionProviders / SessionCustomizationProviders / PromptFileProviders / SessionContentProviders / ContextProviders / DebugLogProviders / ChatCustomProvider registries",
		Docs: "Chat agent, completion, participant, customization, prompt-file, session-content, context, debug-log and custom-agent providers keyed by scoped id or handle text.",
	},
];

export const ProviderRegistrationRowOf = (
	Family: string,
): ProviderRegistrationRow | undefined =>
	ProviderRegistrationRows.find((Row) => Row.Family === Family);

export type ProviderRegistrationRefusalCode =
	| "provider.registration.duplicate"
	| "provider.registration.not-owner"
	| "provider.registration.unknown"
	| "provider.registration.invalid"
	| "provider.registration.key-kind";

export interface ProviderRegistrationRefusal {
	readonly Kind: "duplicate" | "not-owner" | "unknown" | "invalid" | "key-kind";
	readonly Code: ProviderRegistrationRefusalCode;
	readonly Family: string;
	readonly Key: string;
	readonly ExistingOwner?: string;
	readonly AttemptedOwner?: string;
	readonly Message: string;
}

export interface ProviderRegistrationEntry {
	readonly Family: string;
	readonly Key: string;
	readonly Owner: string;
	readonly Generation: number;
}

export interface ProviderRegistrationOutcome {
	readonly Entry: ProviderRegistrationEntry;
	readonly Created: boolean;
}

export type ProviderRegistrationResult =
	| { readonly Ok: true; readonly Outcome: ProviderRegistrationOutcome }
	| { readonly Ok: false; readonly Refusal: ProviderRegistrationRefusal };

const ProviderRegistrationAccepted = (
	Outcome: ProviderRegistrationOutcome,
): ProviderRegistrationResult => ({ Ok: true, Outcome });

const ProviderRegistrationRefused = (
	Refusal: ProviderRegistrationRefusal,
): ProviderRegistrationResult => ({ Ok: false, Refusal });

const ProviderRegistrationKeyText = (
	Kind: ProviderRegistrationKeyKind,
	Value: number | string,
): string => `${Kind}:${String(Value)}`;

export class ProviderRegistrationBroker {
	private readonly Entries = new Map<string, ProviderRegistrationEntry>();

	private Generation = 0;

	private readonly KeyOf = (Family: string, Key: string): string =>
		`${Family}\u0000${Key}`;

	private readonly Validate = (
		Family: string,
		Key: string,
		Owner: string,
	): ProviderRegistrationRefusal | undefined => {
		const Row = ProviderRegistrationRowOf(Family);

		if (!Row) {
			return {
				Kind: "invalid",
				Code: "provider.registration.invalid",
				Family,
				Key,
				Message: `provider registration for family '${Family}' is invalid: unknown family`,
			};
		}

		const Colon = Key.indexOf(":");

		const Actual = Colon < 0 ? "" : Key.slice(0, Colon);

		if (Actual !== Row.KeyKind) {
			return {
				Kind: "key-kind",
				Code: "provider.registration.key-kind",
				Family: Row.Family,
				Key,
				Message: `provider registration key '${Key}' for family '${Row.Family}' must be kind '${Row.KeyKind}', not '${Actual}'`,
			};
		}

		if (Owner.trim().length === 0) {
			return {
				Kind: "invalid",
				Code: "provider.registration.invalid",
				Family: Row.Family,
				Key,
				Message: `provider registration for family '${Row.Family}' is invalid: owner must not be empty`,
			};
		}

		if (
			Row.KeyKind !== "handle" &&
			Key.slice(Colon + 1).trim().length === 0
		) {
			return {
				Kind: "invalid",
				Code: "provider.registration.invalid",
				Family: Row.Family,
				Key,
				Message: `provider registration for family '${Row.Family}' is invalid: key text must not be empty`,
			};
		}

		return undefined;
	};

	Register(Family: string, Key: string, Owner: string): ProviderRegistrationResult {
		const Refused = this.Validate(Family, Key, Owner);

		if (Refused) return ProviderRegistrationRefused(Refused);

		const Slot = this.KeyOf(Family, Key);

		const Existing = this.Entries.get(Slot);

		if (Existing) {
			return ProviderRegistrationRefused({
				Kind: "duplicate",
				Code: "provider.registration.duplicate",
				Family,
				Key,
				ExistingOwner: Existing.Owner,
				AttemptedOwner: Owner,
				Message: `provider registration '${Key}' for family '${Family}' is already owned by '${Existing.Owner}'; '${Owner}' was refused`,
			});
		}

		this.Generation += 1;

		const Entry: ProviderRegistrationEntry = {
			Family,
			Key,
			Owner,
			Generation: this.Generation,
		};

		this.Entries.set(Slot, Entry);

		return ProviderRegistrationAccepted({ Entry, Created: true });
	}

	Replace(Family: string, Key: string, Owner: string): ProviderRegistrationResult {
		const Refused = this.Validate(Family, Key, Owner);

		if (Refused) return ProviderRegistrationRefused(Refused);

		const Slot = this.KeyOf(Family, Key);

		const Existing = this.Entries.get(Slot);

		if (Existing && Existing.Owner !== Owner) {
			return ProviderRegistrationRefused({
				Kind: "duplicate",
				Code: "provider.registration.duplicate",
				Family,
				Key,
				ExistingOwner: Existing.Owner,
				AttemptedOwner: Owner,
				Message: `provider registration '${Key}' for family '${Family}' is already owned by '${Existing.Owner}'; '${Owner}' was refused`,
			});
		}

		this.Generation += 1;

		const Entry: ProviderRegistrationEntry = {
			Family,
			Key,
			Owner,
			Generation: this.Generation,
		};

		this.Entries.set(Slot, Entry);

		return ProviderRegistrationAccepted({
			Entry,
			Created: Existing === undefined,
		});
	}

	Release(Family: string, Key: string): ProviderRegistrationEntry | undefined {
		const Slot = this.KeyOf(Family, Key);

		const Removed = this.Entries.get(Slot);

		if (Removed) {
			this.Entries.delete(Slot);

			this.Generation += 1;
		}

		return Removed;
	}

	Unregister(
		Family: string,
		Key: string,
		Owner: string,
	): ProviderRegistrationResult {
		const Slot = this.KeyOf(Family, Key);

		const Existing = this.Entries.get(Slot);

		if (!Existing) {
			return ProviderRegistrationRefused({
				Kind: "unknown",
				Code: "provider.registration.unknown",
				Family,
				Key,
				Message: `provider registration '${Key}' for family '${Family}' is not registered`,
			});
		}

		if (Existing.Owner !== Owner) {
			return ProviderRegistrationRefused({
				Kind: "not-owner",
				Code: "provider.registration.not-owner",
				Family,
				Key,
				ExistingOwner: Existing.Owner,
				AttemptedOwner: Owner,
				Message: `provider registration '${Key}' for family '${Family}' is owned by '${Existing.Owner}', not '${Owner}'`,
			});
		}

		this.Entries.delete(Slot);

		this.Generation += 1;

		return ProviderRegistrationAccepted({
			Entry: Existing,
			Created: false,
		});
	}

	Get(Family: string, Key: string): ProviderRegistrationEntry | undefined {
		return this.Entries.get(this.KeyOf(Family, Key));
	}

	Owner(Family: string, Key: string): string | undefined {
		return this.Entries.get(this.KeyOf(Family, Key))?.Owner;
	}

	Contains(Family: string, Key: string): boolean {
		return this.Entries.has(this.KeyOf(Family, Key));
	}

	EntriesOf(Family: string): readonly ProviderRegistrationEntry[] {
		return [...this.Entries.values()]
			.filter((Entry) => Entry.Family === Family)
			.sort((Left, Right) => (Left.Key < Right.Key ? -1 : Left.Key > Right.Key ? 1 : 0));
	}

	ReleaseFamily(Family: string): readonly ProviderRegistrationEntry[] {
		const Entries = this.EntriesOf(Family);

		for (const Entry of Entries) this.Release(Family, Entry.Key);

		return Entries;
	}

	Clear(): number {
		const Count = this.Entries.size;

		this.Entries.clear();

		this.Generation += 1;

		return Count;
	}

	Len(): number {
		return this.Entries.size;
	}

	IsEmpty(): boolean {
		return this.Entries.size === 0;
	}

	CurrentGeneration(): number {
		return this.Generation;
	}


	RegisterLanguageFeature(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("languageFeatures", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceLanguageFeature(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("languageFeatures", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseLanguageFeature(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("languageFeatures", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterLanguageFeature(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("languageFeatures", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterDiagnostic(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("diagnostics", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceDiagnostic(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("diagnostics", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseDiagnostic(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("diagnostics", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterDiagnostic(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("diagnostics", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterDecoration(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("decorations", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceDecoration(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("decorations", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseDecoration(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("decorations", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterDecoration(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("decorations", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterSourceControl(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("sourceControlManagement", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceSourceControl(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("sourceControlManagement", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseSourceControl(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("sourceControlManagement", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterSourceControl(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("sourceControlManagement", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterQuickDiff(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("quickDiff", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceQuickDiff(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("quickDiff", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseQuickDiff(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("quickDiff", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterQuickDiff(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("quickDiff", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterTest(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("tests", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceTest(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("tests", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseTest(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("tests", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterTest(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("tests", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterDebug(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("debug", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceDebug(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("debug", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseDebug(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("debug", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterDebug(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("debug", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterWebview(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("webviews", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceWebview(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("webviews", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseWebview(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("webviews", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterWebview(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("webviews", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterTerminal(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("terminals", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceTerminal(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("terminals", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseTerminal(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("terminals", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterTerminal(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("terminals", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterTask(Handle: number, Owner: string): ProviderRegistrationResult {
		return this.Register("tasks", ProviderRegistrationKeyText("handle", Handle), Owner);
	}

	ReplaceTask(Handle: number, Owner: string): ProviderRegistrationResult {
		return this.Replace("tasks", ProviderRegistrationKeyText("handle", Handle), Owner);
	}

	ReleaseTask(Handle: number): ProviderRegistrationEntry | undefined {
		return this.Release("tasks", ProviderRegistrationKeyText("handle", Handle));
	}

	UnregisterTask(Handle: number, Owner: string): ProviderRegistrationResult {
		return this.Unregister("tasks", ProviderRegistrationKeyText("handle", Handle), Owner);
	}

	RegisterComment(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("comments", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceComment(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("comments", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseComment(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("comments", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterComment(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("comments", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterNotebook(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("notebooks", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceNotebook(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("notebooks", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseNotebook(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("notebooks", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterNotebook(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("notebooks", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	RegisterChat(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Register("chat", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReplaceChat(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Replace("chat", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

	ReleaseChat(ID: string): ProviderRegistrationEntry | undefined {
		return this.Release("chat", ProviderRegistrationKeyText("identifier", ID));
	}

	UnregisterChat(ID: string, Owner: string): ProviderRegistrationResult {
		return this.Unregister("chat", ProviderRegistrationKeyText("identifier", ID), Owner);
	}

}

export const GlobalProviderRegistrationBroker = new ProviderRegistrationBroker();
