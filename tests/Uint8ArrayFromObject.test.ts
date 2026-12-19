/**
 * # Common/tests/Uint8ArrayFromObject.test.ts: lossless byte conversion contract tests.
 *
 * @module Common/tests/Uint8ArrayFromObject.test
 *
 * ## Contract
 *
 * - `Uint8ArrayFromObject({ 0: 7, 1: 9, 2: 255 }) -> Uint8Array` `[7, 9, 255]`; `{}` -> length `0`.
 * - Refuses a sparse key set, a key set not starting at zero, a value above `255`, a negative value, a fractional value, a non-canonical numeric key, a non-numeric key, and a string value (mechanism: `RangeError` rejection).
 * - `MUST` run under `vitest`, importing `TypeScript/Function/Uint8ArrayFromObject.ts`.
 *
 * ## Limits
 *
 * - Does not assert error message text, only the `RangeError` class.
 * - Does not test nested objects, arrays, `null`, or non-integer numeric keys beyond `"00"` and `"a"`.
 */

import { describe, expect, it } from "vitest";

import Uint8ArrayFromObject from "../TypeScript/Function/Uint8ArrayFromObject.js";

describe("Uint8ArrayFromObject", () => {
	it("converts a dense object", async () => {
		const Bytes = await Uint8ArrayFromObject({ 0: 7, 1: 9, 2: 255 });

		expect(Array.from(Bytes)).toEqual([7, 9, 255]);
	});

	it("accepts an empty object", async () => {
		const Bytes = await Uint8ArrayFromObject({});

		expect(Bytes.length).toBe(0);
	});

	it("refuses a sparse key set", async () => {
		await expect(Uint8ArrayFromObject({ 0: 7, 2: 9 })).rejects.toThrow(
			RangeError,
		);
	});

	it("refuses a key set that does not start at zero", async () => {
		await expect(Uint8ArrayFromObject({ 1: 7, 2: 9 })).rejects.toThrow(
			RangeError,
		);
	});

	it("refuses a value above 255", async () => {
		await expect(Uint8ArrayFromObject({ 0: 256 })).rejects.toThrow(
			RangeError,
		);
	});

	it("refuses a negative value", async () => {
		await expect(Uint8ArrayFromObject({ 0: -1 })).rejects.toThrow(
			RangeError,
		);
	});

	it("refuses a fractional value", async () => {
		await expect(Uint8ArrayFromObject({ 0: 2.5 })).rejects.toThrow(
			RangeError,
		);
	});

	it("refuses a non-canonical numeric key", async () => {
		await expect(Uint8ArrayFromObject({ "00": 1, "1": 2 })).rejects.toThrow(
			RangeError,
		);
	});

	it("refuses a non-numeric key", async () => {
		await expect(Uint8ArrayFromObject({ a: 1 })).rejects.toThrow(
			RangeError,
		);
	});

	it("refuses a string value", async () => {
		await expect(Uint8ArrayFromObject({ 0: "7" })).rejects.toThrow(
			RangeError,
		);
	});
});
