/**
 * # Common/tests/Boundary.test.ts: shared boundary runtime contract, property and fuzz tests.
 *
 * @module Common/tests/Boundary.test
 *
 * ## Contract
 *
 * - `EncodeBoundaryJSON`/`DecodeBoundaryJSON` round-trip every JSON value and
 *   reject depth, byte, node and forbidden-key violations with typed codes.
 * - `ExpectRecord` enforces the unknown-field policy (`Reject`, `Strip`,
 *   `Keep`), requires plain objects and refuses prototype-pollution keys.
 * - `ExpectJSON` clones into fresh own data properties so a `__proto__` key
 *   can never mutate a prototype, even when the forbidden-key guard is off.
 * - Random valid JSON round-trips; random/truncated/mutated text and hostile
 *   non-JSON values never make the decoder throw.
 *
 * ## Limits
 *
 * - The fuzz generators are deterministic pseudo-random (no external seed), so
 *   failures are reproducible from the fixed seed in this file.
 * - Does not exercise Hosted Rust or generated contract codecs; the Rust twin
 *   is tested in `Substrate/Hosted/Test/Boundary.rs`.
 */

import { describe, expect, it } from "vitest";

import {
	BoundaryError,
	CheckBoundaryJSON,
	DecodeBoundaryJSON,
	DefaultBoundaryLimit,
	EncodeBoundaryJSON,
	ExpectArray,
	ExpectBoolean,
	ExpectJSON,
	ExpectNumber,
	ExpectRecord,
	ExpectString,
	FailBoundary,
	IsBoundaryError,
	ResolveBoundaryLimit,
	type JSONValue,
} from "../TypeScript/Function/Boundary.js";

const CaptureError = (Action: () => unknown): BoundaryError => {
	try {
		Action();
	} catch (Error) {
		expect(IsBoundaryError(Error)).toBe(true);

		return Error as BoundaryError;
	}

	throw new Error("expected a BoundaryError");
};

const CreateRandom = (Seed: number): (() => number) => {
	let State = Seed >>> 0;

	return () => {
		State = (Math.imul(State, 1664525) + 1013904223) >>> 0;

		return State / 0x100000000;
	};
};

const RandomJSON = (Next: () => number, Depth: number): JSONValue => {
	const Pick = Math.floor(Next() * (Depth <= 0 ? 5 : 8));

	if (Pick === 0) return null;

	if (Pick === 1) return Next() < 0.5;

	if (Pick === 2) return Math.floor((Next() - 0.5) * 1_000_000);

	if (Pick === 3)
		return ["", "a", "héllo", "😀", '"\\\n'][Math.floor(Next() * 5)]!;

	if (Pick === 4) return Next() * 1000;

	if (Pick === 5) {
		return Array.from({ length: Math.floor(Next() * 5) }, () =>
			RandomJSON(Next, Depth - 1),
		);
	}

	const Out: { [Key: string]: JSONValue } = {};

	const Count = Math.floor(Next() * 5);

	for (let Index = 0; Index < Count; Index += 1) {
		Out[`k${Index}`] = RandomJSON(Next, Depth - 1);
	}

	return Out;
};

