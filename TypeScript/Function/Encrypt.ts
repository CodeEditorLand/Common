/**
 * # Common/TypeScript/Function/Encrypt.ts: AES-GCM encryption of a JSON payload.
 *
 * @module Encrypt
 *
 * ## Contract
 *
 * - `default(Data, Key) -> Promise<{ Data: Uint8Array, Vector: Uint8Array }>`: generates a random 12-byte `Vector`, JSON-stringifies `Data`, and encrypts it with AES-GCM (`tagLength: 128`) using a key imported from JWK `{ alg: "A256GCM", ext: true, k: Key, kty: "oct" }`.
 * - Refuses a bad `Key`: `crypto.subtle.importKey` rejects and the returned promise rejects with it (mechanism: rejected `Promise`).
 *
 * ## Limits
 *
 * - Does not catch errors; circular or non-JSON-serializable `Data` rejects through `JSON.stringify`.
 * - `Key` is passed as `k` without a `?? ""` fallback; an `undefined` key rejects.
 * - Obtains `crypto` from `@cloudflare/workers-types/experimental` via dynamic `import`.
 */

import type Interface from "../Interface/Encrypt.js";

/** Encrypts `Data` as JSON and returns the ciphertext with its initialization vector. */
export default (async (...[Data, Key]) => {
	const Vector = (
		await import("@cloudflare/workers-types/experimental")
	).crypto.getRandomValues(new Uint8Array(12));

	return {
		Data: new Uint8Array(
			await (
				await import("@cloudflare/workers-types/experimental")
			).crypto.subtle.encrypt(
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
						k: Key,
						kty: "oct",
					},

					{
						name: "AES-GCM",
					},

					false,

					["encrypt", "decrypt"],
				),

				(await import("buffer")).Buffer.from(JSON.stringify(Data))
					.buffer,
			),
		),
		Vector,
	};
}) satisfies Interface as Interface;
