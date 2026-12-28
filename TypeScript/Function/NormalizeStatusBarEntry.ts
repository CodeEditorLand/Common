/**
 * # Common/TypeScript/Function/NormalizeStatusBarEntry.ts: typed codec for status-bar entry DTOs.
 *
 * @module NormalizeStatusBarEntry
 *
 * ## Contract
 *
 * - `default(Value) -> StatusBarEntry`: accepts the named status-bar DTO
 *   (`{ entryIdentifier|entryID|id|handle, text, name|extension, tooltip,
 *   command, color, backgroundColor, isAlignedLeft|alignLeft|alignment,
 *   priority, accessibilityInformation, visible }`) or a positional tuple.
 * - Positional forms: `[id, entryObject]` (RPC argument tuple) or the legacy
 *   field tuple `[id, text, tooltip, command, color, backgroundColor,
 *   alignment, priority, accessibilityInformation]`.
 * - `id` falls back through `id`, `handle`, `entryID`, `entryIdentifier`,
 *   `itemIdentifier`; `name` falls back through `name`, `extension`,
 *   `extensionIdentifier`, then `"extension"`.
 * - `alignment` is `"right"` for `1`, `"right"`/`"RIGHT"`, otherwise `"left"`;
 *   the boolean DTO flags `alignLeft`/`isAlignedLeft` map `true` to `"left"`
 *   and `false` to `"right"`. `priority` is kept only when it is a finite
 *   number; `visible` is `false` only when the wire value is exactly `false`.
 *
 * ## Limits
 *
 * - Tooltip, command, colors and accessibility information stay `unknown`
 *   pass-through values (they are command/markdown/theme-color DTOs owned by
 *   other codecs).
 * - An empty or missing id yields `id: ""`; callers that key a map by id must
 *   skip empty ids.
 */

export interface StatusBarEntry {
	/** Stable entry identifier (`entryID`/`handle`/`id`). */
	id: string;

	/** Display text, including `$(icon)` markers. */
	text: string;

	/** Accessible/extension name. */
	name: string;

	/** Tooltip payload (string, markdown object, or provider flag). */
	tooltip: unknown;

	/** Command payload (string id or command object). */
	command: unknown;

	/** Foreground theme color payload. */
	color: unknown;

	/** Background theme color payload. */
	backgroundColor: unknown;

	/** Normalized alignment. */
	alignment: "left" | "right";

	/** Finite priority, or `undefined` when absent/invalid. */
	priority: number | undefined;

	/** Accessibility information payload. */
	accessibilityInformation: unknown;

	/** `false` when the wire payload explicitly hides the entry. */
	visible: boolean;
}

const AlignmentOf = (Raw: unknown): "left" | "right" => {
	if (Raw === 1 || Raw === true) return "right";

	if (typeof Raw === "string" && Raw.toLowerCase() === "right") {
		return "right";
	}

	return "left";
};

const TextOr = (Value: unknown): string =>
	typeof Value === "string" ? Value : "";

/** Normalizes an object or positional status-bar entry payload into a typed entry. */
export default (Value: unknown): StatusBarEntry => {
	let Record: Record<string, unknown> = {};

	if (Array.isArray(Value)) {
		if (
			Value.length === 2 &&
			Value[1] !== null &&
			typeof Value[1] === "object" &&
			!Array.isArray(Value[1])
		) {
			Record = {
				...(Value[1] as Record<string, unknown>),
				id:
					(Value[1] as Record<string, unknown>).id ??
					(Value[1] as Record<string, unknown>).entryID ??
					Value[0],
			};
		} else {
			Record = {
				accessibilityInformation: Value[8],

				alignment: Value[6],

				backgroundColor: Value[5],

				color: Value[4],

				command: Value[3],

				id: Value[0],

				priority: Value[7],

				text: Value[1],

				tooltip: Value[2],
			};
		}
	} else if (Value && typeof Value === "object") {
		Record = Value as Record<string, unknown>;
	}

	const ID =
		Record.id ??
		Record.handle ??
		Record.entryID ??
		Record.entryIdentifier ??
		Record.itemIdentifier;

	const Name =
		Record.name ??
		Record.extension ??
		Record.extensionIdentifier ??
		"extension";

	const Priority = Record.priority;

	const AlignmentRaw = Record.alignment;

	const LeftFlag = Record.alignLeft ?? Record.isAlignedLeft;

	let Alignment: "left" | "right";

	if (AlignmentRaw !== undefined) {
		Alignment = AlignmentOf(AlignmentRaw);
	} else if (typeof LeftFlag === "boolean") {
		Alignment = LeftFlag ? "left" : "right";
	} else {
		Alignment = AlignmentOf(LeftFlag);
	}

	return {
		accessibilityInformation:
			Record.accessibilityInformation ?? Record.accessibility,

		alignment: Alignment,

		backgroundColor: Record.backgroundColor,

		color: Record.color,

		command: Record.command,

		id: typeof ID === "string" || typeof ID === "number" ? String(ID) : "",

		name: typeof Name === "string" ? Name : "extension",

		priority:
			typeof Priority === "number" && Number.isFinite(Priority)
				? Priority
				: undefined,

		text: TextOr(Record.text),

		tooltip: Record.tooltip,

		visible: Record.visible !== false,
	};
};
