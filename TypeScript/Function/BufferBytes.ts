/**
 * # Common/TypeScript/Function/BufferBytes.ts: extracts bytes from one buffer-shaped value.
 *
 * @module BufferBytes
 *
 * ## Contract
 *
 * - `default(Value) -> Uint8Array | undefined`: accepts a base64 string, `ArrayBuffer`, typed-array view (including Node `Buffer`), byte number array, or a record carrying `buffer`, `base64`, `data` or `bytes`.
 * - A record is probed in that order; a nested record is followed recursively and a string field is base64-decoded through `DecodeBase64`.
 * - Returns `undefined` for `null`, `undefined`, invalid base64, non-byte arrays, unknown records and primitives.
 *
 * ## Limits
 *
 * - Views are returned as a `Uint8Array` over the same memory (not copied).
 * - A plain object with only numeric string keys (`{"0": 1}`) is not treated as a byte map here.
 * - Atom classification: bytes are a slot payload atom (`Uint8Array`); this
 *   boundary returns no Container row.
 */

import DecodeBase64 from "./DecodeBase64.js";

/** Extracts bytes from one buffer-shaped value. */
export default function BufferBytes(Value: unknown): Uint8Array | undefined {
	if (Value === null || Value === undefined) return undefined;

	if (typeof Value === "string") return DecodeBase64(Value);

	if (typeof ArrayBuffer !== "undefined" && Value instanceof ArrayBuffer) {
		return new Uint8Array(Value);
	}

	if (ArrayBuffer.isView(Value)) {
		return new Uint8Array(
			Value.buffer,

			Value.byteOffset,

			Value.byteLength,
		);
	}

	if (Array.isArray(Value)) {
		if (Value.every((Each) => typeof Each === "number")) {
			return Uint8Array.from(Value as number[]);
		}

		return undefined;
	}

	if (typeof Value === "object") {
		const Record = Value as Record<string, unknown>;

		if (Record["buffer"] !== undefined) {
			const FromBuffer = BufferBytes(Record["buffer"]);

			if (FromBuffer) return FromBuffer;
		}

		if (typeof Record["base64"] === "string") {
			return DecodeBase64(Record["base64"]);
		}

		if (typeof Record["data"] === "string") {
			return DecodeBase64(Record["data"]);
		}

		if (Record["data"] !== undefined) {
			const FromData = BufferBytes(Record["data"]);

			if (FromData) return FromData;
		}

		if (typeof Record["bytes"] === "string") {
			return DecodeBase64(Record["bytes"]);
		}

		if (Record["bytes"] !== undefined) {
			const FromBytes = BufferBytes(Record["bytes"]);

			if (FromBytes) return FromBytes;
		}
	}

	return undefined;
}