describe("Boundary encode/decode", () => {
	it("round-trips representative JSON values through UTF-8 text", () => {
		const Samples: JSONValue[] = [
			null,
			true,
			false,
			0,
			-12.5,
			"",
			'héllo 😀 " \\ \n',
			[1, "two", null, { Nested: [true, false] }],
			{ a: 1, b: [2, 3], c: { d: "e" } },
		];

		for (const Sample of Samples) {
			expect(DecodeBoundaryJSON(EncodeBoundaryJSON(Sample))).toEqual({
				Accept: true,
				Value: Sample,
			});
		}
	});

	it("rejects non-finite numbers, undefined, functions, bigint, sparse holes and cycles", () => {
		expect(CaptureError(() => EncodeBoundaryJSON(Number.NaN)).Code).toBe(
			"NonFiniteNumber",
		);

		expect(CaptureError(() => EncodeBoundaryJSON(Infinity)).Code).toBe(
			"NonFiniteNumber",
		);

		expect(
			CaptureError(() => EncodeBoundaryJSON({ a: undefined })).Code,
		).toBe("InvalidType");

		expect(CaptureError(() => EncodeBoundaryJSON(() => 1)).Code).toBe(
			"InvalidType",
		);

		expect(CaptureError(() => EncodeBoundaryJSON(1n)).Code).toBe(
			"InvalidType",
		);

		// eslint-disable-next-line no-sparse-arrays
		expect(CaptureError(() => EncodeBoundaryJSON([1, , 3])).Code).toBe(
			"InvalidType",
		);

		const Cyclic: Record<string, unknown> = {};

		Cyclic["Self"] = Cyclic;

		expect(CaptureError(() => EncodeBoundaryJSON(Cyclic)).Code).toBe(
			"Cycle",
		);
	});

	it("enforces byte, depth, node and string limits with typed diagnostics", () => {
		const SizeLimited = DecodeBoundaryJSON("1234567890", { MaxBytes: 4 });

		expect(SizeLimited.Accept).toBe(false);

		if (!SizeLimited.Accept) {
			expect(SizeLimited.Diagnostic.Body).toEqual({
				Code: "SizeExceeded",
				Message: "JSON text is 10 bytes, exceeds limit 4",
				Path: "$",
			});
		}

		expect(DecodeBoundaryJSON('"😀"', { MaxBytes: 5 }).Accept).toBe(false);

		expect(DecodeBoundaryJSON('"😀"', { MaxBytes: 6 }).Accept).toBe(true);

		expect(DecodeBoundaryJSON("[[]]", { MaxDepth: 1 }).Accept).toBe(true);

		expect(DecodeBoundaryJSON("[[[]]]", { MaxDepth: 1 })).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "DepthExceeded", Path: "$[0][0]" } },
		});

		expect(DecodeBoundaryJSON("[1]", { MaxDepth: 1 }).Accept).toBe(true);

		expect(
			DecodeBoundaryJSON('{"a":{"b":1}}', { MaxNodes: 2 }),
		).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "NodeCountExceeded" } },
		});

		expect(
			CaptureError(() =>
				EncodeBoundaryJSON("abcd", { MaxStringLength: 3 }),
			).Code,
		).toBe("SizeExceeded");

		expect(
			CaptureError(() =>
				EncodeBoundaryJSON([1, 2], { MaxArrayLength: 1 }),
			).Code,
		).toBe("SizeExceeded");

		expect(
			CaptureError(() =>
				EncodeBoundaryJSON({ a: 1, b: 2 }, { MaxObjectKeys: 1 }),
			).Code,
		).toBe("SizeExceeded");

		expect(
			CaptureError(() => EncodeBoundaryJSON(1, { MaxBytes: 0 })).Code,
		).toBe("SizeExceeded");
	});

	it("normalizes limits and never throws from the decoder on malformed or hostile input", () => {
		expect(ResolveBoundaryLimit({ MaxDepth: 99999 }).Body.MaxDepth).toBe(
			1024,
		);

		expect(ResolveBoundaryLimit({ MaxBytes: -1 }).Body.MaxBytes).toBe(0);

		expect(
			ResolveBoundaryLimit({ UnknownFields: "Bogus" as never }).Body
				.UnknownFields,
		).toBe("Reject");

		expect(DecodeBoundaryJSON(undefined)).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "InvalidType" } },
		});

		expect(DecodeBoundaryJSON(42)).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "InvalidType" } },
		});

		expect(DecodeBoundaryJSON("{")).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "MalformedJSON" } },
		});

		expect(DecodeBoundaryJSON("")).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "MalformedJSON" } },
		});

		expect(DecodeBoundaryJSON('{"a":1} trailing')).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "MalformedJSON" } },
		});
	});

	it("rejects prototype-pollution keys at direct and nested levels and keeps Object.prototype clean", () => {
		expect(
			DecodeBoundaryJSON(
				'{"a":{"__proto__":{"polluted":true}},"constructor":1}',
			),
		).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "ForbiddenKey" } },
		});

		expect(({} as Record<string, unknown>)["polluted"]).toBeUndefined();

		expect(DecodeBoundaryJSON('{"__proto__":1}')).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "ForbiddenKey", Path: "$.__proto__" } },
		});

		expect(DecodeBoundaryJSON('{"constructor":1}')).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "ForbiddenKey" } },
		});

		expect(DecodeBoundaryJSON('{"prototype":1}')).toMatchObject({
			Accept: false,
			Diagnostic: { Body: { Code: "ForbiddenKey" } },
		});

		expect(
			DecodeBoundaryJSON('{"__proto__":1}', { ForbiddenKeys: [] }),
		).toMatchObject({ Accept: true });

		const Value = ExpectJSON(
			JSON.parse('{"__proto__":{"polluted":true}}'),

			"$",

			{ ForbiddenKeys: [] },
		);

		expect(Object.getPrototypeOf(Value)).toBe(Object.prototype);

		expect(Object.prototype.hasOwnProperty.call(Value, "__proto__")).toBe(
			true,
		);

		expect(({} as Record<string, unknown>)["polluted"]).toBeUndefined();
	});

	it("clones parsed values into detached plain data", () => {
		const Source = { a: [1, { b: "c" }] };

		const Cloned = ExpectJSON(Source);

		expect(Cloned).toEqual(Source);

		expect(Cloned).not.toBe(Source);

		expect((Cloned as { a: unknown[] }).a).not.toBe(Source.a);
	});

	it("checks already-parsed JSON and reports typed errors", () => {
		expect(() => CheckBoundaryJSON({ a: [1, 2] })).not.toThrow();

		const Error = CaptureError(() =>
			CheckBoundaryJSON({ a: Number.NaN }, "Root"),
		);

		expect(Error.Code).toBe("NonFiniteNumber");

		expect(Error.Path).toBe("Root.a");

		expect(Error.toDiagnostic().Body).toEqual({
			Code: "NonFiniteNumber",
			Message: Error.message,
			Path: "Root.a",
		});

		expect(Error.Row.Body.Code).toBe("NonFiniteNumber");

		expect(Error.message.startsWith("Root.a: ")).toBe(true);

		expect(Error.TaxonomyCode()).toBe("common.serialization.failed");
	});
});

