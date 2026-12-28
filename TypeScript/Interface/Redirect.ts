/**
 * # Common/TypeScript/Interface/Redirect.ts: call-signature contract for building a redirect response.
 *
 * @module Redirect
 *
 * ## Contract
 *
 * - `Interface` (default export): `(URL?: string, Status?: number) -> Promise<Response>`.
 * - `MUST` be implemented by `TypeScript/Function/Redirect.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Redirect` owns the call and the `""`/`302` defaults, which the type does not express.
 * - `Response` is Cloudflare's type from `@cloudflare/workers-types/experimental`.
 */

import type { Response } from "@cloudflare/workers-types/experimental/index.js";

export default interface Interface {

	/** Returns a redirect `Response` for `URL` with `Status`. */
	(URL?: string, Status?: number): Promise<Response>;
}
