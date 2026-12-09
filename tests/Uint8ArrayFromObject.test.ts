/**
 * Uint8ArrayFromObject - lossless byte conversion.
 *
 * The old implementation compacted sparse keys and coerced out-of-range
 * values. Each case below is one of those silent changes, now a refusal.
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
