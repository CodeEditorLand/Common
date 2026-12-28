/**
 * # Common/TypeScript/Function/DecodeBase64.ts: decodes one base64 string into bytes.
 *
 * @module DecodeBase64
 *
 * ## Contract
 *
 * - `default(Text) -> Uint8Array | undefined`: strips all whitespace and accepts standard RFC 4648 base64 with optional `=` padding, returning the decoded bytes.
 * - Returns `undefined` for non-base64 characters, malformed padding, or a body whose length is `1 mod 4`.
 * - Uses Node's `Buffer` when `globalThis.Buffer.from` is a function, otherwise `globalThis.atob`; both paths return the same bytes for accepted input.
 * - An empty or whitespace-only string decodes to an empty `Uint8Array`.
 *
 * ## Limits
 *
 * - Base64url (`-`, `_`) is not accepted.
 * - Returns `undefined` when neither codec exists; callers that need an error throw their own.
 */

/** Decodes one base64 string into bytes (`undefined` when invalid or unsupported). */
export default (Text: string): Uint8Array | undefined => {

	if (typeof Text !== "string") return undefined;

	const Compact = Text.replace(/\s+/g, "");

	if (!/^[A-Za-z0-9+/]*={0,2}$/.test(Compact)) return undefined;

	const Padding = Compact.endsWith("==") ? 2 : Compact.endsWith("=") ? 1 : 0;

	const Body =
		Padding > 0 ? Compact.slice(0, Compact.length - Padding) : Compact;

	if (Body.length % 4 === 1) return undefined;

	if (Padding > 0 && (Body.length + Padding) % 4 !== 0) return undefined;

	const Needed = (4 - (Body.length % 4)) % 4;

	const Padded = Body + "=".repeat(Needed);

	const NodeBuffer = (globalThis as any).Buffer;

	if (typeof NodeBuffer?.from === "function") {
		try {
			return new Uint8Array(NodeBuffer.from(Padded, "base64"));
		} catch {
			/* swallow-policy: justified expected decoder failure; caller falls back */
			return undefined;
		}
	}

	const Atob = (globalThis as any).atob;

	if (typeof Atob === "function") {
		try {
			const Binary = Atob(Padded);

			const Decoded = new Uint8Array(Binary.length);

			for (let Index = 0; Index < Binary.length; Index += 1) {
				Decoded[Index] = Binary.charCodeAt(Index);
			}

			return Decoded;
		} catch {
			/* swallow-policy: justified expected decoder failure; caller falls back */
			return undefined;
		}
	}

	return undefined;
};
