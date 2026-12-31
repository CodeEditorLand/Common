/**
 * # Common/TypeScript/Function/Digest.ts: one digest owner for FNV-1a 32/64-bit and SHA-256.
 *
 * @module Function/Digest
 *
 * ## Contract
 *
 * - `DigestFNV1a32(Bytes, Limit?) -> string`: lowercase 8-character FNV-1a
 *   32-bit hex digest over at most the first `Limit` bytes (the whole array
 *   when omitted); offset basis `0x811c9dc5`, prime `0x01000193`.
 * - `DigestFNV1a64(Bytes, Limit?) -> string`: lowercase 16-character FNV-1a
 *   64-bit hex digest over the same bounded prefix; offset basis
 *   `0xcbf29ce484222325`, prime `0x00000100000001b3`.
 * - `DigestSHA256(Bytes) -> Promise<string>`: lowercase 64-character SHA-256
 *   hex digest through Web Crypto `crypto.subtle.digest`.
 * - `DigestSHA256Text(Text) -> Promise<string>`: SHA-256 of the UTF-8 encoding
 *   of `Text`.
 * - `MUST` produce the same text for the same input on every call.
 * - Atom classification: every digest function returns a lowercase hexadecimal string atom; provenance rows carry it in the canonical `Origin` slot (`Upstream_Digest`/`Certificate`) rather than a parallel row.
 *
 * ## Limits
 *
 * - FNV is non-cryptographic: use `DigestSHA256` for integrity and provenance.
 * - SHA-256 is asynchronous because Web Crypto is asynchronous; it requires a
 *   runtime with `globalThis.crypto.subtle`.
 */

const NormalizeLimit = (Length: number, Limit: number | undefined): number => {
	if (Limit === undefined || !Number.isFinite(Limit)) return Length;

	return Math.min(Length, Math.max(0, Math.floor(Limit)));
};

/** Lowercase 8-character FNV-1a 32-bit hex digest of a bounded byte prefix. */
export const DigestFNV1a32 = (
	Bytes: Uint8Array,

	Limit?: number,
): string => {
	const End = NormalizeLimit(Bytes.length, Limit);

	let Hash = 0x811c9dc5;

	for (let Index = 0; Index < End; Index += 1) {
		Hash ^= Bytes[Index]!;

		Hash = Math.imul(Hash, 0x01000193) >>> 0;
	}

	return Hash.toString(16).padStart(8, "0");
};

/** Lowercase 16-character FNV-1a 64-bit hex digest of a bounded byte prefix. */
export const DigestFNV1a64 = (
	Bytes: Uint8Array,

	Limit?: number,
): string => {
	const End = NormalizeLimit(Bytes.length, Limit);

	let Hash = 0xcbf29ce484222325n;

	for (let Index = 0; Index < End; Index += 1) {
		Hash ^= BigInt(Bytes[Index]!);

		Hash = BigInt.asUintN(64, Hash * 0x100000001b3n);
	}

	return Hash.toString(16).padStart(16, "0");
};

/** Lowercase 64-character SHA-256 hex digest of bytes. */
export const DigestSHA256 = async (Bytes: Uint8Array): Promise<string> => {
	const Subtle = globalThis.crypto?.subtle;

	if (!Subtle) {
		throw new Error("DigestSHA256 requires Web Crypto subtle");
	}

	return Array.from(
		new Uint8Array(await Subtle.digest("SHA-256", new Uint8Array(Bytes))),

		(Byte) => Byte.toString(16).padStart(2, "0"),
	).join("");
};

/** Lowercase 64-character SHA-256 hex digest of the UTF-8 encoding of `Text`. */
export const DigestSHA256Text = (Text: string): Promise<string> =>
	DigestSHA256(new TextEncoder().encode(Text));
