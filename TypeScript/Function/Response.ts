import type Interface from "../Interface/Response.js";

/**
 * # Common/TypeScript/Function/Response.ts: builds a JSON `Response`.
 *
 * @module Response
 *
 * ## Contract
 *
 * - `default(Message?, Status?) -> Promise<Response>`: returns `new Response(JSON.stringify(Message), { headers: { "Content-Type": "application/json;charset=utf-8" }, status: Status ?? 200 })`.
 * - `Response` (named re-export): the `Response` class from `@cloudflare/workers-types/experimental/index.js`, loaded by top-level `await import`.
 *
 * ## Limits
 *
 * - Does not validate `Message`; `JSON.stringify` throws on circular data and drops `undefined`/function values (mechanism: thrown `TypeError`, `undefined` body).
 * - The `Response` binding is declared after the default export and is only resolved when the function is called, after module evaluation.
 */

/** Returns `Message` serialized as JSON with `Status`, defaulting to `200`. */
export default (async (...Option) =>
	new Response(JSON.stringify(Option[0]), {
		headers: {
			"Content-Type": "application/json;charset=utf-8",
		},
		status: Option[1] ?? 200,
	})) satisfies Interface as Interface;

/** Cloudflare `Response` class re-exported for callers that build responses. */
export const { Response } =
	await import("@cloudflare/workers-types/experimental/index.js");
