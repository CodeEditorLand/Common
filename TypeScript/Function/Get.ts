import type Interface from "../Interface/Get.js";

/**
 * # Common/TypeScript/Function/Get.ts: recursively converts an object into a `Map`.
 *
 * @module Get
 *
 * ## Contract
 *
 * - `default(Instance) -> Promise<Map<any, any> | string>`: returns a string unchanged; otherwise copies each own enumerable property into a `Map`, recursing through `@Function/Get.js` only for values where `typeof value === "object"` and `!Array.isArray(value)`.
 * - `MUST` recurse only into non-array objects (mechanism: the `Array.isArray` guard); arrays and primitives are stored as values.
 *
 * ## Limits
 *
 * - A non-string, non-object input (including `null` and `undefined`) resolves to an empty `Map`.
 * - Does not walk the prototype chain (mechanism: `hasOwnProperty.call`), and ignores symbol keys.
 * - A nested `Map` is treated as a plain object and yields an empty `Map` (it has no own enumerable keys).
 */

/** Converts an object into a `Map`; returns a string input unchanged. */
export default (async (...[Instance]) => {
	if (typeof Instance === "string") {
		return Instance;
	}

	const _Map = new Map();

	if (typeof Instance === "object") {
		for (const Key in Instance) {
			if (Object.prototype.hasOwnProperty.call(Instance, Key)) {
				if (
					typeof Instance[Key] === "object" &&
					!Array.isArray(Instance[Key])
				) {
					_Map.set(
						Key,

						await (
							await import("@Function/Get.js")
						).default(Instance[Key]),
					);
				} else {
					_Map.set(Key, Instance[Key]);
				}
			}
		}
	}

	return _Map;
}) satisfies Interface as Interface;
