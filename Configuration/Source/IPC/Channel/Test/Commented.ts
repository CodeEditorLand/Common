// Header prose that quotes a wire: `"header:example"` is not a channel.
export default {

	// RetiredChannel: "retired:channel",
	/* AlsoRetired: "also:retired", */
	// A doc line mentioning "doc:example" must not count either.
	LiveChannel: "live:channel",
} as const satisfies Readonly<Record<string, string>>;
