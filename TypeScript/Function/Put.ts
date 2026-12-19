import type Interface from "../Interface/Put.js";

/**
 * # Common/TypeScript/Function/Put.ts: recursively converts a `Map` into a plain object.
 *
 * @module Put
 *
 * ## Contract
 *
 * - `default(Instance) -> Promise<unknown>`: for a `Map`, builds a plain object whose values are recursed through `@Function/Put.js` when they are `Map`s; any non-`Map` input is returned unchanged.
 *
 * ## Limits
 *
 * - Only `Map` is converted; other iterables, arrays, and plain objects pass through unchanged.
 * - Nested `Map`s are converted only when directly a value of the input `Map`; other object shapes are not traversed.
 * - Keys are used as property names, so non-string keys are coerced to strings.
 */

/** Converts a `Map` to a plain object; returns non-`Map` input unchanged. */
export default (async (...[Instance]) => {
	if (Instance instanceof Map) {
		const _Value = {} as {
			[key: string]: any | ReturnType<Interface>;
		};

		for (const [Key, Value] of Instance.entries()) {
			if (Value instanceof Map) {
				_Value[Key] = await (
					await import("@Function/Put.js")
				).default(Value);
			} else {
				_Value[Key] = Value;
			}
		}

		return _Value;
	}

	return Instance;
}) satisfies Interface as Interface;
