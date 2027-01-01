/**
 * # Common/TypeScript/Function/NormalizeURIKey.ts: canonical comparison key for URI strings and URI DTO shapes.
 *
 * @module NormalizeURIKey
 *
 * ## Contract
 *
 * - `default(Value) -> string | undefined`: returns one canonical key for a URI
 *   string, URI component record (`{scheme, authority, path, query, fragment}`),
 *   tagged URI (`{external}` / `{href}`), or native path record (`{fsPath}` /
 *   `{path}` without a scheme, treated as `file`).
 * - `NormalizeURIComponents(Value, StrictDecode?) -> any`: converts a URI
 *   string, component record, tagged URI (`{external}` / `{href}`), or native
 *   path record (`{fsPath}` / `{path}`) into the five-field URI component
 *   record (`{scheme, authority, path, query, fragment}`) the ext host and
 *   workbench consume. It keeps component case, decodes a string pathname
 *   tolerantly (malformed escapes stay raw) unless `StrictDecode` is set, and
 *   returns nullish, non-URI, empty or unparseable input unchanged. This is the
 *   single component DTO converter; Cocoon and Sky delegate to it.
 * - Key shape is `scheme://authority/path[?query][#fragment]`; scheme and
 *   authority are lowercased, the path is percent-decoded (malformed escapes
 *   stay raw), backslashes become `/`, a leading Windows drive letter is
 *   lowercased and prefixed with `/`, and a `file` UNC path splits its host
 *   into the authority.
 * - Renderer URI components (`{scheme:"file", path:"/D:/..."}`), renderer URL
 *   text (`file:///d%3A/...`), and Mountain tagged `{external}` URIs all map
 *   to the same key (`file:///d:/...`).
 * - Returns `undefined` for non-URI strings (including plain native paths and
 *   Windows drive paths such as `D:\...`), arrays, nullish values, and objects
 *   that carry none of the recognized shapes.
 *
 * ## Limits
 *
 * - Query and fragment are kept verbatim (apart from a leading `?`/`#`), so
 *   query-parameter order is significant.
 * - `{fsPath}` is a native path and is not percent-decoded; `{path}` on a
 *   component record is decoded because component paths travel encoded on
 *   some wire paths.
 * - `NormalizeURIKey` is a comparison key, not a URI serializer: it never emits
 *   a string suitable for `URI.parse`.
 * - `NormalizeURIComponents` is a DTO converter, not a comparison key: it keeps
 *   the original scheme/authority case and the raw component path. With
 *   `StrictDecode` it throws on an unparseable URL or malformed path escape so
 *   strict callers can reject the input.
 * - The five-field component record is the external wire DTO boundary (ext
 *   host, workbench and renderer consume flat component records verbatim); the
 *   canonical in-process representation is `Container<URIComponentsKind>` with
 *   the `ToURIComponentsRow`/`FromURIComponentsRow` wire codec pair.
 * - `NormalizeURIKey` returns a plain string atom comparison key; it is not a
 *   Container row.
 */

import type { Container, Kind, NoFacets } from "../Interface/Container.js";
import { CreateContainer } from "./Container.js";

/** Flat five-field URI component wire DTO consumed by the ext host and workbench. */
export interface URIComponents {
	readonly scheme: string;

	readonly authority: string;

	readonly path: string;

	readonly query: string;

	readonly fragment: string;
}

/** Typed body of one URI components Container row. */
export interface URIComponentsBody {
	readonly scheme: string;

	readonly authority: string;

	readonly path: string;

	readonly query: string;

	readonly fragment: string;
}

/** Kind schema of one URI components Container row. */
export interface URIComponentsKind extends Kind {
	readonly Body: URIComponentsBody;

	readonly Name: "URIComponents";

	readonly Facets: NoFacets;
}

/** Canonical URI components Container row. */
export type URIComponentsRow = Container<URIComponentsKind>;

/** Maps the flat wire DTO onto the canonical URI components Container row. */
export const ToURIComponentsRow = (
	Components: URIComponents,
): URIComponentsRow =>
	CreateContainer<URIComponentsKind>(
		`URIComponents:${Components.scheme}:${Components.path}`,

		{
			authority: Components.authority,
			fragment: Components.fragment,
			path: Components.path,
			query: Components.query,
			scheme: Components.scheme,
		},
	);

/** Projects the canonical URI components Container row back onto the flat wire DTO. */
export const FromURIComponentsRow = (Row: URIComponentsRow): URIComponents => ({
	authority: Row.Body.authority,
	fragment: Row.Body.fragment,
	path: Row.Body.path,
	query: Row.Body.query,
	scheme: Row.Body.scheme,
});

const DecodePercentText = (Text: string): string => {
	try {
		return decodeURIComponent(Text);
	} catch {
		return Text;
	}
};

/** Normalizes separators, drive-letter case and the leading slash of a drive path. */
const NormalizePathText = (Path: string, Decode: boolean): string => {
	let Normalized = Decode ? DecodePercentText(Path) : Path;

	Normalized = Normalized.replace(/\\/g, "/");

	if (/^[A-Za-z]:/.test(Normalized)) Normalized = `/${Normalized}`;

	if (/^\/[A-Za-z]:/.test(Normalized)) {
		Normalized = "/" + Normalized[1]!.toLowerCase() + Normalized.slice(2);
	}

	return Normalized;
};

