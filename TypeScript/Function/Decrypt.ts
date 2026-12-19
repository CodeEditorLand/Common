import type Interface from "../Interface/Decrypt.js";

/**
 * # Common/TypeScript/Function/Decrypt.ts: AES-GCM decryption of a byte payload.
 *
 * @module Decrypt
 *
 * ## Contract
 *
 * - `default(Data, Key, Vector) -> Promise<Uint8Array>`: decrypts `Data` with AES-GCM (`tagLength: 128`, IV `Vector`) using a key imported from JWK `{ alg: "A256GCM", ext: true, k: Key ?? "", kty: "oct" }`.
 * - Refuses a bad key, ciphertext, or IV: `crypto.subtle.decrypt` rejects and the returned promise rejects with it (mechanism: rejected `Promise`).
 *
 * ## Limits
 *
 * - Does not validate the IV length (AES-GCM expects 12 bytes) or catch errors.
 * - `Key ?? ""` substitutes an empty key when `Key` is `undefined`.
 * - Obtains `crypto` from `@cloudflare/workers-types/experimental` via dynamic `import`.
 */

/** Decrypts `Data` with `Key` and initialization vector `Vector`. */
export default (async (...[Data, Key, Vector]) =>
	new Uint8Array(
		await (
			await import("@cloudflare/workers-types/experimental")
		).crypto.subtle.decrypt(
			{
				iv: Vector,
				name: "AES-GCM",
				tagLength: 128,
			},

			await (
				await import("@cloudflare/workers-types/experimental")
			).crypto.subtle.importKey(
				"jwk",

				{
					alg: "A256GCM",
					ext: true,
					k: Key ?? "",
					kty: "oct",
				},

				{
					name: "AES-GCM",
				},

				false,

				["encrypt", "decrypt"],
			),

			Data,
		),
	)) satisfies Interface as Interface;
