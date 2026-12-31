/**
 * # Common/TypeScript/Function/EncodeStorageValue.ts: encodes one extension-host storage value as the JSON state text `ExtHostStorage.$acceptValue` expects.
 *
 * @module EncodeStorageValue
 *
 * ## Contract
 *
 * - `default(Value) -> string | undefined`: returns `JSON.stringify(Value)` for
 *   every JSON value, including strings (`"hello"` encodes to `"\"hello\""`),
 *   numbers, booleans, `null`, arrays, and plain objects.
 * - Returns `undefined` when the value is not JSON-serializable (`undefined`,
 *   functions, symbols) or when serialization throws (cycles, BigInt); callers
 *   decide whether to drop the write or report an error.
 * - `undefined` input encodes to `undefined` rather than the text `"null"` so a
 *   missing value is never persisted as a real `null`.
 *
 * ## Limits
 *
 * - Does not normalize `Date`/`Map`/`Set`; JSON semantics apply.
 * - This is the canonical encoder; Cocoon's `ExtHostCallbackAcceptValueRoute`
 *   consumes it for `ExtHostStorage.$acceptValue` state text.
 * - Atom classification: the encoded state text is a wire atom (string or
 *   `undefined`); no Container row is allocated at this boundary.
 */

/** Encodes one storage value as JSON state text (`undefined` when not storable). */
export default (Value: unknown): string | undefined => {
	if (Value === undefined) return undefined;

	try {
		return JSON.stringify(Value);
	} catch {
		/* swallow-policy: justified expected non-serializable value fallback */
		return undefined;
	}
};
