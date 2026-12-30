/**
 * # Common/TypeScript/Function/Uint8ArrayFromObject.ts: lossless conversion of a byte-index object to `Uint8Array`.
 *
 * @module Uint8ArrayFromObject
 *
 * ## Contract
 *
 * - `default(Object) -> Promise<Uint8Array>`: converts a JSON object whose keys are byte indices into a `Uint8Array` whose length is the input's entry count.
 * - `MUST` be dense and canonical: every key is an integer in `0..Length-1` whose `String(Index) === Key`, and every value is an integer in `0..255`.
 * - Refuses a sparse key, a non-canonical key (`"00"`, `" 0"`), a non-integer or out-of-range index, and a non-byte value: throws `RangeError` (mechanism: explicit `RangeError` checks).
 * - `MUST` be lossless: each byte is written at its own index, with no compaction or clamping.
 *
 * ## Limits
 *
 * - Accepts only own enumerable string-keyed entries; inherited properties and symbol keys are ignored.
 * - An empty object yields an empty `Uint8Array`.
 * - The async signature is for interface conformance only; the body has no `await`.
 *
 * Because: a silent answer reaches a byte payload, so refusal beats compaction (`{ 0: 7, 2: 9 }` -> `[7, 9]`) or clamping (`{ 0: 256, 1: -1 }` -> `[0, 255]`).
 */

import type Interface from "../Interface/Uint8ArrayFromObject.js";

/** Converts a dense canonical byte-index object into a `Uint8Array`. */
export default (async (...[_Object]) => {
	const Entries = Object.entries(_Object as Record<string, unknown>);

	const Length = Entries.length;

	const Bytes = new Uint8Array(Length);

	for (const [Key, Value] of Entries) {
		const Index = Number(Key);

		if (!Number.isInteger(Index) || Index < 0 || Index >= Length)

			throw new RangeError(
				`Uint8ArrayFromObject: key ${Key} is not a dense index in 0..${Length - 1}`,
			);

		// Two different spellings can name one index (`"0"`, `"00"`, `" 0"`).
		// Only the canonical spelling is accepted, so a duplicate alias cannot
		// overwrite an earlier byte.
		if (String(Index) !== Key)

			throw new RangeError(
				`Uint8ArrayFromObject: key ${Key} is not canonical (reads as ${Index})`,
			);

		if (
			typeof Value !== "number" ||
			!Number.isInteger(Value) ||
			Value < 0 ||
			Value > 255
		)

			throw new RangeError(
				`Uint8ArrayFromObject: value at ${Key} is not a byte`,
			);

		Bytes[Index] = Value;
	}

	return Bytes;
}) satisfies Interface as Interface;
