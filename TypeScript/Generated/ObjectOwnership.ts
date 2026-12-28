/**
 * # ObjectOwnership: generated per-object ownership family contract
 *
 * Projected from `Common::ObjectOwnership::Table` by `Maintain Codegen ObjectOwnership`.
 * Do not edit by hand.
 */

export type ObjectOwnershipFamily =
	| "status-item"
	| "scm-provider"
	| "command"
	| "webview"
	| "terminal"
	| "test"
	| "debug"
	| "language-provider";

export type ObjectOwnershipIdShape =
	| "StableIdentifier"
	| "NumericHandle"
	| "Mixed";

export type ObjectOwnershipRegistration = "Exclusive" | "Upsert";

export type ObjectOwnershipDisposal =
	| "Explicit"
	| "OwnerScope"
	| "SessionScope";

export type ObjectOwnershipOwnerRole =
	| "Extension"
	| "StockRenderer"
	| "Mountain"
	| "Core"
	| "Test";

export interface ObjectOwnershipRuntimeRegistry {
	readonly Path: string;

	readonly Symbol: string;

	readonly Role: string;
}

export interface ObjectOwnershipRow {
	readonly Family: ObjectOwnershipFamily;

	readonly Symbol: string;

	readonly IdShape: ObjectOwnershipIdShape;

	readonly Registration: ObjectOwnershipRegistration;

	readonly Disposal: ObjectOwnershipDisposal;

	readonly OwnerRole: ObjectOwnershipOwnerRole;

	readonly Authority: string;

	readonly RuntimeRegistries: readonly ObjectOwnershipRuntimeRegistry[];

	readonly DomPrefix: string;

	readonly DomAttribute: string;

	readonly Docs: string;
}

