/**
 * # Common/TypeScript/Interface/Data.ts: stored ciphertext and initialization-vector shape.
 *
 * @module Data
 *
 * ## Contract
 *
 * - `Interface` (default export): `{ Vector: _Object; Data: _Object }`, where `_Object` is the numeric-index byte map from `Interface/Object.ts`.
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `Interface/Encrypt` returns `Uint8Array` values that are structurally assignable to `_Object`.
 * - The type does not enforce density, canonical keys, or the `0..255` byte range; `Function/Access` enforces them through `Uint8ArrayFromObject`.
 */

import type _Object from "./Object.js";

export default interface Interface {

	/** Initialization vector paired with `Data`. */
	Vector: _Object;

	/** Ciphertext bytes paired with `Vector`; `Access` converts it to a `Uint8Array` for `Decrypt`. */
	Data: _Object;
}
