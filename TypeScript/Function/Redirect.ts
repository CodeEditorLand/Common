/**
 * # Common/TypeScript/Function/Redirect.ts: builds a redirect `Response`.
 *
 * @module Redirect
 *
 * ## Contract
 *
 * - `default(URL?, Status?) -> Promise<Response>`: returns `Response.redirect(URL ?? "", Status ?? 302)`.
 * - `Response`: the `Response` class from `@cloudflare/workers-types/experimental/index.js`, loaded by top-level `await import` into a module-local binding.
 *
 * ## Limits
 *
 * - Does not validate `URL` or `Status`; the platform `Response.redirect` throws on an invalid status or URL (mechanism: thrown `RangeError`/`TypeError`).
 * - The `Response` binding is declared after the default export and is only resolved when the function is called, after module evaluation.
 */

import type Interface from "../Interface/Redirect.js";

/** Returns a redirect response to `URL` with `Status`, defaulting to `""` and `302`. */
export default (async (...Option) =>
	Response.redirect(
		Option[0] ?? "",

		Option[1] ?? 302,
	)) satisfies Interface as Interface;

/** Cloudflare `Response` class used to build redirect responses. */
const { Response } =
	await import("@cloudflare/workers-types/experimental/index.js");
