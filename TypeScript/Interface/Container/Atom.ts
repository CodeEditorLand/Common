/**
 * # Common/TypeScript/Interface/Container/Atom: minimal Entity/Container with no required child Containers.
 *
 * @module Interface/Container/Atom
 *
 * ## Contract
 *
 * - Primitive value atoms (Null, Bool, Number, Text, Bytes, List, Map) are slot
 *   payload types, not Container rows unless wrapped by a first-party Kind.
 * - Atom is the minimal Entity; it has no required child Containers.
 *
 * ## Limits
 *
 * - Type-only; no runtime wrapper is added for primitive values.
 */

/** Primitive atom payload: JSON-compatible value, bytes or bigint. */
export type AtomValue =
	| null
	| boolean
	| number
	| string
	| bigint
	| Uint8Array
	| readonly AtomValue[]
	| { readonly [Key: string]: AtomValue };

/** Minimal Entity/Container with no required child Containers. */
export type Atom = AtomValue;

/** Closed primitive atom names (no synonym atoms). */
export type AtomKind =
	| "Null"
	| "Bool"
	| "Number"
	| "Text"
	| "Bytes"
	| "List"
	| "Map"
	| "Tuple"
	| "Set"
	| "Option"
	| "Result"
	| "Either";

/** Closed AtomKind labels. */
export const AtomKind = {
	Bool: "Bool",

	Bytes: "Bytes",

	Either: "Either",

	List: "List",

	Map: "Map",

	Null: "Null",

	Number: "Number",

	Option: "Option",

	Result: "Result",

	Set: "Set",

	Text: "Text",

	Tuple: "Tuple",
} as const;
