import type Interface from "../Interface/Decrypt.js";

/**
 * @module Decrypt
 *
 */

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
