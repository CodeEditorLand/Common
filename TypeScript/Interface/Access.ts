/**
 * # Common/TypeScript/Interface/Access.ts: call-signature contract for decrypting a stored view.
 *
 * @module Access
 *
 * ## Contract
 *
 * - `Interface` (default export): `(Key: JsonWebKey["k"], Identifier: ReturnType<Crypto["randomUUID"]>, KV: KVNamespace, View: string) -> Promise<unknown>`.
 * - `MUST` be implemented by `TypeScript/Function/Access.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Access` owns the read, decrypt, and view selection.
 * - The resolved value type `unknown` erases the accessed view's type; `Key` may be `undefined` (`JsonWebKey["k"]`); the type expresses no refusal (a failure resolves `undefined` instead of rejecting).
 */

import type {
	JsonWebKey,
	KVNamespace,
} from "@cloudflare/workers-types/experimental/index.js";

export default interface Interface {

	/**
	 * Reads the decrypted `View` property of the JSON stored in `KV` under `Identifier` with `Key`.
	 */
	(
		Key: JsonWebKey["k"],

		Identifier: ReturnType<Crypto["randomUUID"]>,

		KV: KVNamespace,

		View: string,
	): Promise<unknown>;
}
