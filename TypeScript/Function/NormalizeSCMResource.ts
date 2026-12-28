/**
 * # Common/TypeScript/Function/NormalizeSCMResource.ts: typed codec for SCM resource tuple and object DTOs.
 *
 * @module NormalizeSCMResource
 *
 * ## Contract
 *
 * - `default(Value) -> SCMResource`: accepts the main-thread `SCMRawResource`
 *   positional tuple `[handle, sourceUri, [light, dark], tooltip,
 *   strikeThrough, faded, contextValue, command, multiDiffOriginalUri,
 *   multiDiffModifiedUri]` or the named object (`{ handle|resourceHandle,
 *   resourceUri|sourceUri|uri|path, decorations: { iconPath|icon,
 *   iconDarkPath|iconDark, tooltip, strikeThrough, faded }, contextValue,
 *   command, multiDiffEditorOriginalUri, multiDiffEditorModifiedUri }`).
 * - Both forms produce the same typed record; `iconDark` falls back to `icon`,
 *   `strikeThrough`/`faded` are booleans, and an empty `contextValue` becomes
 *   `undefined`.
 * - The URI fields stay raw (`unknown`) so callers revive them through the
 *   workbench `URI` service; use `NormalizeURIKey` when a comparison key is
 *   needed.
 *
 * ## Limits
 *
 * - Icon values are not revived or validated; `icon`/`iconDark` pass through.
 * - `handle` is kept only when it is a finite number.
 */

export interface SCMResource {
	/** Ext-host resource handle, or `undefined` for legacy resources. */
	handle: number | undefined;

	/** Raw source URI value (string, components, or revived URI). */
	uri: unknown;

	/** Light icon payload. */
	icon: unknown;

	/** Dark icon payload, falling back to the light icon. */
	iconDark: unknown;

	/** Tooltip payload. */
	tooltip: unknown;

	/** Strike-through decoration flag. */
	strikeThrough: boolean;

	/** Faded decoration flag. */
	faded: boolean;

	/** Context value, or `undefined` when empty. */
	contextValue: string | undefined;

	/** Command payload. */
	command: unknown;

	/** Original URI for the multi-diff editor. */
	multiDiffEditorOriginalUri: unknown;

	/** Modified URI for the multi-diff editor. */
	multiDiffEditorModifiedUri: unknown;
}

const ContextOf = (Raw: unknown): string | undefined =>
	typeof Raw === "string" && Raw.length > 0 ? Raw : undefined;

/** Normalizes a positional or named SCM resource payload into a typed record. */
export default (Value: unknown): SCMResource => {
	if (Array.isArray(Value)) {
		const Icons = Array.isArray(Value[2]) ? Value[2] : [];

		const Icon = Icons[0];

		const Handle = Value[0];

		return {
			command: Value[7],

			contextValue: ContextOf(Value[6]),

			faded: Boolean(Value[5]),

			handle:
				typeof Handle === "number" && Number.isFinite(Handle)
					? Handle
					: undefined,

			icon: Icon,

			iconDark: Icons[1] ?? Icon,

			multiDiffEditorModifiedUri: Value[9],

			multiDiffEditorOriginalUri: Value[8],

			strikeThrough: Boolean(Value[4]),

			tooltip: Value[3],

			uri: Value[1],
		};
	}

	const Record =
		Value && typeof Value === "object"
			? (Value as Record<string, unknown>)
			: {};

	const Decorations =
		Record.decorations && typeof Record.decorations === "object"
			? (Record.decorations as Record<string, unknown>)
			: {};

	const Handle = Record.handle ?? Record.resourceHandle;

	const Icon = Decorations.iconPath ?? Decorations.icon;

	return {
		command: Record.command,

		contextValue: ContextOf(Record.contextValue),

		faded: Boolean(Decorations.faded),

		handle:
			typeof Handle === "number" && Number.isFinite(Handle)
				? Handle
				: undefined,

		icon: Icon,

		iconDark: Decorations.iconDarkPath ?? Decorations.iconDark ?? Icon,

		multiDiffEditorModifiedUri:
			Record.multiDiffEditorModifiedUri ?? Record.multiDiffModifiedUri,

		multiDiffEditorOriginalUri:
			Record.multiDiffEditorOriginalUri ?? Record.multiDiffOriginalUri,

		strikeThrough: Boolean(Decorations.strikeThrough),

		tooltip: Decorations.tooltip,

		uri:
			Record.resourceUri ??
			Record.sourceUri ??
			Record.uri ??
			Record.path,
	};
};
