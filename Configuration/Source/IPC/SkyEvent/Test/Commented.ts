// Header prose that quotes a URI: `"header:example"` is not an event.
export default {

	// RetiredEvent: "sky://retired/event",

	/* AlsoRetired: "sky://also/retired", */

	/**
	 * OldName: `"sky://doc/example"` - quoted in backticks, not live.
	 */
	LiveEvent: "sky://live/event",
} as const satisfies Readonly<Record<string, `sky://${string}`>>;