export const ObjectOwnershipRows: readonly ObjectOwnershipRow[] = [
	{ Family: "status-item", Symbol: "StatusItem", IdShape: "StableIdentifier", Registration: "Upsert", Disposal: "Explicit", OwnerRole: "Extension", Authority: "Mountain/StatusBarProvider + Sky/InstallStatusbar (stock renderer owns native entries)", RuntimeRegistries: [{ Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Diagnostics/Markers.rs", Symbol: "ActiveStatusBarItems", Role: "authoritative status bar entry map declaration" }, { Path: "Element/Mountain/Configuration/Source/Environment/Interface/StatusBarProvider/EntryManagement/SetStatusBarEntryImpl.rs", Symbol: "ActiveStatusBarItems", Role: "status bar entry upsert path" }, { Path: "Element/Sky/Source/Function/Sky/Bridge/InstallStatusbar.ts", Symbol: "MessageAccessors", Role: "transient status message accessor mirror" }], DomPrefix: "status.", DomAttribute: "id", Docs: "Status bar entry id and transient status message id; extension entries upsert by id, transient messages are owned by Mountain/Vine." },
	{ Family: "scm-provider", Symbol: "SCMProvider", IdShape: "NumericHandle", Registration: "Exclusive", Disposal: "SessionScope", OwnerRole: "StockRenderer", Authority: "Stock renderer MainThreadSCM + git extension provider", RuntimeRegistries: [{ Path: "Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts", Symbol: "MainThreadSCMShape", Role: "stock renderer SCM ownership rows" }, { Path: "Element/Mountain/Test/App/FunctionalSmoke.mjs", Symbol: "orphanDomScmHandles", Role: "SCM DOM handle orphan audit probe" }], DomPrefix: "scm", DomAttribute: "id", Docs: "SCM provider handle rendered as scm<handle>; stock MainThreadSCM owns providers, Mountain keeps only native git data side effects." },
	{ Family: "command", Symbol: "Command", IdShape: "StableIdentifier", Registration: "Exclusive", Disposal: "OwnerScope", OwnerRole: "Extension", Authority: "Common/Rest ContributionRegistry + Mountain Command/Registry", RuntimeRegistries: [{ Path: "Element/Mountain/Configuration/Generated/Rest/Commands.rs", Symbol: "pub const ALL", Role: "generated full command catalogue" }, { Path: "Element/Rest/Configuration/Generated/ContributionRegistry.rs", Symbol: "CONTRIBUTION_COMMANDS", Role: "generated runtime command gateway rows" }, { Path: "Element/Mountain/Configuration/Source/Command/Registry.rs", Symbol: "Contribution_Command_Of", Role: "runtime command gateway lookup" }, { Path: "Element/Mountain/Configuration/Source/Command/Bootstrap/Registration/RegisterNativeCommands.rs", Symbol: "RouteHandlers", Role: "native command registration path" }], DomPrefix: "command.", DomAttribute: "data-command-id", Docs: "Command id from generated contribution rows plus native and extension registrations; duplicate ids are refused by the ledger and the command-id uniqueness gate." },
	{ Family: "webview", Symbol: "Webview", IdShape: "StableIdentifier", Registration: "Exclusive", Disposal: "Explicit", OwnerRole: "Extension", Authority: "Mountain/WebviewProvider + WebviewState", RuntimeRegistries: [{ Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Webviews/WebviewState.rs", Symbol: "ActiveWebviews", Role: "webview state map keyed by webview handle" }, { Path: "Element/Mountain/Configuration/Source/Environment/Interface/WebviewProvider/Contract/ImplWebviewProvider.rs", Symbol: "Webviews.Contains", Role: "webview handle existence check" }], DomPrefix: "webview-", DomAttribute: "id", Docs: "Webview panel or view handle; one owner per handle, disposed with the panel." },
	{ Family: "terminal", Symbol: "Terminal", IdShape: "NumericHandle", Registration: "Exclusive", Disposal: "Explicit", OwnerRole: "Extension", Authority: "Mountain/TerminalProvider + Terminals TerminalState", RuntimeRegistries: [{ Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Surface/Terminals.rs", Symbol: "ActiveTerminals", Role: "terminal state map keyed by terminal id" }, { Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TerminalProvider/Contract/ImplTerminalProvider.rs", Symbol: "TerminalState", Role: "terminal provider lifecycle owner" }], DomPrefix: "terminal-", DomAttribute: "id", Docs: "Terminal instance id minted by TerminalState.GetNextTerminalIdentifier; one owner per instance, disposed on exit." },
	{ Family: "test", Symbol: "Test", IdShape: "Mixed", Registration: "Exclusive", Disposal: "Explicit", OwnerRole: "Extension", Authority: "Mountain/TestProvider + MainThread.Testing", RuntimeRegistries: [{ Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider/Contract/ImplTesting.rs", Symbol: "TestFollowupProviders", Role: "test followup provider handles" }, { Path: "Element/Mountain/Configuration/Source/Environment/Runtime/TestProvider.rs", Symbol: "CreateTestRun", Role: "test run handle minting" }, { Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Testing/TestingState.rs", Symbol: "NextRunID", Role: "test run id counter and run registry" }, { Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/MainThreadFeatures/Features/ServiceState.rs", Symbol: "TestFollowupProviders", Role: "shared test followup provider registry" }], DomPrefix: "test-", DomAttribute: "id", Docs: "Test controller id, test-run-<N> run handle and followup provider handle; one owner per controller and run." },
	{ Family: "debug", Symbol: "Debug", IdShape: "Mixed", Registration: "Exclusive", Disposal: "Explicit", OwnerRole: "Extension", Authority: "Mountain/DebugState + DebugProvider", RuntimeRegistries: [{ Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState.rs", Symbol: "DebugAdapterHandles", Role: "debug session, adapter handle and breakpoint state maps" }, { Path: "Element/Mountain/Configuration/Source/ApplicationState/State/FeatureState/Runtime/Debug/DebugState/RegisterDebugConfigurationProvider.rs", Symbol: "ProviderHandle", Role: "debug configuration provider handle registration" }], DomPrefix: "debug-", DomAttribute: "id", Docs: "Debug session id, adapter handle, configuration provider handle and breakpoint id; one owner per session and provider handle." },
	{ Family: "language-provider", Symbol: "LanguageProvider", IdShape: "NumericHandle", Registration: "Exclusive", Disposal: "OwnerScope", OwnerRole: "Extension", Authority: "Mountain/ExtensionState ProviderRegistration + LanguageFeatureProvider", RuntimeRegistries: [{ Path: "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration.rs", Symbol: "LanguageProviders", Role: "language provider state map keyed by u32 handle" }, { Path: "Element/Mountain/Configuration/Source/ApplicationState/State/ExtensionState/ProviderRegistration/RegisterProvider.rs", Symbol: "RegisterProvider", Role: "language provider registration path" }, { Path: "Element/Mountain/Configuration/Source/Environment/Language/LanguageFeatureProvider/Registration/RegisterProvider.rs", Symbol: "RegisterProvider", Role: "language feature provider registration path" }], DomPrefix: "language-", DomAttribute: "id", Docs: "Language provider handle minted by ExtensionRegistry.GetNextProviderHandle and stored in ProviderRegistration; unregister or extension deactivation disposes the handle." },
];

export const ObjectOwnershipRowOf = (
	Family: ObjectOwnershipFamily,
): ObjectOwnershipRow | undefined =>
	ObjectOwnershipRows.find((Each) => Each.Family === Family);

export const ObjectOwnershipKey = (
	Family: ObjectOwnershipFamily,
	Id: string,
): string => `${Family}:${Id}`;

export const ObjectOwnershipIdValid = (
	Family: ObjectOwnershipFamily,
	Id: string,
): boolean => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row || Id.length === 0) return false;

	if (/[\s\/\\]/.test(Id) || /[\u0000-\u001f\u007f]/.test(Id)) return false;

	if (Row.IdShape === "NumericHandle") return /^[0-9]+$/.test(Id);

	return true;
};

export const ObjectOwnershipDomId = (
	Family: ObjectOwnershipFamily,
	Id: string,
): string | undefined => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row || !ObjectOwnershipIdValid(Family, Id)) return undefined;

	return `${Row.DomPrefix}${Id}`;
};

export const ParseObjectOwnershipDomId = (
	Family: ObjectOwnershipFamily,
	DomId: string,
): string | undefined => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row || !DomId.startsWith(Row.DomPrefix)) return undefined;

	const Id = DomId.slice(Row.DomPrefix.length);

	return ObjectOwnershipIdValid(Family, Id) ? Id : undefined;
};

export const ValidateObjectOwnershipDomId = (
	Family: ObjectOwnershipFamily,
	Id: string,
	DomId: string,
): boolean => ObjectOwnershipDomId(Family, Id) === DomId;

export interface ObjectOwnershipDomAudit {
	readonly Orphans: readonly string[];

	readonly Missing: readonly string[];

	readonly Duplicates: readonly string[];
}

export const AuditObjectOwnershipDomHandles = (
	Family: ObjectOwnershipFamily,
	Registered: readonly string[],
	Observed: readonly string[],
): ObjectOwnershipDomAudit => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row) return { Orphans: [], Missing: [], Duplicates: [] };

	const Scoped = Observed.filter((Handle) =>
		Handle.startsWith(Row.DomPrefix),
	);

	const RegisteredSet = new Set(Registered);

	const Seen = new Map<string, number>();

	for (const Handle of Scoped) Seen.set(Handle, (Seen.get(Handle) ?? 0) + 1);

	const Orphans = [...Seen.keys()]
		.filter((Handle) => !RegisteredSet.has(Handle))
		.sort();

	const Missing = [...RegisteredSet]
		.filter((Handle) => !Seen.has(Handle))
		.sort();

	const Duplicates = [...Seen.entries()]
		.filter(([, Count]) => Count > 1)
		.map(([Handle]) => Handle)
		.sort();

	return { Orphans, Missing, Duplicates };
};
