import type Interface from "../Interface/Encrypt.js";

/**
 * @module Encrypt
 *
 */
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
