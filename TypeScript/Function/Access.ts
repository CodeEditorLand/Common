/**
 * # Common/TypeScript/Function/Access.ts: decrypts a stored payload and returns one view of it.
 *
 * @module Access
 *
 * ## Contract
 *
 * - `default(Key, Identifier, KV, View) -> Promise<unknown>`: reads `{ Vector, Data }` as JSON from `KV.get(Identifier, { type: "json" })`, decrypts `Data` with `Key` and `Vector` through `./Decrypt.js`, parses the JSON, and returns its `View` property.
 * - `Uint8ArrayFromObject`: the default export of `./Uint8ArrayFromObject.js`, loaded by top-level `await import` into a module-local binding to turn `Vector` and `Data` into bytes.
 * - Refuses nothing: any failure is caught by an empty `catch` and resolves `undefined` (mechanism: `try/catch`).
 *
 * ## Limits
 *
 * - Returns `undefined` on a missing entry, decrypt failure, malformed JSON, or absent `View`; no error is reported.
 * - Does not validate `Vector`/`Data` beyond the `satisfies unknown as Data` cast; `Key ?? ""` substitutes an empty key when `Key` is `undefined`.
 */

import type Interface from "../Interface/Access.js";

import type Data from "../Interface/Data.js";

/** Returns the decrypted `View` property, or `undefined` when any step fails. */
export default (async (...[Key, Identifier, { get }, View]) => {
	try {
		const { Vector, Data } = (await get(Identifier, {
			type: "json",
		})) satisfies unknown as Data;

		return JSON.parse(
			(await import("buffer")).Buffer.from(
				await (
					await import("./Decrypt.js")
				).default(
					await Uint8ArrayFromObject(Data),

					Key ?? "",

					await Uint8ArrayFromObject(Vector),
				),
			).toString(),
		)[View];
	} catch {
		// swallow-policy: justified non-critical access fallback
	}
}) satisfies Interface as Interface;

/** Byte-map converter used to turn `Vector` and `Data` into bytes. */
const { default: Uint8ArrayFromObject } =
	await import("./Uint8ArrayFromObject.js");
