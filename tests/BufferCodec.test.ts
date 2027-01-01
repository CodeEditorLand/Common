/**
 * # Common/tests/BufferCodec.test.ts: base64 and buffer-byte codec contract tests.
 *
 * @module Common/tests/BufferCodec.test
 *
 * ## Contract
 *
 * - `DecodeBase64` returns identical bytes through the Node `Buffer` path, the `atob` path and the pure-JS fallback, tolerates whitespace, accepts optional padding, and returns `undefined` for invalid input.
 * - `EncodeBytesBase64` returns identical padded base64 through the Node `Buffer` path, the `btoa` path and the pure-JS fallback, honours view offsets and round-trips every byte value without any ambient codec.
 * - `BufferBytes` extracts bytes from strings, `ArrayBuffer`, views, byte arrays and buffer-shaped records, and returns `undefined` for unsupported input.
 * - `LooksBase64` accepts only non-empty padded standard base64 after whitespace stripping.
 * - `MUST` restore every stubbed global after each test.
 *
 * ## Limits
 *
 * - Does not assert base64url support (it is intentionally rejected) or encode non-`Uint8Array` values directly.
 */

import { afterEach, describe, expect, it, vi } from "vitest";

import BufferBytes from "../TypeScript/Function/BufferBytes.js";
import DecodeBase64 from "../TypeScript/Function/DecodeBase64.js";
import EncodeBytesBase64 from "../TypeScript/Function/EncodeBytesBase64.js";
import LooksBase64 from "../TypeScript/Function/LooksBase64.js";

const HelloBytes = [104, 101, 108, 108, 111];

afterEach(() => {
	vi.unstubAllGlobals();
});

describe("DecodeBase64", () => {
	it("decodes padded, unpadded and whitespace-separated standard base64 with Node Buffer", () => {
		expect(Array.from(DecodeBase64("aGVsbG8=")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("aGVsbG8")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("aGVs\n bG8=\t")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("")!)).toEqual([]);

		expect(Array.from(DecodeBase64(" \n\t")!)).toEqual([]);
	});

	it("returns the same bytes through the atob path when Buffer is unavailable", () => {
		vi.stubGlobal("Buffer", undefined);

		expect(Array.from(DecodeBase64("aGVsbG8=")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("aGVsbG8")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("aGVs\r\nbG8=")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("AA==")!)).toEqual([0]);

		expect(Array.from(DecodeBase64("AAA=")!)).toEqual([0, 0]);

		expect(Array.from(DecodeBase64("AAAA")!)).toEqual([0, 0, 0]);
	});

	it("returns undefined for invalid input on both codec paths", () => {
		const Invalid = [
			"not base64!",

			"A",

			"AA=",

			"AA===",

			"aGVsbG8==",

			"_-4=",
		];

		for (const Text of Invalid) {
			expect(DecodeBase64(Text), `Buffer path: ${Text}`).toBeUndefined();
		}

		vi.stubGlobal("Buffer", undefined);

		for (const Text of Invalid) {
			expect(DecodeBase64(Text), `atob path: ${Text}`).toBeUndefined();
		}
	});

	it("decodes identical bytes through the pure-JS fallback when neither Buffer nor atob exists", () => {
		vi.stubGlobal("Buffer", undefined);

		vi.stubGlobal("atob", undefined);

		expect(Array.from(DecodeBase64("aGVsbG8=")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("aGVsbG8")!)).toEqual(HelloBytes);

		expect(Array.from(DecodeBase64("AA==")!)).toEqual([0]);

		expect(Array.from(DecodeBase64("AAA=")!)).toEqual([0, 0]);

		expect(Array.from(DecodeBase64("AAAA")!)).toEqual([0, 0, 0]);

		expect(Array.from(DecodeBase64("")!)).toEqual([]);

		for (const Text of [
			"not base64!",

			"A",

			"AA=",

			"AA===",

			"aGVsbG8==",

			"_-4=",
		]) {
			expect(DecodeBase64(Text), `pure-JS path: ${Text}`).toBeUndefined();
		}
	});
});

