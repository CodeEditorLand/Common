/**
 * # Common/TypeScript/Function/URIScheme.ts: URI-scheme policy adapter over NormalizeURIKey, Origin and the generated registry.
 *
 * @module Function/URIScheme
 *
 * ## Contract
 *
 * - `ResolveURIScheme(Value, RequestOrigin?) -> ResolvedURIScheme | undefined`:
 *   normalizes `Value` through `NormalizeURIKey`, converts it through
 *   `NormalizeURIComponents`, lowercases the scheme, resolves the generated
 *   registry row, validates the row's authority/path rule and reports whether
 *   the requested ingress `Origin` may use the scheme. The result is the
 *   canonical `Container<ResolvedURISchemeKind>` row; its typed fields live in
 *   `Body` and its identity is `NoticeID`. The resolved `URISchemeRow` is itself
 *   a canonical `Container<URISchemeRowKind>` row: read its wire fields through
 *   `Row.Body` (`Scheme`, `Symbol`, `Authority`, `Path`, `Origins`, `Navigation`).
 * - `OriginMayUseURIScheme(Value, RequestOrigin) -> boolean`: whether a valid
 *   URI's scheme row allows the ingress origin.
 * - `IsURISchemeSyntax(Scheme) -> boolean`: re-export of the generated RFC
 *   3986 scheme-name predicate.
 * - `MUST` delegate row lookup, authority/path validation and origin policy to
 *   `Generated/URISchemeRegistry.ts`; this adapter owns only normalization
 *   through `NormalizeURIKey` and the `Origin` type.
 *
 * ## Limits
 *
 * - Returns `undefined` for non-URI input, unparseable URL text or a malformed
 *   percent escape, matching `NormalizeURIKey`.
 * - A resolved `Valid: false` result is still returned so callers can inspect
 *   the row and the violated authority/path rule; callers that enforce
 *   validity check `Valid`.
 */

import {
	FindURISchemeRow,
	IsURISchemeSyntax,
	URISchemeOriginAllows,
	ValidateURISchemeAuthorityPath,
	type URISchemeRow,
} from "../Generated/URISchemeRegistry.js";
import type { Container, Kind, NoFacets } from "../Interface/Container.js";
import { CreateContainer } from "./Container.js";
import NormalizeURIKey, { NormalizeURIComponents } from "./NormalizeURIKey.js";
import { Origin } from "./Origin.js";

/** Typed body of one URI resolved against the generated scheme registry Container row. */
export interface ResolvedURISchemeBody {
	readonly Row: URISchemeRow;

	readonly Key: string;

	readonly Scheme: string;

	readonly Authority: string;

	readonly Path: string;

	readonly Origin: Origin;

	readonly OriginAllowed: boolean;

	readonly Valid: boolean;
}

/** Kind schema of one resolved URI scheme Container row. */
export interface ResolvedURISchemeKind extends Kind {
	readonly Body: ResolvedURISchemeBody;

	readonly Name: "ResolvedURIScheme";

	readonly Facets: NoFacets;
}

/** One URI resolved against the generated scheme registry as a Container row. */
export type ResolvedURIScheme = Container<ResolvedURISchemeKind>;

/** Resolves a URI-shaped value against the generated scheme registry. */
export const ResolveURIScheme = (
	Value: unknown,

	RequestOrigin: Origin = Origin.Wind,
): ResolvedURIScheme | undefined => {
	const Key = NormalizeURIKey(Value);

	if (Key === undefined) return undefined;

	const Components = NormalizeURIComponents(Value);

	if (!Components || typeof Components !== "object") return undefined;

	const Scheme =
		typeof Components.scheme === "string"
			? Components.scheme.toLowerCase()
			: "";

	if (!IsURISchemeSyntax(Scheme)) return undefined;

	const Authority =
		typeof Components.authority === "string" ? Components.authority : "";

	const Path = typeof Components.path === "string" ? Components.path : "";

	const Row = FindURISchemeRow(Scheme);

	return CreateContainer<ResolvedURISchemeKind>(
		`ResolvedURIScheme:${Scheme}:${Key}`,

		{
			Authority,

			Key,

			Origin: RequestOrigin,

			OriginAllowed: URISchemeOriginAllows(Scheme, RequestOrigin),

			Path,

			Row,

			Scheme,

			Valid: ValidateURISchemeAuthorityPath(Scheme, Authority, Path),
		},
	);
};

/** Whether the ingress origin may name the URI's scheme. */
export const OriginMayUseURIScheme = (
	Value: unknown,

	RequestOrigin: Origin,
): boolean => {
	const Resolved = ResolveURIScheme(Value, RequestOrigin);

	return Resolved !== undefined && Resolved.Body.OriginAllowed;
};

export { IsURISchemeSyntax };
