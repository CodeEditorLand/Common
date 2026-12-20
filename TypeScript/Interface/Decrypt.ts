/**
 * # Common/TypeScript/Interface/Decrypt.ts: call-signature contract for AES-GCM decryption.
 *
 * @module Decrypt
 *
 * ## Contract
 *
 * - `Interface` (default export): `(Data: Uint8Array, Key: JsonWebKey["k"], Vector: Uint8Array) -> Promise<Uint8Array>`.
 * - `MUST` be implemented by `TypeScript/Function/Decrypt.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Decrypt` owns the Web Crypto call.
 * - Does not express IV length, key shape, or rejection on bad input; `Key` may be `undefined`.
 */

import type { JsonWebKey } from "@cloudflare/workers-types/experimental/index.js";

export default interface Interface {

	/**
	 * Decrypts AES-GCM ciphertext `Data` with `Key` and initialization vector `Vector`.
	 */
	(
		Data: Uint8Array,

		Key: JsonWebKey["k"],

		Vector: Uint8Array,
	): Promise<Uint8Array>;
}
