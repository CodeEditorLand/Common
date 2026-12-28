/**
 * # Common/tests/IdentityDigest.test.ts: typed identity, UUID/random, counter and digest gates.
 *
 * @module Common/tests/IdentityDigest.test
 *
 * ## Contract
 *
 * - Branded ID constructors preserve non-blank text, refuse blank text and
 *   parse non-strings as `undefined`; minted IDs and UUIDs are valid UUID v4.
 * - `CreateCorrelationIDMint` with an explicit salt mints deterministic,
 *   strictly increasing `<prefix>-<salt>-<n>` ids; default mints use one
 *   four-byte hex salt and monotonic counters.
 * - `CreateCounter` starts at zero, returns one on the first `Next` and tracks
 *   `Current`; `RandomBytes`/`RandomHex` return the requested lengths.
 * - `DigestFNV1a32` and `DigestFNV1a64` match standard FNV-1a vectors and
 *   respect the bounded-prefix `Limit`.
 * - `DigestSHA256` and `DigestSHA256Text` match standard SHA-256 vectors.
 *
 * ## Limits
 *
 * - Random minting tests assert shape and uniqueness, not random values.
 */

import { describe, expect, it } from "vitest";

import {
	CreateCorrelationID,
	CreateCorrelationIDMint,
	CreateCounter,
	CreateRequestID,
	CreateRunID,
	CreateSessionID,
	IsUUID,
	MintCorrelationID,
	MintRequestID,
	MintRunID,
	MintSessionID,
	MintUUID,
	ParseCorrelationID,
	ParseRequestID,
	ParseRunID,
	ParseSessionID,
	ParseUUID,
	RandomBytes,
	RandomHex,
	type CorrelationID,
	type RequestID,
	type RunID,
	type SessionID,
} from "../TypeScript/Function/Identity.js";

import {
	DigestFNV1a32,
	DigestFNV1a64,
	DigestSHA256,
	DigestSHA256Text,
} from "../TypeScript/Function/Digest.js";

import {
	CancelCommand,
	EmitCancel,
} from "../TypeScript/Function/EmitCancel.js";

describe("Common typed identity", () => {
	it("preserves text and refuses blank identifiers", () => {
		expect(ParseRequestID("req-1")).toBe("req-1");

		expect(ParseSessionID("session-1")).toBe("session-1");

		expect(ParseRunID("run-1")).toBe("run-1");

		expect(ParseCorrelationID("corr-1")).toBe("corr-1");

		expect(CreateRequestID("req-2")).toBe("req-2");

		expect(CreateSessionID("session-2")).toBe("session-2");

		expect(CreateRunID("run-2")).toBe("run-2");

		expect(CreateCorrelationID("corr-2")).toBe("corr-2");

		for (const Parse of [
			ParseRequestID,

			ParseSessionID,

			ParseRunID,

			ParseCorrelationID,
		]) {
			expect(Parse("")).toBeUndefined();

			expect(Parse("   ")).toBeUndefined();

			expect(Parse(17)).toBeUndefined();

			expect(Parse(null)).toBeUndefined();
		}

		expect(() => CreateRequestID(" ")).toThrow(TypeError);

		expect(() => CreateSessionID("")).toThrow(TypeError);

		expect(() => CreateRunID("  ")).toThrow(TypeError);

		expect(() => CreateCorrelationID("")).toThrow(TypeError);
	});

	it("keeps identifier kinds distinct at compile time", () => {
		const Request: RequestID = MintRequestID();

		const Session: SessionID = MintSessionID();

		const Run: RunID = MintRunID();

		const Correlation: CorrelationID = MintCorrelationID();

		// @ts-expect-error RequestID must not be assignable to SessionID.
		const WrongSession: SessionID = Request;

		// @ts-expect-error SessionID must not be assignable to RunID.
		const WrongRun: RunID = Session;

		// @ts-expect-error RunID must not be assignable to CorrelationID.
		const WrongCorrelation: CorrelationID = Run;

		expect([Request, Session, Run, Correlation]).toHaveLength(4);

		expect([WrongSession, WrongRun, WrongCorrelation]).toHaveLength(3);
	});

	it("mints distinct UUID v4 identifiers", () => {
		const Values = [
			MintUUID(),
			MintRequestID(),
			MintSessionID(),
			MintRunID(),
			MintCorrelationID(),
		];

		expect(new Set(Values).size).toBe(Values.length);

		for (const Value of Values) {
			expect(Value).toMatch(
				/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/,
			);

			expect(IsUUID(Value)).toBe(true);

			expect(ParseUUID(Value)).toBe(Value);
		}

		expect(IsUUID("not-a-uuid")).toBe(false);

		expect(IsUUID(42)).toBe(false);

		expect(ParseUUID("not-a-uuid")).toBeUndefined();
	});

	it("mints deterministic salted monotonic correlation ids with an explicit salt", () => {
		const Mint = CreateCorrelationIDMint("wind", "a1b2c3d4");

		expect(Mint()).toBe("wind-a1b2c3d4-1");

		expect(Mint()).toBe("wind-a1b2c3d4-2");

		expect(Mint()).toBe("wind-a1b2c3d4-3");
	});

	it("mints salted correlation ids with one shared hex salt", () => {
		const Mint = CreateCorrelationIDMint("sky");

		const First = Mint();

		const Second = Mint();

		expect(First).toMatch(/^sky-[0-9a-f]{8}-1$/);

		expect(Second).toMatch(/^sky-[0-9a-f]{8}-2$/);

		expect(First.slice(0, First.lastIndexOf("-"))).toBe(
			Second.slice(0, Second.lastIndexOf("-")),
		);
	});

	it("counts monotonically and returns requested random lengths", () => {
		const Counter = CreateCounter();

		expect(Counter.Current()).toBe(0);

		expect(Counter.Next()).toBe(1);

		expect(Counter.Next()).toBe(2);

		expect(Counter.Current()).toBe(2);

		const Started = CreateCounter(10);

		expect(Started.Next()).toBe(11);

		expect(RandomBytes(7)).toHaveLength(7);

		expect(RandomHex(4)).toMatch(/^[0-9a-f]{8}$/);

		expect(RandomHex()).toMatch(/^[0-9a-f]{8}$/);

		expect(() => RandomBytes(-1)).toThrow(RangeError);
	});
});

