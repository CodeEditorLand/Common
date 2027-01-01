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
 * - `BoundaryLimit` is the canonical `Container<BoundaryLimitKind>` row
 *   (`Body` carries `MaxBytes`/`MaxDepth`/`MaxNodes`/`MaxStringLength`/
 *   `MaxArrayLength`/`MaxObjectKeys`/`ForbiddenKeys`/`UnknownFields`);
 *   `DefaultBoundaryLimit` is the default row and `ResolveBoundaryLimit` returns
 *   the normalized row.
 * - `BoundaryDiagnostic` is the canonical `Container<BoundaryDiagnosticKind>`
 *   row (`Body` = `{ Code, Path, Message }`) returned by `DecodeBoundaryJSON`
 *   and `BoundaryError.toDiagnostic()`.
 * - `BoundaryError` carries a stable `Code`, the `Path` of the failing value,
 *   a human message and its canonical `Row: Container<BoundaryErrorKind>`; it
 *   stays the thrown `Error` mechanism so `instanceof`/`toThrow` keep working.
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

import type { Container, Kind, NoFacets } from "../Interface/Container.js";
import { CreateContainer } from "./Container.js";
import { ErrorCode } from "./ErrorTaxonomy/Constants.js";

export type JSONValue =
	| null
	| boolean
	| number
	| string
	| JSONValue[]
	| { [Key: string]: JSONValue };

export type BoundaryUnknownFieldPolicy = "Reject" | "Strip" | "Keep";

/** Typed body of one strict JSON boundary limit Container row. */
export interface BoundaryLimitBody {
	readonly MaxBytes: number;

	readonly MaxDepth: number;

	readonly MaxNodes: number;

	readonly MaxStringLength: number;

	readonly MaxArrayLength: number;

	readonly MaxObjectKeys: number;

	readonly ForbiddenKeys: readonly string[];

	readonly UnknownFields: BoundaryUnknownFieldPolicy;
}

/** Kind schema of one strict JSON boundary limit Container row. */
export interface BoundaryLimitKind extends Kind {
	readonly Body: BoundaryLimitBody;

	readonly Name: "BoundaryLimit";

	readonly Facets: NoFacets;
}

/** One strict JSON boundary limit Container row. */
export type BoundaryLimit = Container<BoundaryLimitKind>;

/** Default boundary limits as the canonical Container row. */
export const DefaultBoundaryLimit: BoundaryLimit =
	CreateContainer<BoundaryLimitKind>("BoundaryLimit:Default", {
		ForbiddenKeys: ["__proto__", "constructor", "prototype"],

		MaxArrayLength: 65_536,

		MaxBytes: 8 * 1024 * 1024,

		MaxDepth: 64,

		MaxNodes: 100_000,

		MaxObjectKeys: 4096,

		MaxStringLength: 1024 * 1024,

		UnknownFields: "Reject",
	});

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
		: DefaultBoundaryLimit.Body.UnknownFields;

/** Overlays caller limits onto `DefaultBoundaryLimit` as one canonical Container row. */
export const ResolveBoundaryLimit = (
	Limit?: Partial<BoundaryLimitBody>,
): BoundaryLimit => {
	const Defaults = DefaultBoundaryLimit.Body;

	const Body: BoundaryLimitBody = {
		ForbiddenKeys:
			Limit?.ForbiddenKeys === undefined
				? Defaults.ForbiddenKeys
				: Limit.ForbiddenKeys,

		MaxArrayLength: NormalizeCount(
			Limit?.MaxArrayLength,

			Defaults.MaxArrayLength,
		),

		MaxBytes: NormalizeCount(Limit?.MaxBytes, Defaults.MaxBytes),

		MaxDepth: NormalizeCount(Limit?.MaxDepth, Defaults.MaxDepth, 1024),

		MaxNodes: NormalizeCount(Limit?.MaxNodes, Defaults.MaxNodes),

		MaxObjectKeys: NormalizeCount(
			Limit?.MaxObjectKeys,

			Defaults.MaxObjectKeys,
		),

		MaxStringLength: NormalizeCount(
			Limit?.MaxStringLength,

			Defaults.MaxStringLength,
		),

		UnknownFields: NormalizePolicy(Limit?.UnknownFields),
	};

	return CreateContainer<BoundaryLimitKind>(
		`BoundaryLimit:${Body.MaxBytes}:${Body.MaxDepth}:${Body.MaxNodes}`,

		Body,
	);
};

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

/** Typed body of one boundary diagnostic Container row. */
export interface BoundaryDiagnosticBody {
	readonly Code: BoundaryErrorCode;

	readonly Path: string;

	readonly Message: string;
}

/** Kind schema of one boundary diagnostic Container row. */
export interface BoundaryDiagnosticKind extends Kind {
	readonly Body: BoundaryDiagnosticBody;

	readonly Name: "BoundaryDiagnostic";

	readonly Facets: NoFacets;
}

/** One boundary diagnostic Container row. */
export type BoundaryDiagnostic = Container<BoundaryDiagnosticKind>;

/** Builds one boundary diagnostic Container row with its canonical identity. */
const CreateBoundaryDiagnostic = (
	Code: BoundaryErrorCode,

	Path: string,

	Message: string,
): BoundaryDiagnostic =>
	CreateContainer<BoundaryDiagnosticKind>(
		`BoundaryDiagnostic:${Code}:${Path}`,

		{ Code, Message, Path },
	);

