/**
 * # Common/TypeScript/Function/LooksBase64.ts: detects padded standard base64 text.
 *
 * @module LooksBase64
 *
 * ## Contract
 *
 * - `default(Text) -> boolean`: returns `true` when `Text` with whitespace stripped is non-empty, has a length divisible by `4`, and uses only the standard base64 alphabet with at most two trailing `=` padding characters.
 *
 * ## Limits
 *
 * - This is a text-shape heuristic, not a decode: it rejects unpadded base64 and base64url, and accepts any padded alphabet-shaped text.
 * - Callers that need the bytes must still run `DecodeBase64` and handle `undefined`.
 */

/** Whether `Text` looks like padded standard base64. */
export default (Text: string): boolean => {

	const Compact = Text.replace(/\s+/g, "");

	return (
		Compact.length > 0 &&
		Compact.length % 4 === 0 &&
		/^[A-Za-z0-9+/]+={0,2}$/.test(Compact)
	);
};