describe("Common digest owner", () => {
	it("matches standard FNV-1a 32-bit vectors", () => {
		const Encode = (Text: string): Uint8Array =>
			new TextEncoder().encode(Text);

		expect(DigestFNV1a32(Encode(""))).toBe("811c9dc5");

		expect(DigestFNV1a32(Encode("a"))).toBe("e40c292c");

		expect(DigestFNV1a32(Encode("foobar"))).toBe("bf9cf968");

		expect(DigestFNV1a32(Encode("foobar"))).toBe(
			DigestFNV1a32(Encode("foobar")),
		);

		expect(DigestFNV1a32(Encode("foobar"))).not.toBe(
			DigestFNV1a32(Encode("foobaz")),
		);
	});

	it("matches standard FNV-1a 64-bit vectors", () => {
		const Encode = (Text: string): Uint8Array =>
			new TextEncoder().encode(Text);

		expect(DigestFNV1a64(Encode(""))).toBe("cbf29ce484222325");

		expect(DigestFNV1a64(Encode("a"))).toBe("af63dc4c8601ec8c");

		expect(DigestFNV1a64(Encode("foobar"))).toBe("85944171f73967e8");

		expect(DigestFNV1a64(Encode("foobar"))).toBe(
			DigestFNV1a64(Encode("foobar")),
		);
	});

	it("fingerprints only the bounded prefix", () => {
		const Prefix = new Uint8Array([1, 2, 3, 4]);

		const Extended = new Uint8Array([1, 2, 3, 4, 5, 6]);

		expect(DigestFNV1a32(Prefix)).toBe(
			DigestFNV1a32(Extended, Prefix.length),
		);

		expect(DigestFNV1a64(Prefix)).toBe(
			DigestFNV1a64(Extended, Prefix.length),
		);

		expect(DigestFNV1a32(Extended, 0)).toBe("811c9dc5");

		expect(DigestFNV1a64(Extended, 0)).toBe("cbf29ce484222325");

		expect(DigestFNV1a32(Extended, -4)).toBe("811c9dc5");
	});

	it("matches standard SHA-256 vectors", async () => {
		expect(await DigestSHA256Text("")).toBe(
			"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
		);

		expect(await DigestSHA256Text("abc")).toBe(
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
		);

		expect(await DigestSHA256(new TextEncoder().encode("abc"))).toBe(
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
		);
	});
});

describe("Common cancel envelope owner", () => {
	it("sends the channel-scoped envelope shape without awaiting", async () => {
		const Calls: Array<{
			Args?: Record<string, unknown>;

			Command: string;
		}> = [];

		const Invoke = async (
			Command: string,

			Args?: Record<string, unknown>,
		): Promise<unknown> => {
			Calls.push({ Args, Command });

			return undefined;
		};

		EmitCancel(Invoke, "sky", "sky-a1b2c3d4-7", "aborted");

		expect(Calls).toHaveLength(1);

		expect(Calls[0]?.Command).toBe(CancelCommand);

		expect(Calls[0]?.Args).toEqual({
			message: {
				channel: "sky",
				data: {
					CorrelationID: "sky-a1b2c3d4-7",
					Kind: "Cancel",
					Reason: "aborted",
					Type: "cancel",
				},
				sender: "sky",
				timestamp: expect.any(Number),
			},
		});
	});

	it("never throws when invoke rejects or throws synchronously", async () => {
		const Rejecting = async (): Promise<unknown> => {
			throw new Error("host unavailable");
		};

		const Throwing = ((): Promise<unknown> => {
			throw new Error("no channel");
		}) as unknown as (
			Command: string,

			Args?: Record<string, unknown>,
		) => Promise<unknown>;

		expect(() =>
			EmitCancel(Rejecting, "wind", "wind-a1b2c3d4-1", "timeout"),
		).not.toThrow();

		expect(() =>
			EmitCancel(Throwing, "wind", "wind-a1b2c3d4-2", "aborted"),
		).not.toThrow();

		await Promise.resolve();
	});
});