/** Typed body of one boundary error Container row. */
export interface BoundaryErrorBody {
	readonly Code: BoundaryErrorCode;

	readonly Path: string;

	readonly Message: string;
}

/** Kind schema of one boundary error Container row. */
export interface BoundaryErrorKind extends Kind {
	readonly Body: BoundaryErrorBody;

	readonly Name: "BoundaryError";

	readonly Facets: NoFacets;
}

/** Canonical boundary error Container row carried by the thrown BoundaryError. */
export type BoundaryErrorRow = Container<BoundaryErrorKind>;

/** Typed boundary failure with a stable code and value path. */
export class BoundaryError extends Error {
	readonly Code: BoundaryErrorCode;

	readonly Path: string;

	readonly Message: string;

	/** Canonical Container row of this failure. */
	readonly Row: BoundaryErrorRow;

	constructor(Code: BoundaryErrorCode, Path: string, Message: string) {
		super(`${Path}: ${Message}`);

		this.name = "BoundaryError";

		this.Code = Code;

		this.Path = Path;

		this.Message = `${Path}: ${Message}`;

		this.Row = CreateContainer<BoundaryErrorKind>(
			`BoundaryError:${Code}:${Path}`,

			{ Code, Message: this.Message, Path },
		);
	}

	toDiagnostic(): BoundaryDiagnostic {
		return CreateBoundaryDiagnostic(this.Code, this.Path, this.Message);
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

	Limit: BoundaryLimitBody,

	Forbidden: ReadonlySet<string>,

	Ancestors: Set<object>,

	State: { Nodes: number },
): JSONValue => {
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

		const Out: JSONValue[] = [];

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

		return Out as { [Key: string]: JSONValue };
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

	PartialLimit?: Partial<BoundaryLimitBody>,
): JSONValue => {
	const Limit = ResolveBoundaryLimit(PartialLimit);

	return VisitJSON(
		Value,

		Path,

		0,

		Limit.Body,

		new Set(Limit.Body.ForbiddenKeys),

		new Set<object>(),

		{ Nodes: 0 },
	);
};

/** Throws a typed `BoundaryError` unless `Value` is strict JSON within limits. */
export const CheckBoundaryJSON = (
	Value: unknown,

	Path = "$",

	PartialLimit?: Partial<BoundaryLimitBody>,
): void => {
	ExpectJSON(Value, Path, PartialLimit);
};

export type BoundaryDecodeResult =
	| { readonly Accept: true; readonly Value: JSONValue }
	| { readonly Accept: false; readonly Diagnostic: BoundaryDiagnostic };

/** Strictly decodes JSON text into a typed result; never throws. */
export const DecodeBoundaryJSON = (
	Text: unknown,

	PartialLimit?: Partial<BoundaryLimitBody>,
): BoundaryDecodeResult => {
	const Limit = ResolveBoundaryLimit(PartialLimit);

	if (typeof Text !== "string") {
		return {
			Accept: false,

			Diagnostic: CreateBoundaryDiagnostic(
				"InvalidType",

				"$",

				"expected JSON text as a string",
			),
		};
	}

	const Bytes = UTF8ByteLength(Text);

	if (Bytes > Limit.Body.MaxBytes) {
		return {
			Accept: false,

			Diagnostic: CreateBoundaryDiagnostic(
				"SizeExceeded",

				"$",

				`JSON text is ${Bytes} bytes, exceeds limit ${Limit.Body.MaxBytes}`,
			),
		};
	}

	let Parsed: unknown;

	try {
		Parsed = JSON.parse(Text);
	} catch {
		return {
			Accept: false,

			Diagnostic: CreateBoundaryDiagnostic(
				"MalformedJSON",

				"$",

				"payload is not valid JSON",
			),
		};
	}

	try {
		const Value = VisitJSON(
			Parsed,

			"$",

			0,

			Limit.Body,

			new Set(Limit.Body.ForbiddenKeys),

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

			Diagnostic: CreateBoundaryDiagnostic(
				"InvalidType",

				"$",

				"unexpected JSON inspection failure",
			),
		};
	}
};

/** Validates a JSON value and returns canonical compact JSON text. */
export const EncodeBoundaryJSON = (
	Value: unknown,

	PartialLimit?: Partial<BoundaryLimitBody>,
): string => {
	const Limit = ResolveBoundaryLimit(PartialLimit);

	const Text = JSON.stringify(ExpectJSON(Value, "$", Limit.Body));

	if (typeof Text !== "string") {
		return FailBoundary(
			"$",

			"value cannot be serialized as JSON",

			"NotSerializable",
		);
	}

	const Bytes = UTF8ByteLength(Text);

	if (Bytes > Limit.Body.MaxBytes) {
		return FailBoundary(
			"$",

			`encoded JSON is ${Bytes} bytes, exceeds limit ${Limit.Body.MaxBytes}`,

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

	PartialLimit?: Partial<BoundaryLimitBody>,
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

	if (Keys.length > Limit.Body.MaxObjectKeys) {
		return FailBoundary(
			Path,

			`object key count exceeds limit ${Limit.Body.MaxObjectKeys}`,

			"SizeExceeded",
		);
	}

	const Forbidden = new Set(Limit.Body.ForbiddenKeys);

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
			if (Limit.Body.UnknownFields === "Reject") {
				FailBoundary(`${Path}.${Key}`, "unknown field", "UnknownField");
			}

			if (Limit.Body.UnknownFields === "Strip") Strip = true;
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