const KeyOfComponents = (
	Scheme: string,

	Authority: string,

	Path: string,

	Query: string,

	Fragment: string,
): string => {
	const LowerScheme = Scheme.toLowerCase();

	let LowerAuthority = Authority.toLowerCase();

	let NormalizedPath = Path;

	if (LowerScheme === "file" && NormalizedPath.startsWith("//")) {
		const Match = /^\/\/([^/]+)(\/.*)?$/.exec(NormalizedPath);

		if (Match) {
			LowerAuthority = Match[1]!.toLowerCase();

			NormalizedPath = Match[2] ?? "/";
		}
	}

	return `${LowerScheme}://${LowerAuthority}${NormalizedPath}${Query.length > 0 ? `?${Query.replace(/^\?/, "")}` : ""}${Fragment.length > 0 ? `#${Fragment.replace(/^#/, "")}` : ""}`;
};

/** Returns the canonical comparison key for a URI string or URI DTO shape. */
const NormalizeURIKey = (Value: unknown): string | undefined => {
	if (typeof Value === "string") {
		// A Windows drive path (`D:\...`, `D:/...`) looks like a one-letter
		// scheme; it is a native path, not a URI, and yields no key.
		if (/^[A-Za-z]:[\\/]/.test(Value)) return undefined;

		if (!/^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(Value)) return undefined;

		try {
			const Parsed = new URL(Value);

			return KeyOfComponents(
				Parsed.protocol.replace(/:$/, ""),

				Parsed.host,

				NormalizePathText(Parsed.pathname || "", true),

				Parsed.search.replace(/^\?/, ""),

				Parsed.hash.replace(/^#/, ""),
			);
		} catch {
			/* swallow-policy: justified expected malformed URI fallback */
			return undefined;
		}
	}

	if (!Value || typeof Value !== "object" || Array.isArray(Value)) {
		return undefined;
	}

	const Record = Value as Record<string, unknown>;

	if (typeof Record.scheme === "string" && typeof Record.path === "string") {
		return KeyOfComponents(
			Record.scheme,

			typeof Record.authority === "string" ? Record.authority : "",

			NormalizePathText(Record.path, true),

			typeof Record.query === "string" ? Record.query : "",

			typeof Record.fragment === "string" ? Record.fragment : "",
		);
	}

	for (const Tagged of ["external", "href"]) {
		if (typeof Record[Tagged] === "string") {
			return NormalizeURIKey(Record[Tagged]);
		}
	}

	const Native =
		typeof Record.fsPath === "string"
			? Record.fsPath
			: typeof Record.path === "string"
				? Record.path
				: undefined;

	if (Native !== undefined) {
		const Scheme =
			typeof Record.scheme === "string" ? Record.scheme : "file";

		let Path = NormalizePathText(
			Native,

			typeof Record.fsPath !== "string",
		);

		if (!Path.startsWith("/")) Path = `/${Path}`;

		return KeyOfComponents(Scheme, "", Path, "", "");
	}

	return undefined;
};

export default NormalizeURIKey;

/**
 * Converts a URI string or URI DTO shape into the five-field component record.
 * With `StrictDecode`, throws instead of keeping an unparseable URL or a
 * malformed percent escape raw.
 */
export const NormalizeURIComponents = (
	Value: any,

	StrictDecode = false,
): any => {
	if (Value === null || Value === undefined) return Value;

	if (
		typeof Value === "object" &&
		typeof Value.scheme === "string" &&
		typeof Value.path === "string"
	) {
		return {
			authority: Value.authority ?? "",

			fragment: Value.fragment ?? "",

			path: Value.path,

			query: Value.query ?? "",

			scheme: Value.scheme,
		};
	}

	if (typeof Value === "object") {
		// Legacy DTO spellings: `{ fsPath }`, `{ path }`, `{ href }`,
		// `{ external }`.
		for (const Key of ["href", "external"]) {
			if (typeof Value[Key] === "string") {
				return NormalizeURIComponents(Value[Key], StrictDecode);
			}
		}

		const Native =
			typeof Value.fsPath === "string"
				? Value.fsPath
				: typeof Value.path === "string"
					? Value.path
					: undefined;

		if (Native !== undefined) {
			let Slashed = Native.replace(/\\/g, "/");

			if (!Slashed.startsWith("/")) Slashed = `/${Slashed}`;

			return {
				authority: "",

				fragment: "",

				path: Slashed,

				query: "",

				scheme:
					typeof Value.scheme === "string" ? Value.scheme : "file",
			};
		}
	}

	if (typeof Value !== "string" || Value.length === 0) return Value;

	try {
		const Parsed = new URL(Value);

		let Pathname = Parsed.pathname || "";

		if (StrictDecode) {
			Pathname = decodeURIComponent(Pathname);
		} else {
			Pathname = DecodePercentText(Pathname);
		}

		return {
			authority: Parsed.host || "",

			fragment: Parsed.hash ? Parsed.hash.slice(1) : "",

			path: Pathname,

			query: Parsed.search ? Parsed.search.slice(1) : "",

			scheme: Parsed.protocol.replace(/:$/, ""),
		};
	} catch (Error) {
		if (StrictDecode) throw Error;

		return Value;
	}
};
