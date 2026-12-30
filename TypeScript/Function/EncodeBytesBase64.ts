/**
 * # Common/TypeScript/Function/EncodeBytesBase64.ts: base64-encodes bytes.
 *
 * @module EncodeBytesBase64
 *
 * ## Contract
 *
 * - `default(Bytes) -> string`: encodes exactly the bytes covered by the `Uint8Array` view (honouring `byteOffset` and `byteLength`) as padded standard RFC 4648 base64.
 * - Uses Node's `Buffer` when `globalThis.Buffer.from` is a function, otherwise `globalThis.btoa` in `0x2000`-byte chunks, otherwise a built-in pure-JS RFC 4648 encoder; no ambient codec is required.
 *
 * ## Limits
 *
 * - Accepts a `Uint8Array` (including a Node `Buffer`); other buffer-shaped values go through `BufferBytes` first.
 */

/** RFC 4648 standard base64 alphabet. */
const Alphabet =
	"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/** Pure-JS padded RFC 4648 encoder for any byte view. */
function EncodeWithAlphabet(Bytes: Uint8Array): string {
	const Parts: string[] = [];

	for (let Index = 0; Index < Bytes.length; Index += 3) {
		const First = Bytes[Index]!;

		const HasSecond = Index + 1 < Bytes.length;

		const HasThird = Index + 2 < Bytes.length;

		const Second = HasSecond ? Bytes[Index + 1]! : 0;

		const Third = HasThird ? Bytes[Index + 2]! : 0;

		const Triple = (First << 16) | (Second << 8) | Third;

		Parts.push(
			Alphabet[(Triple >> 18) & 0x3f]! +
				Alphabet[(Triple >> 12) & 0x3f]! +
				(HasSecond ? Alphabet[(Triple >> 6) & 0x3f]! : "=") +
				(HasThird ? Alphabet[Triple & 0x3f]! : "="),
		);
	}

	return Parts.join("");
}

/** Base64-encodes bytes (`Buffer` when available, else `btoa`, else pure JS). */
export default (Bytes: Uint8Array): string => {
	const NodeBuffer = (globalThis as any).Buffer;

	if (typeof NodeBuffer?.from === "function") {
		return NodeBuffer.from(
			Bytes.buffer,

			Bytes.byteOffset,

			Bytes.byteLength,
		).toString("base64");
	}

	const Btoa = (globalThis as any).btoa;

	if (typeof Btoa === "function") {
		let Binary = "";

		const Chunk = 0x2000;

		for (let Offset = 0; Offset < Bytes.length; Offset += Chunk) {
			const Part = Bytes.subarray(Offset, Offset + Chunk);

			for (let Index = 0; Index < Part.length; Index += 1) {
				Binary += String.fromCharCode(Part[Index]!);
			}
		}

		return Btoa(Binary);
	}

	return EncodeWithAlphabet(Bytes);
};
