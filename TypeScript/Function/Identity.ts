/**
 * # Common/TypeScript/Function/Identity.ts: typed identifiers, UUID/random, counter and salted correlation minting.
 *
 * @module Function/Identity
 *
 * ## Contract
 *
 * - `RequestID`, `SessionID`, `RunID`, `CorrelationID` and `UUID` are distinct
 *   branded string types: one identifier kind cannot be passed where another
 *   is expected, while every value stays a plain string at runtime.
 * - `Create<Kind>(Value)` refuses a blank string with `TypeError`;
 *   `Parse<Kind>(Value)` returns `undefined` for a non-string or blank value
 *   and otherwise preserves the exact text.
 * - `MintRequestID()`, `MintSessionID()`, `MintRunID()`,
 *   `MintCorrelationID()` and `MintUUID()` return a fresh random UUID v4.
 * - `IsUUID(Value)` accepts only a UUID v4 spelling in either letter case.
 * - `RandomBytes(Length)` returns `Length` random bytes (Web Crypto
 *   `getRandomValues` when present, otherwise one shared `Math.random`
 *   fallback); `RandomHex(ByteLength)` returns lowercase hex text.
 * - `CreateCounter(Start?)` returns `{ Next(), Current() }`; the first `Next`
 *   is `Start + 1` and values never decrease.
 * - `CreateCorrelationIDMint(Prefix, Salt?)` returns a mint that produces
 *   `<Prefix>-<Salt>-<counter>`; the salt is four random bytes hex-encoded
 *   once per mint when not supplied, and the counter is monotonic.
 * - `MUST` keep all identifier, UUID, random-byte and counter logic here;
 *   Wind, Sky and other Elements call these helpers instead of local copies.
 *
 * ## Limits
 *
 * - Branded types are a compile-time guard only; runtime consumers receive
 *   plain strings over IPC.
 * - Atom classification: `RequestID`/`SessionID`/`RunID`/`CorrelationID`/`UUID`
 *   are branded `EntityID` string atoms; `Counter` is a monotonic mechanism.
 * - Random minting is not cryptographically suitable for secrets; use Web
 *   Crypto directly for keys and tokens.
 */

import type { EntityID, NoticeID } from "../Interface/Container.js";

declare const IdentityBrand: unique symbol;

/** Canonical Container identity alias re-export. */
export type EntityIdentifier = EntityID;

/** Canonical Container notice identity alias re-export. */
export type NoticeIdentifier = NoticeID;

/** Typed request identifier; derives from the canonical EntityID carrier. */
export type RequestID = EntityID & {
	readonly [IdentityBrand]: "RequestID";
};

/** Typed session identifier; derives from the canonical EntityID carrier. */
export type SessionID = EntityID & {
	readonly [IdentityBrand]: "SessionID";
};

/** Typed run identifier; derives from the canonical EntityID carrier. */
export type RunID = EntityID & {
	readonly [IdentityBrand]: "RunID";
};

/** Typed correlation identifier; derives from the canonical EntityID carrier. */
export type CorrelationID = EntityID & {
	readonly [IdentityBrand]: "CorrelationID";
};

/** Typed UUID text; derives from the canonical EntityID carrier. */
export type UUID = EntityID & {
	readonly [IdentityBrand]: "UUID";
};

/** Monotonic counter. */
export interface Counter {
	Next(): number;

	Current(): number;
}

const RequireNonBlank = (Value: string, Name: string): string => {
	if (typeof Value !== "string" || Value.trim().length === 0) {
		throw new TypeError(`${Name} must be a non-blank string`);
	}

	return Value;
};

/** Create a `RequestID` from a non-blank string. */
export const CreateRequestID = (Value: string): RequestID =>
	RequireNonBlank(Value, "RequestID") as unknown as RequestID;

/** Create a `SessionID` from a non-blank string. */
export const CreateSessionID = (Value: string): SessionID =>
	RequireNonBlank(Value, "SessionID") as unknown as SessionID;

/** Create a `RunID` from a non-blank string. */
export const CreateRunID = (Value: string): RunID =>
	RequireNonBlank(Value, "RunID") as unknown as RunID;

/** Create a `CorrelationID` from a non-blank string. */
export const CreateCorrelationID = (Value: string): CorrelationID =>
	RequireNonBlank(Value, "CorrelationID") as unknown as CorrelationID;

/** Parse a `RequestID`, returning `undefined` for a non-string or blank value. */
export const ParseRequestID = (Value: unknown): RequestID | undefined =>
	typeof Value === "string" && Value.trim().length > 0
		? (Value as unknown as RequestID)
		: undefined;

