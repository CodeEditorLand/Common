/**
 * # Common/TypeScript/Function/Boundary.ts: one strict JSON boundary runtime for encode, decode and generated DTO checks.
 *
 * @module Function/Boundary
 *
 * ## Contract
 *
 * - `DecodeBoundaryJSON(Text, Limit?)`: strict decode of JSON text with a byte
 *   cap, nesting-depth cap, node cap, string/array/object caps, finite-number
 *   checks and a prototype-pollution key guard. Never throws; returns
 *   `{ Accept: true, Value }` or `{ Accept: false, Diagnostic }`.
 * - `EncodeBoundaryJSON(Value, Limit?)`: validates the value with the same
 *   rules and returns canonical compact JSON text; throws `BoundaryError`.
 * - `ExpectJSON(Value, Path, Limit?)`: validates and clones an already-parsed
 *   JSON value into fresh plain arrays/objects with own data properties (so a
 *   `__proto__` key can never assign a prototype); throws `BoundaryError`.
 * - `ExpectRecord(Value, Path, AllowedFields?, Limit?)`: requires a plain
 *   object, rejects forbidden keys, and applies the unknown-field policy
 *   (`Reject` default, `Strip`, `Keep`). `ExpectArray`, `ExpectString`,
 *   `ExpectNumber`, `ExpectBoolean` and `FailBoundary` are the primitive
 *   checks generated DTO codecs call instead of inlining their own helpers.
 * - `BoundaryError` carries a stable `Code`, the `Path` of the failing value
 *   and a human message; `toDiagnostic()` yields the transport shape
 *   `{ Code, Path, Message }`.
 *
 * ## Limits
 *
 * - Limits are normalized by `ResolveBoundaryLimit`: counts are floored to
 *   non-negative integers, `MaxDepth` is clamped to 1024 so validation never
 *   recurses without bound, and an unknown policy falls back to `Reject`.
 * - `MaxBytes` measures UTF-8 bytes of JSON text; `MaxStringLength` measures
 *   UTF-16 code units of string values and keys.
 * - `ExpectRecord` accepts only plain objects (`Object.prototype` or a null
 *   prototype); class instances and arrays are rejected.
 * - JSON semantics apply: `undefined`, functions, symbols, bigints, sparse
 *   array holes, non-finite numbers and cycles are rejected, not coerced.
 */

import { ErrorCode } from "./ErrorTaxonomy.js";

export type JsonValue =
	| null
	| boolean
	| number
	| string
	| JsonValue[]
	| { [Key: string]: JsonValue };

export type BoundaryUnknownFieldPolicy = "Reject" | "Strip" | "Keep";

export interface BoundaryLimit {

	readonly MaxBytes: number;

	readonly MaxDepth: number;

	readonly MaxNodes: number;

	readonly MaxStringLength: number;

	readonly MaxArrayLength: number;

	readonly MaxObjectKeys: number;

	readonly ForbiddenKeys: readonly string[];

	readonly UnknownFields: BoundaryUnknownFieldPolicy;
}

export const DefaultBoundaryLimit: BoundaryLimit = {

	ForbiddenKeys: ["__proto__", "constructor", "prototype"],

	MaxArrayLength: 65_536,

	MaxBytes: 8 * 1024 * 1024,

	MaxDepth: 64,

	MaxNodes: 100_000,

	MaxObjectKeys: 4096,

	MaxStringLength: 1024 * 1024,

	UnknownFields: "Reject",
};

const NormalizeCount = (
	Value: number | undefined,

	Fallback: number,

	Maximum = Number.MAX_SAFE_INTEGER,
): number =>
	Value === undefined || !Number.isFinite(Value)

		? Fallback
		: Math.min(Maximum, Math.max(0, Math.floor(Value)));

const NormalizePolicy = (
	Value: BoundaryUnknownFieldPolicy | undefined,
): BoundaryUnknownFieldPolicy =>
	Value === "Strip" || Value === "Keep" || Value === "Reject"
		? Value
		: DefaultBoundaryLimit.UnknownFields;

