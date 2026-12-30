/**
 * # Common/TypeScript/Interface/Uint8ArrayFromObject.ts: call-signature contract for byte-map conversion.
 *
 * @module Uint8ArrayFromObject
 *
 * ## Contract
 *
 * - `Interface` (default export): `(_Object: _Object) -> Promise<Uint8Array>`, where `_Object` is the numeric-index shape from `Interface/Object.ts`.
 * - `MUST` be implemented by `TypeScript/Function/Uint8ArrayFromObject.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Uint8ArrayFromObject` owns the dense-key, canonical-key, and `0..255` refusals.
 * - The type does not encode density, key spelling, or the byte range; the import of `Object` uses a `.ts` specifier unlike the `.js` specifiers elsewhere in this directory.
 */

import type _Object from "../Interface/Object.ts";

export default interface Interface {

	/** Converts a numeric-keyed object of byte values into a `Uint8Array`. */
	(_Object: _Object): Promise<Uint8Array>;
}
