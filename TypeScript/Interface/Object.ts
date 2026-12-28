/**
 * # Common/TypeScript/Interface/Object.ts: numeric-index object shape for byte maps.
 *
 * @module Uint8ArrayFromObject
 *
 * ## Contract
 *
 * - `Interface` (default export): `{ [key: number]: number }` - an object whose keys are numeric indices.
 * - Used as the `_Object` parameter shape of `Interface/Uint8ArrayFromObject` (mechanism: `import type _Object`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Uint8ArrayFromObject` owns dense-key, canonical-key, and `0..255` refusals.
 * - Does not encode density, canonical key spelling, or the byte range; any numeric key and value satisfies the type.
 * - Not referenced directly by `TypeScript/Function/Uint8ArrayFromObject`; it reaches the implementation through `Interface/Uint8ArrayFromObject`.
 */
export default interface Interface {

	[key: number]: number;
}
