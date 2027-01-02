/**
 * # Common/TypeScript/Function/TelemetryConfiguration.ts: shared OTLP telemetry environment keys, default endpoint and policy-driven parsing
 *
 * @module Common/TypeScript/Function/TelemetryConfiguration
 *
 * ## Contract
 *
 * - `DefaultPipe`, `CaptureKey`, `EmitKey`, `PipeKey`, `NodeEnvironmentKey` and `OpenTelemetryEndpointKey`: the one shared telemetry environment vocabulary and local collector endpoint fallback (`http://127.0.0.1:4318`).
 * - `TelemetryPolicy`: explicit per-host enable/DEV policy input: capture/emit defaults, switch spelling mode, empty-Pipe fallback and production disablement. Hosts keep their own DEV gate and choose a policy preset.
 * - `EnabledByDefaultPolicy`: capture and emit default true, only literal `"false"` disables, missing Pipe falls back to `DefaultPipe` and an empty Pipe is preserved.
 * - `ProductionAwarePolicy`: capture and emit default true, only `false`/`0`/`off`/`""` (trimmed and lowercased) disable, unset or empty Pipe falls back and a production context disables `Emit`.
 * - `StrictOptInPolicy`: capture and emit default false and enable only on literal `"true"`; missing Pipe falls back and empty Pipe is preserved.
 * - `ResolveTelemetryConfiguration(Environment, Policy, Production?)`: returns `{ Capture, Emit, Pipe }` without caching so hosts own module-load versus per-call reads; `Emit` always requires `Capture`.
 * - `MUST` keep `DefaultPipe` and the key spellings identical to Common Rust `Telemetry::Configuration::Default_Pipe` and the generated environment registry.
 *
 * ## Limits
 *
 * - Does not read `import.meta.env` or `process.env` directly: hosts supply the environment record and their own DEV/production gate, preserving bundler define folding.
 * - Does not cache and does not validate `Pipe` URLs.
 */

/** Shared OTLP environment key names. */
export const CaptureKey = "Capture";

/** Shared OTLP environment key names. */
export const EmitKey = "Emit";

/** Shared OTLP environment key names. */
export const PipeKey = "Pipe";

/** Shared runtime/define environment key name. */
export const NodeEnvironmentKey = "NODE_ENV";

/** Shared OTel endpoint fallback key name. */
export const OpenTelemetryEndpointKey = "OTEL_EXPORTER_OTLP_ENDPOINT";

/** Local OTLP/HTTP collector endpoint used when `Pipe` falls back. */
export const DefaultPipe = "http://127.0.0.1:4318";

/** Environment record supplied by one host. */
export type TelemetryEnvironment = Readonly<Record<string, string | undefined>>;

/** How one host spells its boolean switches. */
export type TelemetrySwitchMode = "ExactFalse" | "FalseWords" | "ExactTrue";

/** Explicit per-host enable policy for shared telemetry parsing. */
export interface TelemetryPolicy {
	readonly CaptureDefault: boolean;

	readonly EmitDefault: boolean;

	readonly SwitchMode: TelemetrySwitchMode;

	readonly EmptyPipeFallsBack: boolean;

	readonly ProductionDisables: boolean;
}

/** Resolved telemetry configuration row. */
export interface TelemetryConfigurationRow {
	readonly Capture: boolean;

	readonly Emit: boolean;

	readonly Pipe: string;
}

/** Default-on host policy: only literal `"false"` disables; unset Pipe falls back and empty Pipe is preserved. */
export const EnabledByDefaultPolicy: TelemetryPolicy = {
	CaptureDefault: true,

	EmitDefault: true,

	SwitchMode: "ExactFalse",

	EmptyPipeFallsBack: false,

	ProductionDisables: false,
};

/** Production-aware host policy: false words disable, empty Pipe falls back and production disables Emit. */
export const ProductionAwarePolicy: TelemetryPolicy = {
	CaptureDefault: true,

	EmitDefault: true,

	SwitchMode: "FalseWords",

	EmptyPipeFallsBack: true,

	ProductionDisables: true,
};

/** Strict opt-in host policy: only literal `"true"` enables; unset Pipe falls back and empty Pipe is preserved. */
export const StrictOptInPolicy: TelemetryPolicy = {
	CaptureDefault: false,

	EmitDefault: false,

	SwitchMode: "ExactTrue",

	EmptyPipeFallsBack: false,

	ProductionDisables: false,
};

/** Parse one telemetry switch with the host-selected spelling mode. */
export const ReadTelemetrySwitch = (
	Value: string | undefined,

	Fallback: boolean,

	Mode: TelemetrySwitchMode,
): boolean => {
	if (Value === undefined) return Fallback;

	if (Mode === "ExactFalse") return Value !== "false";

	if (Mode === "FalseWords") {
		return !["false", "0", "off", ""].includes(
			Value.trim().toLowerCase(),
		);
	}

	return Value === "true";
};

/** Resolve telemetry configuration from one host environment record and policy. */
export const ResolveTelemetryConfiguration = (
	Environment: TelemetryEnvironment,

	Policy: TelemetryPolicy,

	Production: boolean = false,
): TelemetryConfigurationRow => {
	const Capture = ReadTelemetrySwitch(
		Environment[CaptureKey],

		Policy.CaptureDefault,

		Policy.SwitchMode,
	);

	const Emit = ReadTelemetrySwitch(
		Environment[EmitKey],

		Policy.EmitDefault,

		Policy.SwitchMode,
	);

	const RawPipe = Environment[PipeKey];

	const Pipe =
		RawPipe === undefined ||
		(Policy.EmptyPipeFallsBack && RawPipe.length === 0)
			? DefaultPipe
			: RawPipe;

	return {
		Capture,

		Emit: Capture && Emit && !(Policy.ProductionDisables && Production),

		Pipe,
	};
};
