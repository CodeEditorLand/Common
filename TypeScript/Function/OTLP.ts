/**
 * # Common/TypeScript/Function/OTLP.ts: shared OTLP/HTTP span payload, timestamp, status and identifier helpers
 *
 * @module Common/TypeScript/Function/OTLP
 *
 * ## Contract
 *
 * - `NewTraceIdentifier(RandomHex)` / `NewSpanIdentifier(RandomHex)`: request 16-byte (32 lowercase hex) and 8-byte (16 lowercase hex) identifiers from the caller-supplied random source, so hosts keep their own random implementation and caching policy.
 * - `UnixNanoFromMilliseconds(Ms)` / `UnixNanoStringFromMilliseconds(Ms)`: floor the millisecond value and convert it to epoch nanoseconds as a bigint or decimal string, matching the Rust exporter timestamp unit.
 * - `OtlpSpanStatus(IsError, Message?)`: status code `2` for error names, `1` otherwise; an explicit message is included only when supplied.
 * - `BuildOTLPPayload(Input) -> { resourceSpans }`: build the one `resourceSpans`/`scopeSpans`/`spans` JSON shape with string attributes, `kind` 1, `endTimeUnixNano`, `startTimeUnixNano`, `spanId`, `traceId` and optional `events`; the object key order matches the previous host emitters.
 * - `MUST` preserve each host's resource attributes, scope name/version, span attributes/events and status message exactly; hosts keep transport, retry, batching, observer and collector-availability policy local.
 *
 * ## Limits
 *
 * - Does not generate randomness, cache identifiers, send HTTP, queue/batch spans or observe performance entries.
 * - Does not validate identifier width or timestamp range; callers supply values from their own source and clock.
 */

/** One OTLP string attribute pair before JSON encoding. */
export type OtlpAttribute = readonly [string, string];

/** Supplies lowercase random hex text of `Bytes` bytes. */
export type HexIdentifierSource = (Bytes: number) => string;

/** OTLP span status code used by the hosts: `1` ok, `2` error. */
export type OtlpStatusCode = 1 | 2;

/** One OTLP span status object. */
export interface OtlpStatus {
	readonly code: OtlpStatusCode;

	readonly message?: string;
}

/** One OTLP span event supplied by a host. */
export interface OtlpEvent {
	readonly attributes: ReadonlyArray<{
		readonly key: string;

		readonly value: { readonly stringValue: string };
	}>;

	readonly name: string;

	readonly timeUnixNano: string;
}

/** One span input for the shared OTLP payload builder. */
export interface OtlpSpanInput {
	readonly Attributes?: ReadonlyArray<OtlpAttribute>;

	readonly EndNano: string | bigint;

	readonly Events?: ReadonlyArray<OtlpEvent>;

	readonly Name: string;

	readonly SpanID: string;

	readonly StartNano: string | bigint;

	readonly Status: OtlpStatus;

	readonly TraceID: string;
}

/** One resource and scope batch for the shared OTLP payload builder. */
export interface OtlpResourceInput {
	readonly ResourceAttributes: ReadonlyArray<OtlpAttribute>;

	readonly ScopeName: string;

	readonly ScopeVersion: string;

	readonly Spans: ReadonlyArray<OtlpSpanInput>;
}

/** Mint one 32-hex-character trace identifier from the caller's random source. */
export const NewTraceIdentifier = (RandomHex: HexIdentifierSource): string =>
	RandomHex(16);

/** Mint one 16-hex-character span identifier from the caller's random source. */
export const NewSpanIdentifier = (RandomHex: HexIdentifierSource): string =>
	RandomHex(8);

/** Convert epoch milliseconds to epoch nanoseconds, truncating fractional milliseconds. */
export const UnixNanoFromMilliseconds = (Milliseconds: number): bigint =>
	BigInt(Math.floor(Milliseconds)) * 1_000_000n;

/** Convert epoch milliseconds to the decimal nanosecond string OTLP JSON carries. */
export const UnixNanoStringFromMilliseconds = (Milliseconds: number): string =>
	UnixNanoFromMilliseconds(Milliseconds).toString();

/** Build one OTLP status object; an error message is included only when supplied. */
export const OtlpSpanStatus = (IsError: boolean, Message?: string): OtlpStatus => {
	const code: OtlpStatusCode = IsError ? 2 : 1;

	return Message === undefined ? { code } : { code, message: Message };
};

const EncodeAttributes = (Attributes: ReadonlyArray<OtlpAttribute>) =>
	Attributes.map(([Key, Value]) => ({
		key: Key,

		value: { stringValue: Value },
	}));

/** Build one OTLP/HTTP JSON payload object from host-supplied resource and span data. */
export const BuildOTLPPayload = (Input: OtlpResourceInput) => ({
	resourceSpans: [
		{
			resource: {
				attributes: EncodeAttributes(Input.ResourceAttributes),
			},

			scopeSpans: [
				{
					scope: {
						name: Input.ScopeName,

						version: Input.ScopeVersion,
					},

					spans: Input.Spans.map((Span) => ({
						attributes: EncodeAttributes(Span.Attributes ?? []),

						endTimeUnixNano: String(Span.EndNano),

						...(Span.Events === undefined ? {} : { events: Span.Events }),

						kind: 1,

						name: Span.Name,

						spanId: Span.SpanID,

						startTimeUnixNano: String(Span.StartNano),

						status: Span.Status,

						traceId: Span.TraceID,
					})),
				},
			],
		},
	],
});
