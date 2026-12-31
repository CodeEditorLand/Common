/**
 * # Common/TypeScript/Function/DecodeStorageValue.ts: decodes extension-host storage state text into a typed result.
 *
 * @module DecodeStorageValue
 *
 * ## Contract
 *
 * - `default(Raw) -> StorageValue`: `{ Kind: "JSON", Value }` when `Raw` is
 *   valid JSON text (including a JSON string such as `"\"hello\""`), or
 *   `{ Kind: "RawText", Text }` when `Raw` is a legacy unquoted string that is
 *   not valid JSON.
 * - A non-string `Raw` is returned as `{ Kind: "JSON", Value: Raw }` so callers
 *   that receive an already-decoded `serde_json::Value` shape do not double
 *   parse.
 * - `EncodeStorageValue(Value)` followed by `DecodeStorageValue(Text)` yields
 *   `{ Kind: "JSON", Value }` deep-equal to `Value` for every JSON value.
 *
 * ## Limits
 *
 * - Legacy raw text that happens to be valid JSON (`"123"`, `"true"`) decodes
 *   as JSON, not text; that ambiguity is inherent to the raw state format.
 * - Invalid JSON text is returned as `RawText` rather than throwing.
 * - Atom classification: `StorageValue` is the decoded tagged value atom union
 *   (`Kind: "JSON" | "RawText"`); it is a slot payload, not a Container row.
 */

export type StorageValue =
	{ Kind: "JSON"; Value: unknown } | { Kind: "RawText"; Text: string };

/** Decodes raw storage state text (or an already-decoded value) into a typed result. */
export default (Raw: unknown): StorageValue => {
	if (typeof Raw !== "string") return { Kind: "JSON", Value: Raw };

	try {
		return { Kind: "JSON", Value: JSON.parse(Raw) };
	} catch {
		return { Kind: "RawText", Text: Raw };
	}
};
