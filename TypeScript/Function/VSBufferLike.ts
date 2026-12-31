/**
 * # Common/TypeScript/Function/VSBufferLike.ts: the structural `VSBuffer` shape shared by transport clients.
 *
 * @module Common/TypeScript/Function/VSBufferLike
 *
 * ## Contract
 *
 * - Default-exported `VSBufferLike` interface: `{ buffer: Uint8Array; byteLength: number }`, the structural shape of Rest's compiled `VSBuffer`.
 * - `MUST` be the one owner for transport clients; Element-local declarations are compatibility re-exports only.
 * - Atom classification: the structural `{ buffer, byteLength }` shape is a
 *   slot payload atom; it is not a Container row.
 */

/** Structural `VSBuffer` shape from Rest's compiled `buffer.js`. */
export default interface Interface {
	readonly buffer: Uint8Array;

	readonly byteLength: number;
}
