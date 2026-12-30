/**
 * # Common/TypeScript/Interface/Encrypt.ts: call-signature contract for AES-GCM encryption.
 *
 * @module Encrypt
 *
 * ## Contract
 *
 * - `Interface` (default export): `(Data: unknown, Key: string) -> Promise<Data>`.
 * - `MUST` be implemented by `TypeScript/Function/Encrypt.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Encrypt` owns the Web Crypto call and JSON serialization.
 * - The `Data` return type is the `{ Vector, Data }` byte-map shape; the type does not state that `Data` is JSON-serialized or that failures reject.
 */

import type Data from "../Interface/Data.js";

export default interface Interface {

	/**
	 * Encrypts `Data` as JSON with AES-GCM under `Key` and returns ciphertext and initialization vector.
	 */
	(Data: unknown, Key: string): Promise<Data>;
}
