import type Interface from "../Interface/Redirect.js";

/**
 * # Common/TypeScript/Function/Redirect.ts: builds a redirect `Response`.
 *
 * @module Redirect
 *
 * ## Contract
 *
 * - `default(URL?, Status?) -> Promise<Response>`: returns `Response.redirect(URL ?? "", Status ?? 302)`.
 * - `Response` (named re-export): the `Response` class from `@cloudflare/workers-types/experimental/index.js`, loaded by top-level `await import`.
 *
 * ## Limits
 *
 * - Does not validate `URL` or `Status`; the platform `Response.redirect` throws on an invalid status or URL (mechanism: thrown `RangeError`/`TypeError`).
 * - The `Response` binding is declared after the default export and is only resolved when the function is called, after module evaluation.
 */

/** Returns a redirect response to `URL` with `Status`, defaulting to `""` and `302`. */
export default (async (...Option) =>
	Response.redirect(
		Option[0] ?? "",

		Option[1] ?? 302,
	)) satisfies Interface as Interface;

/** Cloudflare `Response` class re-exported for callers that build responses. */
export const { Response } =
	await import("@cloudflare/workers-types/experimental/index.js");
