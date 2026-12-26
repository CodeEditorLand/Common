/**
 * # Common/TypeScript/Interface/Response.ts: call-signature contract for building a JSON response.
 *
 * @module Response
 *
 * ## Contract
 *
 * - `Interface` (default export): `(Message?: unknown, Status?: number) -> Promise<Response>`.
 * - `MUST` be implemented by `TypeScript/Function/Response.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Response` owns JSON serialization, the JSON `Content-Type`, and the `200` default, none of which the type expresses.
 * - `Response` is Cloudflare's type from `@cloudflare/workers-types/experimental`.
 */

import type { Response } from "@cloudflare/workers-types/experimental/index.js";

export default interface Interface {

	/** Returns a JSON `Response` built from `Message` with `Status`. */
	(Message?: unknown, Status?: number): Promise<Response>;
}