/** Overlays caller limits onto `DefaultBoundaryLimit`. */
export const ResolveBoundaryLimit = (
	Limit?: Partial<BoundaryLimit>,
): BoundaryLimit => ({
	ForbiddenKeys:
		Limit?.ForbiddenKeys === undefined
			? DefaultBoundaryLimit.ForbiddenKeys
			: Limit.ForbiddenKeys,
	MaxArrayLength: NormalizeCount(
		Limit?.MaxArrayLength,

		DefaultBoundaryLimit.MaxArrayLength,
	),
	MaxBytes: NormalizeCount(Limit?.MaxBytes, DefaultBoundaryLimit.MaxBytes),
	MaxDepth: NormalizeCount(
		Limit?.MaxDepth,

		DefaultBoundaryLimit.MaxDepth,

		1024,
	),
	MaxNodes: NormalizeCount(Limit?.MaxNodes, DefaultBoundaryLimit.MaxNodes),
	MaxObjectKeys: NormalizeCount(
		Limit?.MaxObjectKeys,

		DefaultBoundaryLimit.MaxObjectKeys,
	),
	MaxStringLength: NormalizeCount(
		Limit?.MaxStringLength,

		DefaultBoundaryLimit.MaxStringLength,
	),
	UnknownFields: NormalizePolicy(Limit?.UnknownFields),
});

export type BoundaryErrorCode =
	| "InvalidType"
	| "MissingField"
	| "UnknownField"
	| "NullNotAllowed"
	| "ForbiddenKey"
	| "DepthExceeded"
	| "SizeExceeded"
	| "NodeCountExceeded"
	| "MalformedJSON"
	| "NonFiniteNumber"
	| "NotSerializable"
	| "Cycle"
	| "InvalidLimit";

export interface BoundaryDiagnostic {

	readonly Code: BoundaryErrorCode;

	readonly Path: string;

	readonly Message: string;
}

/** Typed boundary failure with a stable code and value path. */
export class BoundaryError extends Error {

	readonly Code: BoundaryErrorCode;

	readonly Path: string;

	readonly Message: string;

	constructor(Code: BoundaryErrorCode, Path: string, Message: string) {
		super(`${Path}: ${Message}`);

		this.name = "BoundaryError";

		this.Code = Code;

		this.Path = Path;

		this.Message = `${Path}: ${Message}`;
	}

	toDiagnostic(): BoundaryDiagnostic {
		return { Code: this.Code, Message: this.Message, Path: this.Path };
	}

	/** Maps this failure onto the shared error taxonomy serialization code. */
	TaxonomyCode(): string {
		return ErrorCode.SerializationError;
	}
}

export const IsBoundaryError = (Value: unknown): Value is BoundaryError =>
	Value instanceof BoundaryError;

/** Throws one typed boundary error at `Path`. */
export const FailBoundary = (
	Path: string,

	Message: string,

	Code: BoundaryErrorCode = "InvalidType",
): never => {

	throw new BoundaryError(Code, Path, Message);
};

const DefineProperty = (
	Target: Record<string, unknown>,

	Key: string,

	Value: unknown,
): void => {

	Object.defineProperty(Target, Key, {
		configurable: true,
		enumerable: true,
		value: Value,
		writable: true,
	});
};