describe("Boundary record and primitive checks", () => {
	it("enforces unknown-field policy Reject, Strip and Keep", () => {
		const Input = { Extra: 2, Known: 1 };

		expect(
			CaptureError(() => ExpectRecord(Input, "DTO", ["Known"])).Code,
		).toBe("UnknownField");

		expect(
			ExpectRecord(Input, "DTO", ["Known"], { UnknownFields: "Strip" }),
		).toEqual({ Known: 1 });

		expect(
			ExpectRecord(Input, "DTO", ["Known"], { UnknownFields: "Keep" }),
		).toEqual(Input);

		expect(ExpectRecord(Input, "DTO")).toEqual(Input);
	});

	it("requires plain objects and guards forbidden keys even when they are listed", () => {
		expect(CaptureError(() => ExpectRecord([], "DTO")).Message).toContain(
			"expected an object",
		);

		expect(CaptureError(() => ExpectRecord(null, "DTO")).Message).toContain(
			"expected an object",
		);

		class Instance {
			Known = 1;
		}

		expect(
			CaptureError(() => ExpectRecord(new Instance(), "DTO")).Message,
		).toContain("expected a plain object");

		expect(
			ExpectRecord(Object.create(null) as Record<string, unknown>, "DTO"),
		).toEqual({});

		expect(
			CaptureError(() =>
				ExpectRecord(JSON.parse('{"__proto__":{}}'), "DTO", [
					"__proto__",
				]),
			).Code,
		).toBe("ForbiddenKey");

		expect(
			CaptureError(() => ExpectRecord({ constructor: 1 }, "DTO")).Code,
		).toBe("ForbiddenKey");
	});

	it("checks primitives with stable error codes and paths", () => {
		expect(ExpectArray([1], "A")).toEqual([1]);

		expect(ExpectString("s", "S")).toBe("s");

		expect(ExpectNumber(1.5, "N")).toBe(1.5);

		expect(ExpectBoolean(true, "B")).toBe(true);

		expect(CaptureError(() => ExpectArray({}, "A")).Path).toBe("A");

		expect(CaptureError(() => ExpectString(1, "S")).Message).toContain(
			"expected a string",
		);

		expect(
			CaptureError(() => ExpectNumber(Number.POSITIVE_INFINITY, "N"))
				.Code,
		).toBe("NonFiniteNumber");

		expect(
			CaptureError(() => ExpectBoolean("true", "B")).Message,
		).toContain("expected a boolean");

		expect(
			CaptureError(() =>
				FailBoundary("P", "bad", "MissingField"),
			).toDiagnostic(),
		).toMatchObject({
			Body: {
				Code: "MissingField",
				Message: "P: bad",
				Path: "P",
			},
		});

		expect(DefaultBoundaryLimit.Body.ForbiddenKeys).toContain("__proto__");
	});
});

describe("Boundary property and fuzz", () => {
	it("round-trips 300 random JSON values and survives 1500 random or mutated texts", () => {
		const Next = CreateRandom(0x5eed1234);

		for (let Iteration = 0; Iteration < 300; Iteration += 1) {
			const Sample = RandomJSON(Next, 4);

			const Decoded = DecodeBoundaryJSON(EncodeBoundaryJSON(Sample));

			expect(Decoded.Accept).toBe(true);

			if (Decoded.Accept) expect(Decoded.Value).toEqual(Sample);
		}

		const Alphabet = '{}[],:"\\0123456789abcdefghijklmnopqrstuvwxyz \n\t';

		for (let Iteration = 0; Iteration < 1500; Iteration += 1) {
			const Length = Math.floor(Next() * 48);

			let Text = "";

			for (let Index = 0; Index < Length; Index += 1) {
				Text += Alphabet[Math.floor(Next() * Alphabet.length)]!;
			}

			const Result = DecodeBoundaryJSON(Text, {
				MaxDepth: 16,
				MaxNodes: 200,
			});

			expect(typeof Result.Accept).toBe("boolean");

			if (!Result.Accept) {
				expect(typeof Result.Diagnostic.Body.Code).toBe("string");

				expect(typeof Result.Diagnostic.Body.Path).toBe("string");
			}
		}

		for (let Iteration = 0; Iteration < 400; Iteration += 1) {
			const Text = EncodeBoundaryJSON(RandomJSON(Next, 3));

			const Cut = Math.floor(Next() * (Text.length + 1));

			expect(
				typeof DecodeBoundaryJSON(
					Text.slice(0, Cut) +
						Alphabet[Math.floor(Next() * Alphabet.length)]!,

					{
						MaxDepth: 16,
						MaxNodes: 200,
					},
				).Accept,
			).toBe("boolean");
		}
	});
});
