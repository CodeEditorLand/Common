/**
 * # Common/TypeScript/Function/EncodeBytesBase64.ts: base64-encodes bytes.
 *
 * @module EncodeBytesBase64
 *
 * ## Contract
 *
 * - `default(Bytes) -> string`: encodes exactly the bytes covered by the `Uint8Array` view (honouring `byteOffset` and `byteLength`) as padded standard RFC 4648 base64.
 * - Uses Node's `Buffer` when `globalThis.Buffer.from` is a function, otherwise `globalThis.btoa` in `0x2000`-byte chunks.
 * - Throws `Error("Common:BufferCodec:Base64Unavailable")` when neither codec exists; callers that need a fallback value catch it.
 *
 * ## Limits
 *
 * - Accepts a `Uint8Array` (including a Node `Buffer`); other buffer-shaped values go through `BufferBytes` first.
 */

/** Base64-encodes bytes (`Buffer` when available, else `btoa`). */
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

	throw new Error("Common:BufferCodec:Base64Unavailable");
};