describe("EncodeBytesBase64", () => {
	it("encodes with Node Buffer and with the btoa fallback", () => {
		const Bytes = new Uint8Array(HelloBytes);

		expect(EncodeBytesBase64(Bytes)).toBe("aGVsbG8=");

		vi.stubGlobal("Buffer", undefined);

		expect(EncodeBytesBase64(Bytes)).toBe("aGVsbG8=");

		expect(EncodeBytesBase64(new Uint8Array(0))).toBe("");
	});

	it("honours view offsets and round-trips every byte value", () => {
		const All = Uint8Array.from({ length: 256 }, (_, Index) => Index);

		const ExpectedAll = Buffer.from(All).toString("base64");

		const View = All.subarray(10, 20);

		const ExpectedView = Buffer.from(All.slice(10, 20)).toString("base64");

		expect(EncodeBytesBase64(All)).toBe(ExpectedAll);

		expect(EncodeBytesBase64(View)).toBe(ExpectedView);

		expect(Array.from(DecodeBase64(EncodeBytesBase64(All))!)).toEqual(
			Array.from(All),
		);

		vi.stubGlobal("Buffer", undefined);

		expect(EncodeBytesBase64(All)).toBe(ExpectedAll);

		expect(EncodeBytesBase64(View)).toBe(ExpectedView);
	});

	it("chunks large inputs on the btoa path", () => {
		const Large = Uint8Array.from(
			{ length: 20000 },

			(_, Index) => Index & 0xff,
		);

		const Expected = Buffer.from(Large).toString("base64");

		vi.stubGlobal("Buffer", undefined);

		expect(EncodeBytesBase64(Large)).toBe(Expected);
	});

	it("encodes identical padded base64 through the pure-JS fallback when neither Buffer nor btoa exists", () => {
		const All = Uint8Array.from({ length: 256 }, (_, Index) => Index);

		const ExpectedAll = Buffer.from(All).toString("base64");

		const ExpectedView = Buffer.from(All.slice(10, 20)).toString("base64");

		const Large = Uint8Array.from(
			{ length: 20000 },

			(_, Index) => Index & 0xff,
		);

		const ExpectedLarge = Buffer.from(Large).toString("base64");

		vi.stubGlobal("Buffer", undefined);

		vi.stubGlobal("btoa", undefined);

		expect(EncodeBytesBase64(new Uint8Array([1]))).toBe("AQ==");

		expect(EncodeBytesBase64(new Uint8Array(0))).toBe("");

		expect(EncodeBytesBase64(All)).toBe(ExpectedAll);

		expect(EncodeBytesBase64(All.subarray(10, 20))).toBe(ExpectedView);

		expect(EncodeBytesBase64(Large)).toBe(ExpectedLarge);
	});
});

describe("BufferBytes", () => {
	it("extracts bytes from base64 strings and rejects invalid strings", () => {
		expect(Array.from(BufferBytes("aGVsbG8=")!)).toEqual(HelloBytes);

		expect(Array.from(BufferBytes("aGVs\nbG8=")!)).toEqual(HelloBytes);

		expect(BufferBytes("not base64!")).toBeUndefined();
	});

	it("extracts bytes from ArrayBuffer, typed-array views and byte arrays", () => {
		const Source = Uint8Array.from([0, 1, 2, 3, 4]);

		expect(Array.from(BufferBytes(Source.subarray(1, 4))!)).toEqual([
			1, 2, 3,
		]);

		expect(Array.from(BufferBytes(Source.buffer)!)).toEqual([
			0, 1, 2, 3, 4,
		]);

		expect(
			Array.from(BufferBytes(new DataView(Source.buffer, 2, 2))!),
		).toEqual([2, 3]);

		expect(Array.from(BufferBytes([4, 5, 6])!)).toEqual([4, 5, 6]);

		expect(Array.from(BufferBytes(Buffer.from([7, 8]))!)).toEqual([7, 8]);

		expect(BufferBytes(["4", "5"])).toBeUndefined();
	});

	it("extracts bytes from buffer-shaped records in probe order", () => {
		expect(Array.from(BufferBytes({ buffer: [4, 5] })!)).toEqual([4, 5]);

		expect(Array.from(BufferBytes({ base64: "aGk=" })!)).toEqual([
			104, 105,
		]);

		expect(Array.from(BufferBytes({ data: "aGk=" })!)).toEqual([104, 105]);

		expect(Array.from(BufferBytes({ data: new Uint8Array([6]) })!)).toEqual(
			[6],
		);

		expect(Array.from(BufferBytes({ bytes: "aGk=" })!)).toEqual([104, 105]);

		expect(Array.from(BufferBytes({ bytes: [7, 8] })!)).toEqual([7, 8]);

		expect(Array.from(BufferBytes({ buffer: { buffer: [9] } })!)).toEqual([
			9,
		]);

		expect(
			Array.from(BufferBytes({ base64: "aGk=", buffer: "invalid!" })!),
		).toEqual([104, 105]);

		expect(BufferBytes({})).toBeUndefined();
	});

	it("returns undefined for null, undefined and unsupported values", () => {
		expect(BufferBytes(null)).toBeUndefined();

		expect(BufferBytes(undefined)).toBeUndefined();

		expect(BufferBytes(42)).toBeUndefined();

		expect(BufferBytes(true)).toBeUndefined();
	});
});

describe("LooksBase64", () => {
	it("accepts non-empty padded standard base64 with optional whitespace", () => {
		expect(LooksBase64("aGVsbG8=")).toBe(true);

		expect(LooksBase64("aGVs\n bG8=")).toBe(true);

		expect(LooksBase64("AA==")).toBe(true);

		expect(LooksBase64("AAA=")).toBe(true);

		expect(LooksBase64("AAAA")).toBe(true);
	});

	it("rejects empty, unpadded, base64url and malformed text", () => {
		expect(LooksBase64("")).toBe(false);

		expect(LooksBase64(" \n\t")).toBe(false);

		expect(LooksBase64("aGVsbG8")).toBe(false);

		expect(LooksBase64("_-4=")).toBe(false);

		expect(LooksBase64("A===")).toBe(false);

		expect(LooksBase64("AA=A")).toBe(false);

		expect(LooksBase64("not base64!")).toBe(false);
	});
});