const VisitJSON = (
	Value: unknown,

	Path: string,

	Depth: number,

	Limit: BoundaryLimit,

	Forbidden: ReadonlySet<string>,

	Ancestors: Set<object>,

	State: { Nodes: number },
): JsonValue => {

	if (Depth > Limit.MaxDepth) {
		return FailBoundary(
			Path,

			`JSON depth exceeds limit ${Limit.MaxDepth}`,

			"DepthExceeded",
		);
	}

	State.Nodes += 1;

	if (State.Nodes > Limit.MaxNodes) {
		return FailBoundary(
			Path,

			`JSON node count exceeds limit ${Limit.MaxNodes}`,

			"NodeCountExceeded",
		);
	}

	if (Value === null) return null;

	if (typeof Value === "string") {
		if (Value.length > Limit.MaxStringLength) {
			return FailBoundary(
				Path,

				`string length exceeds limit ${Limit.MaxStringLength}`,

				"SizeExceeded",
			);
		}

		return Value;
	}

	if (typeof Value === "boolean") return Value;

	if (typeof Value === "number") {
		if (!Number.isFinite(Value)) {
			return FailBoundary(
				Path,

				"expected a finite JSON number",

				"NonFiniteNumber",
			);
		}

		return Value;
	}

	if (Array.isArray(Value)) {
		if (Ancestors.has(Value)) {
			return FailBoundary(
				Path,

				"cyclic array is not a JSON value",

				"Cycle",
			);
		}

		if (Value.length > Limit.MaxArrayLength) {
			return FailBoundary(
				Path,

				`array length exceeds limit ${Limit.MaxArrayLength}`,

				"SizeExceeded",
			);
		}

		Ancestors.add(Value);

		const Out: JsonValue[] = [];

		for (let Index = 0; Index < Value.length; Index += 1) {
			if (!(Index in Value)) {
				FailBoundary(
					`${Path}[${Index}]`,

					"sparse array hole is not a JSON value",

					"InvalidType",
				);
			}

			Out.push(
				VisitJSON(
					Value[Index],

					`${Path}[${Index}]`,

					Depth + 1,

					Limit,

					Forbidden,

					Ancestors,

					State,
				),
			);
		}

		Ancestors.delete(Value);

		return Out;
	}

	if (typeof Value === "object") {
		if (Ancestors.has(Value)) {
			return FailBoundary(
				Path,

				"cyclic object is not a JSON value",

				"Cycle",
			);
		}

		const Source = Value as Record<string, unknown>;

		const Keys = Object.keys(Source);

		if (Keys.length > Limit.MaxObjectKeys) {
			return FailBoundary(
				Path,

				`object key count exceeds limit ${Limit.MaxObjectKeys}`,

				"SizeExceeded",
			);
		}

		Ancestors.add(Value);

		const Out: Record<string, unknown> = {};

		for (const Key of Keys) {
			const KeyPath = `${Path}.${Key}`;

			if (Forbidden.has(Key)) {
				FailBoundary(
					KeyPath,

					`forbidden key "${Key}"`,

					"ForbiddenKey",
				);
			}

			if (Key.length > Limit.MaxStringLength) {
				FailBoundary(
					KeyPath,

					`key length exceeds limit ${Limit.MaxStringLength}`,

					"SizeExceeded",
				);
			}

			const Item = Source[Key];

			if (Item === undefined) {
				FailBoundary(
					KeyPath,

					"undefined is not a JSON value",

					"InvalidType",
				);
			}

			DefineProperty(
				Out,

				Key,

				VisitJSON(
					Item,

					KeyPath,

					Depth + 1,

					Limit,

					Forbidden,

					Ancestors,

					State,
				),
			);
		}

		Ancestors.delete(Value);

		return Out as { [Key: string]: JsonValue };
	}

	return FailBoundary(
		Path,

		`expected a JSON value, received ${typeof Value}`,
	);
};

const UTF8ByteLength = (Text: string): number => {

	let Bytes = 0;

	for (let Index = 0; Index < Text.length; Index += 1) {
		const Code = Text.charCodeAt(Index);

		if (Code < 0x80) Bytes += 1;

		else if (Code < 0x800) Bytes += 2;

		else if (Code >= 0xd800 && Code <= 0xdbff) {
			Bytes += 4;

			Index += 1;
		} else Bytes += 3;
	}

	return Bytes;
};

/** Validates and clones one already-parsed value as strict JSON. */
export const ExpectJSON = (
	Value: unknown,

	Path = "$",

	PartialLimit?: Partial<BoundaryLimit>,
): JsonValue => {

	const Limit = ResolveBoundaryLimit(PartialLimit);

	return VisitJSON(
		Value,

		Path,

		0,

		Limit,

		new Set(Limit.ForbiddenKeys),

		new Set<object>(),

		{ Nodes: 0 },
	);
};

/** Throws a typed `BoundaryError` unless `Value` is strict JSON within limits. */
export const CheckBoundaryJSON = (
	Value: unknown,

	Path = "$",

	PartialLimit?: Partial<BoundaryLimit>,
): void => {

	ExpectJSON(Value, Path, PartialLimit);
};

export type BoundaryDecodeResult =
	| { readonly Accept: true; readonly Value: JsonValue }

	| { readonly Accept: false; readonly Diagnostic: BoundaryDiagnostic };

/** Strictly decodes JSON text into a typed result; never throws. */
export const DecodeBoundaryJSON = (
	Text: unknown,

	PartialLimit?: Partial<BoundaryLimit>,
): BoundaryDecodeResult => {

	const Limit = ResolveBoundaryLimit(PartialLimit);

	if (typeof Text !== "string") {
		return {
			Accept: false,

			Diagnostic: {
				Code: "InvalidType",

				Message: "expected JSON text as a string",

				Path: "$",
			},
		};
	}

	const Bytes = UTF8ByteLength(Text);

	if (Bytes > Limit.MaxBytes) {
		return {
			Accept: false,

			Diagnostic: {
				Code: "SizeExceeded",

				Message: `JSON text is ${Bytes} bytes, exceeds limit ${Limit.MaxBytes}`,

				Path: "$",
			},
		};
	}

	let Parsed: unknown;

	try {
		Parsed = JSON.parse(Text);
	} catch {
		return {
			Accept: false,

			Diagnostic: {
				Code: "MalformedJSON",

				Message: "payload is not valid JSON",

				Path: "$",
			},
		};
	}

	try {
		const Value = VisitJSON(
			Parsed,

			"$",

			0,

			Limit,

			new Set(Limit.ForbiddenKeys),

			new Set<object>(),

			{ Nodes: 0 },
		);

		return { Accept: true, Value };
	} catch (Error) {
		if (IsBoundaryError(Error)) {
			return { Accept: false, Diagnostic: Error.toDiagnostic() };
		}

		return {
			Accept: false,

			Diagnostic: {
				Code: "InvalidType",

				Message: "unexpected JSON inspection failure",

				Path: "$",
			},
		};
	}
};

