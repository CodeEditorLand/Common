/**
 * # Common/TypeScript/Function/DecodeBase64.ts: decodes one base64 string into bytes.
 *
 * @module DecodeBase64
 *
 * ## Contract
 *
 * - `default(Text) -> Uint8Array | undefined`: strips all whitespace and accepts standard RFC 4648 base64 with optional `=` padding, returning the decoded bytes.
 * - Returns `undefined` for non-base64 characters, malformed padding, or a body whose length is `1 mod 4`.
 * - Uses Node's `Buffer` when `globalThis.Buffer.from` is a function, otherwise `globalThis.atob`, otherwise a built-in pure-JS RFC 4648 decoder; every path returns the same bytes for accepted input and no ambient codec is required.
 * - An empty or whitespace-only string decodes to an empty `Uint8Array`.
 *
 * ## Limits
 *
 * - Base64url (`-`, `_`) is not accepted.
 */

/** RFC 4648 standard base64 alphabet. */
const Alphabet =
	"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/** Value of each alphabet character, built once for the pure-JS decoder. */
const Lookup = (() => {
	const Table = new Int16Array(128).fill(-1);

	for (let Index = 0; Index < Alphabet.length; Index += 1) {
		Table[Alphabet.charCodeAt(Index)] = Index;
	}

	return Table;
})();

/** Pure-JS RFC 4648 decoder for validated, padded input. */
function DecodeWithAlphabet(Padded: string, BodyLength: number): Uint8Array {
	const Decoded = new Uint8Array(Math.floor((BodyLength * 3) / 4));

	let Written = 0;

	for (let Index = 0; Index < Padded.length; Index += 4) {
		const First = Lookup[Padded.charCodeAt(Index)]!;

		const Second = Lookup[Padded.charCodeAt(Index + 1)]!;

		const ThirdCode = Padded.charCodeAt(Index + 2);

		const FourthCode = Padded.charCodeAt(Index + 3);

		const Third = ThirdCode === 61 ? 0 : Lookup[ThirdCode]!;

		const Fourth = FourthCode === 61 ? 0 : Lookup[FourthCode]!;

		const Triple = (First << 18) | (Second << 12) | (Third << 6) | Fourth;

		if (Written < Decoded.length)
			Decoded[Written++] = (Triple >> 16) & 0xff;

		if (Written < Decoded.length) Decoded[Written++] = (Triple >> 8) & 0xff;

		if (Written < Decoded.length) Decoded[Written++] = Triple & 0xff;
	}

	return Decoded;
}

/** Decodes one base64 string into bytes (`undefined` when invalid). */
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

	return DecodeWithAlphabet(Padded, Body.length);
};