/** Parse a `SessionID`, returning `undefined` for a non-string or blank value. */
export const ParseSessionID = (Value: unknown): SessionID | undefined =>
	typeof Value === "string" && Value.trim().length > 0
		? (Value as unknown as SessionID)
		: undefined;

/** Parse a `RunID`, returning `undefined` for a non-string or blank value. */
export const ParseRunID = (Value: unknown): RunID | undefined =>
	typeof Value === "string" && Value.trim().length > 0
		? (Value as unknown as RunID)
		: undefined;

/** Parse a `CorrelationID`, returning `undefined` for a non-string or blank value. */
export const ParseCorrelationID = (
	Value: unknown,
): CorrelationID | undefined =>
	typeof Value === "string" && Value.trim().length > 0
		? (Value as unknown as CorrelationID)
		: undefined;

/** Whether `Value` is a non-blank string. */
const IsNonBlank = (Value: unknown): Value is string =>
	typeof Value === "string" && Value.trim().length > 0;

/** Parse a `UUID`, returning `undefined` unless `Value` is a UUID v4 string. */
export const ParseUUID = (Value: unknown): UUID | undefined =>
	IsNonBlank(Value) && IsUUID(Value) ? Value : undefined;

/** Create `Length` random bytes. */
export const RandomBytes = (Length: number): Uint8Array => {
	if (!Number.isInteger(Length) || Length < 0) {
		throw new RangeError("Length must be a non-negative integer");
	}

	const Bytes = new Uint8Array(Length);

	const Crypto = globalThis.crypto;

	if (typeof Crypto?.getRandomValues === "function") {
		Crypto.getRandomValues(Bytes);

		return Bytes;
	}

	for (let Index = 0; Index < Length; Index += 1) {
		Bytes[Index] = Math.floor(Math.random() * 256);
	}

	return Bytes;
};

/** Lowercase hex text of `ByteLength` random bytes. */
export const RandomHex = (ByteLength: number = 4): string =>
	Array.from(RandomBytes(ByteLength), (Byte) =>
		Byte.toString(16).padStart(2, "0"),
	).join("");

/** Mint a random UUID v4 string. */
export const MintUUID = (): UUID => {
	const Crypto = globalThis.crypto;

	if (typeof Crypto?.randomUUID === "function") {
		return Crypto.randomUUID() as unknown as UUID;
	}

	const Bytes = RandomBytes(16);

	Bytes[6] = ((Bytes[6] ?? 0) & 0x0f) | 0x40;

	Bytes[8] = ((Bytes[8] ?? 0) & 0x3f) | 0x80;

	const Hex = Array.from(Bytes, (Byte) =>
		Byte.toString(16).padStart(2, "0"),
	).join("");

	return `${Hex.slice(0, 8)}-${Hex.slice(8, 12)}-${Hex.slice(12, 16)}-${Hex.slice(16, 20)}-${Hex.slice(20)}` as unknown as UUID;
};

/** Whether `Value` is a UUID v4 spelling in either letter case. */
export const IsUUID = (Value: unknown): Value is UUID =>
	typeof Value === "string" &&
	/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(
		Value,
	);

/** Mint a fresh random `RequestID`. */
export const MintRequestID = (): RequestID =>
	MintUUID() as unknown as RequestID;

/** Mint a fresh random `SessionID`. */
export const MintSessionID = (): SessionID =>
	MintUUID() as unknown as SessionID;

/** Mint a fresh random `RunID`. */
export const MintRunID = (): RunID => MintUUID() as unknown as RunID;

/** Mint a fresh random `CorrelationID`. */
export const MintCorrelationID = (): CorrelationID =>
	MintUUID() as unknown as CorrelationID;

/** Create a monotonic counter whose first `Next` returns `Start + 1`. */
export const CreateCounter = (Start: number = 0): Counter => {
	let Value = Start;

	return {
		Current: (): number => Value,

		Next: (): number => {
			Value += 1;

			return Value;
		},
	};
};

/** Create a salted monotonic correlation-id mint for one prefix. */
export const CreateCorrelationIDMint = (
	Prefix: string,

	Salt?: string,
): (() => CorrelationID) => {
	const ValidPrefix = RequireNonBlank(Prefix, "Prefix");

	const FixedSalt =
		Salt === undefined ? RandomHex(4) : RequireNonBlank(Salt, "Salt");

	const Counter = CreateCounter();

	return (): CorrelationID =>
		`${ValidPrefix}-${FixedSalt}-${Counter.Next()}` as unknown as CorrelationID;
};
