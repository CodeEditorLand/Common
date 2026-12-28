/**
 * # Common/TypeScript/Function/NormalizeDiagnosticMarker.ts: typed codec for diagnostic marker DTOs.
 *
 * @module NormalizeDiagnosticMarker
 *
 * ## Contract
 *
 * - `default(Marker) -> DiagnosticMarker | undefined`: returns the canonical
 *   marker DTO fields used by ext-host `$acceptMarkersChange`, or `undefined`
 *   for a non-object marker or one with an empty/missing `message` (vanilla
 *   `Diagnostic` construction throws on an empty message).
 * - Position fields default to `1`, `severity` defaults to `8`, and each
 *   numeric field is kept only when it is a finite number.
 * - `code` keeps a string or number as `String(code)` and passes a structured
 *   code object through; `source` is kept only when it is a string; `tags`
 *   keeps finite numeric entries.
 * - `relatedInformation` entries are normalized with the same range defaults;
 *   `resource` stays raw (`unknown`) for the caller's URI normalizer.
 * - `modelVersionId` accepts the `modelVersionId` and `modelVersionID`
 *   spellings.
 *
 * ## Limits
 *
 * - Related-information `resource` values are not converted to URI components
 *   here; Cocoon's `MarkerDTOOf` composes this codec with `NormalizeURI`.
 * - Severity and tag values are not range-checked.
 */

export interface DiagnosticRelatedInformation {
	/** Raw related resource URI value. */
	resource?: unknown;

	/** Message text (empty string when absent). */
	message: string;

	startLineNumber: number;

	startColumn: number;

	endLineNumber: number;

	endColumn: number;
}

export interface DiagnosticMarker {
	startLineNumber: number;

	startColumn: number;

	endLineNumber: number;

	endColumn: number;

	message: string;

	severity: number;

	source?: string;

	code?: string | Record<string, unknown>;

	tags?: number[];

	relatedInformation?: DiagnosticRelatedInformation[];

	modelVersionId?: number;
}

const NumberOr = (Value: unknown, Fallback: number): number =>
	typeof Value === "number" && Number.isFinite(Value) ? Value : Fallback;

/** Normalizes one wire diagnostic marker into a typed marker DTO. */
export default (Marker: unknown): DiagnosticMarker | undefined => {
	if (!Marker || typeof Marker !== "object" || Array.isArray(Marker)) {
		return undefined;
	}

	const Record = Marker as Record<string, unknown>;

	const Message = typeof Record.message === "string" ? Record.message : "";

	if (Message.length === 0) return undefined;

	const Out: DiagnosticMarker = {
		endColumn: NumberOr(Record.endColumn, 1),

		endLineNumber: NumberOr(Record.endLineNumber, 1),

		message: Message,

		severity: NumberOr(Record.severity, 8),

		startColumn: NumberOr(Record.startColumn, 1),

		startLineNumber: NumberOr(Record.startLineNumber, 1),
	};

	if (typeof Record.source === "string") Out.source = Record.source;

	if (typeof Record.code === "string" || typeof Record.code === "number") {
		Out.code = String(Record.code);
	} else if (
		Record.code !== undefined &&
		Record.code !== null &&
		typeof Record.code === "object"
	) {
		Out.code = Record.code as Record<string, unknown>;
	}

	if (Array.isArray(Record.tags)) {
		Out.tags = Record.tags.filter(
			(Tag: unknown): Tag is number =>
				typeof Tag === "number" && Number.isFinite(Tag),
		);
	}

	if (Array.isArray(Record.relatedInformation)) {
		const Related: DiagnosticRelatedInformation[] = [];

		for (const Info of Record.relatedInformation) {
			if (!Info || typeof Info !== "object") continue;

			const Entry = Info as Record<string, unknown>;

			const Normalized: DiagnosticRelatedInformation = {
				endColumn: NumberOr(Entry.endColumn, 1),

				endLineNumber: NumberOr(Entry.endLineNumber, 1),

				message:
					typeof Entry.message === "string" ? Entry.message : "",

				startColumn: NumberOr(Entry.startColumn, 1),

				startLineNumber: NumberOr(Entry.startLineNumber, 1),
			};

			if (Entry.resource !== undefined) {
				Normalized.resource = Entry.resource;
			}

			Related.push(Normalized);
		}

		if (Related.length > 0) Out.relatedInformation = Related;
	}

	if (
		typeof Record.modelVersionId === "number" &&
		Number.isFinite(Record.modelVersionId)
	) {
		Out.modelVersionId = Record.modelVersionId;
	} else if (
		typeof Record.modelVersionID === "number" &&
		Number.isFinite(Record.modelVersionID)
	) {
		Out.modelVersionId = Record.modelVersionID;
	}

	return Out;
};
