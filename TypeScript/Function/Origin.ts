/**
 * # Common/TypeScript/Function/Origin.ts: typed request-origin provenance shared by Wind, Sky and Mountain bridges.
 *
 * @module Function/Origin
 *
 * ## Contract
 *
 * - `Origin` is the closed set of ingress origins: `extHost`, `wind`, `mountain`, `test`, `native`.
 * - `StampOrigin(Origin, Frame)` adds the reserved `Origin` sibling to a plain-object frame (wrapped request envelopes keep their `{ RequestIdentifier, Payload }` shape); non-object frames are wrapped as `{ Origin, Payload }`.
 * - `ReadOrigin(Raw)` reads only a valid stamped origin; `undefined` means an unstamped legacy frame.
 * - `ResolveOrigin(Raw, Compatibility)` returns `ResolvedOrigin<T> = Container<ResolvedOriginKind<T>>` whose `Body` carries `{ Origin, Provenance, Payload, RequestIdentifier }`: a valid stamp always wins; an unstamped legacy frame takes the caller's explicit descriptor-derived compatibility origin (`Compatibility`, default `Origin.Mountain` for pre-stamp Mountain-origin relays) and never infers an origin from frame shape. `OriginEnvelope<T> = Container<OriginEnvelopeKind<T>>` is the canonical envelope row.
 * - `MUST` keep origin resolution stamp-first in this one module; there is no wrapped-request or `preserveFocus` shape guess.
 *
 * ## Limits
 *
 * - Provenance is a cooperative stamp, not a security boundary: a frame that lies about `Origin` is trusted.
 * - Non-object frames wrapped by `StampOrigin` change shape to `{ Origin, Payload }`; producers of primitive frames must use `CreateOriginEnvelope` with a request identifier instead.
 */

import type { Container, Kind, NoFacets } from "../Interface/Container.js";
import { CreateContainer } from "./Container.js";

/** Closed set of request origins. */
export const Origin = {
	ExtHost: "extHost",

	Mountain: "mountain",

	Native: "native",

	Test: "test",

	Wind: "wind",
} as const;

/** Typed request origin. */
export type Origin = (typeof Origin)[keyof typeof Origin];

/** Reserved sibling field carrying the stamp on wire frames. */
export const OriginField = "Origin";

/** Typed body of one stamped round-trip request envelope Container row. */
export interface OriginEnvelopeBody<T = unknown> {
	readonly Origin: Origin;

	readonly RequestIdentifier: string;

	readonly Payload: T;
}

/** Kind schema of one origin envelope Container row. */
export interface OriginEnvelopeKind<T = unknown> extends Kind {
	readonly Body: OriginEnvelopeBody<T>;

	readonly Name: "OriginEnvelope";

	readonly Facets: NoFacets;
}

/** Stamped round-trip request envelope Container row (Body mirrors Mountain's wire shape). */
export type OriginEnvelope<T = unknown> = Container<OriginEnvelopeKind<T>>;

/** How an origin was established for a frame. */
export type OriginProvenance = "stamped" | "legacy";

/** Typed body of one resolved origin provenance Container row. */
export interface ResolvedOriginBody<T = unknown> {
	readonly Origin: Origin;

	readonly Provenance: OriginProvenance;

	readonly Payload: T;

	readonly RequestIdentifier: string | undefined;
}

/** Kind schema of one resolved origin Container row. */
export interface ResolvedOriginKind<T = unknown> extends Kind {
	readonly Body: ResolvedOriginBody<T>;

	readonly Name: "ResolvedOrigin";

	readonly Facets: NoFacets;
}

/** Resolved provenance of one incoming frame as a Container row. */
export type ResolvedOrigin<T = unknown> = Container<ResolvedOriginKind<T>>;

const KnownOrigins = new Set<string>(Object.values(Origin));

/** Whether `Value` is one of the closed origin strings. */
export const IsOrigin = (Value: unknown): Value is Origin =>
	typeof Value === "string" && KnownOrigins.has(Value);

/** Read a valid stamped origin, or `undefined` for an unstamped legacy frame. */
export const ReadOrigin = (Raw: unknown): Origin | undefined => {
	if (!Raw || typeof Raw !== "object" || Array.isArray(Raw)) return undefined;

	const Stamped = (Raw as Record<string, unknown>)[OriginField];

	return IsOrigin(Stamped) ? Stamped : undefined;
};

/** Read a non-empty round-trip request identifier from a frame. */
export const ReadRequestIdentifier = (Raw: unknown): string | undefined => {
	if (!Raw || typeof Raw !== "object" || Array.isArray(Raw)) return undefined;

	const Identifier = (Raw as Record<string, unknown>)["RequestIdentifier"];

	return typeof Identifier === "string" && Identifier.length > 0
		? Identifier
		: undefined;
};

/** Stamp a frame with its origin, reusing its existing envelope shape. */
export const StampOrigin = <T>(
	OriginValue: Origin,

	Frame: T,
): T & { Origin: Origin } => {
	if (Frame && typeof Frame === "object" && !Array.isArray(Frame)) {
		return { ...(Frame as object), [OriginField]: OriginValue } as T & {
			Origin: Origin;
		};
	}

	return {
		[OriginField]: OriginValue,

		Payload: Frame,
	} as unknown as T & { Origin: Origin };
};

/** Build a stamped round-trip envelope without adding another wrapper layer. */
export const CreateOriginEnvelope = <T>(
	OriginValue: Origin,

	RequestIdentifier: string,

	Payload: T,
): OriginEnvelope<T> =>
	CreateContainer<OriginEnvelopeKind<T>>(
		`OriginEnvelope:${RequestIdentifier}`,

		{
			Origin: OriginValue,
			Payload,
			RequestIdentifier,
		},
	);

/** Resolve typed provenance; a valid stamp wins, unstamped frames take the explicit descriptor compatibility origin. */
export const ResolveOrigin = <T = unknown>(
	Raw: unknown,

	Compatibility: Origin = Origin.Mountain,
): ResolvedOrigin<T> => {
	const Stamped = ReadOrigin(Raw);

	const Record =
		Raw && typeof Raw === "object" && !Array.isArray(Raw)
			? (Raw as Record<string, unknown>)
			: undefined;

	const Envelope =
		Record !== undefined &&
		ReadRequestIdentifier(Raw) !== undefined &&
		Object.prototype.hasOwnProperty.call(Record, "Payload");

	const Payload = (Envelope && Record ? Record["Payload"] : Raw) as T;

	const ResolvedOrigin = Stamped ?? Compatibility;

	const RequestIdentifier = ReadRequestIdentifier(Raw);

	return CreateContainer<ResolvedOriginKind<T>>(
		`ResolvedOrigin:${RequestIdentifier ?? "legacy"}:${ResolvedOrigin}`,

		{
			Origin: ResolvedOrigin,

			Payload,

			Provenance: Stamped ? "stamped" : "legacy",

			RequestIdentifier,
		},
	);
};