/** Validates a JSON value and returns canonical compact JSON text. */
export const EncodeBoundaryJSON = (
	Value: unknown,

	PartialLimit?: Partial<BoundaryLimit>,
): string => {

	const Limit = ResolveBoundaryLimit(PartialLimit);

	const Normalized = ExpectJSON(Value, "$", Limit);

	const Text = JSON.stringify(Normalized);

	if (typeof Text !== "string") {
		return FailBoundary(
			"$",

			"value cannot be serialized as JSON",

			"NotSerializable",
		);
	}

	const Bytes = UTF8ByteLength(Text);

	if (Bytes > Limit.MaxBytes) {
		return FailBoundary(
			"$",

			`encoded JSON is ${Bytes} bytes, exceeds limit ${Limit.MaxBytes}`,

			"SizeExceeded",
		);
	}

	return Text;
};

/** Requires a plain object; rejects forbidden keys and applies unknown-field policy. */
export const ExpectRecord = (
	Value: unknown,

	Path: string,

	AllowedFields?: readonly string[],

	PartialLimit?: Partial<BoundaryLimit>,
): Record<string, unknown> => {

	if (typeof Value !== "object" || Value === null || Array.isArray(Value)) {
		return FailBoundary(Path, "expected an object");
	}

	const Prototype = Object.getPrototypeOf(Value);

	if (Prototype !== Object.prototype && Prototype !== null) {
		return FailBoundary(Path, "expected a plain object");
	}

	const Limit = ResolveBoundaryLimit(PartialLimit);

	const Source = Value as Record<string, unknown>;

	const Keys = Object.keys(Source);

	if (Keys.length > Limit.MaxObjectKeys) {
		return FailBoundary(
			Path,

			`object key count exceeds limit ${Limit.MaxObjectKeys}`,

			"SizeExceeded",
		);
	}

	const Forbidden = new Set(Limit.ForbiddenKeys);

	const Allowed =
		AllowedFields === undefined ? undefined : new Set(AllowedFields);

	let Strip = false;

	for (const Key of Keys) {
		if (Forbidden.has(Key)) {
			FailBoundary(
				`${Path}.${Key}`,

				`forbidden key "${Key}"`,

				"ForbiddenKey",
			);
		}

		if (Allowed !== undefined && !Allowed.has(Key)) {
			if (Limit.UnknownFields === "Reject") {
				FailBoundary(`${Path}.${Key}`, "unknown field", "UnknownField");
			}

			if (Limit.UnknownFields === "Strip") Strip = true;
		}
	}

	if (!Strip) return Source;

	const Out: Record<string, unknown> = {};

	for (const Key of Keys) {
		if (Allowed?.has(Key)) DefineProperty(Out, Key, Source[Key]);
	}

	return Out;
};

/** Requires a dense array of JSON values. */
export const ExpectArray = (Value: unknown, Path: string): unknown[] => {

	if (!Array.isArray(Value)) return FailBoundary(Path, "expected an array");

	return Value;
};

/** Requires a string. */
export const ExpectString = (Value: unknown, Path: string): string => {

	if (typeof Value !== "string")

		return FailBoundary(Path, "expected a string");

	return Value;
};

/** Requires a finite number. */
export const ExpectNumber = (Value: unknown, Path: string): number => {

	if (typeof Value !== "number" || !Number.isFinite(Value)) {
		return FailBoundary(
			Path,

			"expected a finite number",

			"NonFiniteNumber",
		);
	}

	return Value;
};

/** Requires a boolean. */
export const ExpectBoolean = (Value: unknown, Path: string): boolean => {

	if (typeof Value !== "boolean") {
		return FailBoundary(Path, "expected a boolean");
	}

	return Value;
};
