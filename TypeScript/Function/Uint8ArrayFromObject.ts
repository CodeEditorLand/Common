import type Interface from "../Interface/Uint8ArrayFromObject.js";

/**
 * @module Uint8ArrayFromObject
 *
 * Convert a JSON object whose keys are byte indices into a `Uint8Array`.
 *
 * The conversion is lossless or it refuses. A sparse key set, a non-canonical
 * numeric key and a value outside 0..255 each throw, because the previous
 * implementation silently compacted or coerced them:
 *
 *   `{ 0: 7, 2: 9 }`          became `[7, 9]`      - the gap at 1 was lost
 *   `{ 0: 256, 1: -1 }`       became `[0, 255]`    - the values were clamped
 *
 * Both of those inputs reach a byte payload, so a silent answer is worse than
 * a refusal.
 */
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
