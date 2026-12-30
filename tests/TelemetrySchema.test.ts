/**
 * # Common/tests/TelemetrySchema.test.ts: telemetry-schema runtime validation and call-site drift tests.
 *
 * @module Common/tests/TelemetrySchema.test
 *
 * ## Contract
 *
 * - Unknown events, unknown properties, missing required properties and mistyped values are refused.
 * - Every hand-string event name still used at a Mountain `otel_span!`/`otel_event!` call site and every literal `land:*` mark in Sky resolves to a schema row.
 *
 * ## Limits
 *
 * - Reads Mountain/Sky source statically for call-site drift; does not run the Rust renderer (the Common build script validates and renders the projections).
 */

import { readdirSync, readFileSync, statSync } from "node:fs";

import { dirname, join, resolve } from "node:path";

import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

import {
	CreateTelemetryEvent,
	ResolveTelemetryEvent,
	TelemetryErrorName,
	TelemetryIPCSpanName,
	TelemetrySessionStartName,
	ValidateTelemetryEvent,
} from "../TypeScript/Generated/TelemetrySchema.js";

const LandRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

function Files(At: string, Suffix: string): string[] {

	const Out: string[] = [];

	for (const Entry of readdirSync(At)) {
		if (
			Entry === "Target" ||
			Entry === "target" ||
			Entry === "node_modules" ||
			Entry === "Documentation" ||
			Entry === "Generated"
		)

			continue;

		const Full = join(At, Entry);

		if (statSync(Full).isDirectory()) {
			Out.push(...Files(Full, Suffix));
		} else if (Entry.endsWith(Suffix)) {
			Out.push(Full);
		}
	}

	return Out;
}

describe("generated telemetry schema", () => {
	it("rejects unknown events, unknown properties, missing required properties and mistyped values", () => {
		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
				port: "9",
			}),
		).toMatchObject({ Ok: true });

		expect(ValidateTelemetryEvent("land:mist:server:stop", {})).toEqual({
			Ok: false,
			Refusal: "unknown-event",
		});

		expect(
			ValidateTelemetryEvent(
				"lifecycle:config:remerge-after-extension-scan",

				{},
			),
		).toEqual({ Ok: false, Refusal: "unknown-event" });

		expect(
			ResolveTelemetryEvent(
				"lifecycle:config:remerge-after-extension-scan",
			),
		).toBeUndefined();

		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
				bogus: "1",
				port: "9",
			}),
		).toEqual({ Ok: false, Refusal: "unknown-property" });

		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
			}),
		).toEqual({ Ok: false, Refusal: "missing-property" });

		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
				port: "not-a-number",
			}),
		).toEqual({ Ok: false, Refusal: "invalid-property-value" });

		expect(
			ValidateTelemetryEvent("land:echo:scheduler:start", {
				worker_count: "4",
			}),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent("land:echo:scheduler:start", {
				worker_count: "four",
			}),
		).toEqual({ Ok: false, Refusal: "invalid-property-value" });

		expect(() => CreateTelemetryEvent("land:unknown:event")).toThrow(
			/unknown-event/,
		);
	});

	it("resolves tier-templated and command-templated events", () => {
		expect(TelemetrySessionStartName("echo")).toBe(
			"land:echo:session:start",
		);

		expect(TelemetryErrorName("mist")).toBe("land:mist:error");

		for (const Tier of [
			"mountain",

			"air",

			"echo",

			"rest",

			"grove",

			"mist",

			"sidecar",

			"common",
		]) {
			expect(
				ValidateTelemetryEvent(TelemetrySessionStartName(Tier), {
					arch: "x86_64",
					os: "windows",
					pid: "1",
				}),
			).toMatchObject({ Ok: true });

			expect(
				ValidateTelemetryEvent(TelemetryErrorName(Tier), {
					error_message: "disk",
					error_tag: "io_error",
				}),
			).toMatchObject({ Ok: true });
		}

		expect(
			ValidateTelemetryEvent("land:nope:session:start", {
				arch: "x86_64",
				os: "windows",
				pid: "1",
			}),
		).toEqual({ Ok: false, Refusal: "unknown-event" });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", false),

				{ "ipc.command": "file:readFile" },
			),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", true),

				{ "ipc.command": "file:readFile" },
			),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", false),

				{},
			),
		).toEqual({ Ok: false, Refusal: "missing-property" });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", false),

				{ extra: "x", "ipc.command": "file:readFile" },
			),
		).toEqual({ Ok: false, Refusal: "unknown-property" });

		expect(
			ValidateTelemetryEvent("land:mountain:ipc:", { "ipc.command": "" }),
		).toEqual({ Ok: false, Refusal: "unknown-event" });
	});

	it("validates browser mark details against declared mark properties only", () => {
		expect(
			ValidateTelemetryEvent("land:browserproxy:proxy:probe", {
				available: "true",
			}),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent("land:browserproxy:proxy:probe", {
				available: "maybe",
			}),
		).toEqual({ Ok: false, Refusal: "invalid-property-value" });

		expect(
			ValidateTelemetryEvent("land:bootstrap:start", {
				available: "true",
			}),
		).toEqual({ Ok: false, Refusal: "unknown-property" });
	});
});

describe("telemetry call-site drift", () => {
	function Invocations(Text: string, Pattern: RegExp): string[] {
		const Out: string[] = [];

		for (const Match of Text.matchAll(Pattern)) {
			const Open = (Match.index ?? 0) + Match[0].lastIndexOf("(");

			let Depth = 0;

			let InString: string | null = null;

			let Escaped = false;

			for (let Index = Open; Index < Text.length; Index++) {
				const Char = Text[Index];

				if (InString) {
					if (Escaped) Escaped = false;

					else if (Char === "\\") Escaped = true;

					else if (Char === InString) InString = null;

					continue;
				}

				if (Char === '"' || Char === "'" || Char === "`") {
					InString = Char;

					continue;
				}

				if (Char === "(") Depth++;

				else if (Char === ")") {
					Depth--;

					if (Depth === 0) {
						Out.push(Text.slice(Open + 1, Index));

						break;
					}
				}
			}
		}

		return Out;
	}

	it("every remaining Mountain otel_span!/otel_event! literal resolves to a schema row", () => {
		const Unknown: string[] = [];

		for (const File of Files(
			resolve(LandRoot, "Element/Mountain/Configuration/Source"),

			".rs",
		)) {
			const Text = readFileSync(File, "utf8");

			for (const Match of Text.matchAll(
				/otel_(?:span|event)!\s*\(\s*"([^"]+)"/g,
			)) {
				if (!ResolveTelemetryEvent(Match[1]))

					Unknown.push(`${File}: ${Match[1]}`);
			}
		}

		expect(Unknown).toEqual([]);
	}, 60000);

	it("Mountain otel_span!/otel_event! call sites use generated event and attribute constants", () => {
		const Offenders: string[] = [];

		let Count = 0;

		for (const File of Files(
			resolve(LandRoot, "Element/Mountain/Configuration/Source"),

			".rs",
		)) {
			const Code = readFileSync(File, "utf8")
				.split("\n")
				.filter((Line) => !/^\s*\/\//.test(Line))
				.join("\n");

			for (const Invocation of Invocations(
				Code,

				/otel_(?:span|event)!\s*\(/g,
			)) {
				Count++;

				const EventExpression = Invocation.split(",")[0]?.trim() ?? "";

				if (EventExpression.startsWith('"'))

					Offenders.push(
						`${File}: literal event name ${EventExpression}`,
					);

				if (
					!EventExpression.includes(
						"Common::Generated::TelemetrySchema::Event::",
					) &&
					!/^&?SpanName\b/.test(EventExpression)
				)

					Offenders.push(
						`${File}: untyped event expression ${EventExpression}`,
					);

				if (
					/\(\s*"(?:address|arch|diagnostics\.[a-z_]+|error|error_message|error_tag|event\.name|exthost\.[a-z]+|extension\.[a-z]+|handle|ipc\.command|lifecycle\.[a-z]+|method|os|outcome|pid|port|rpc\.[a-z]+|sidecar|telemetry\.source|tile\.[a-z]+|track\.[a-z]+|update\.[a-z]+|validation|viewType|worker_count)"/.test(
						Invocation,
					)
				)

					Offenders.push(
						`${File}: hand attribute key in ${EventExpression}`,
					);
			}
		}

		expect(Count).toBeGreaterThan(25);

		expect(Offenders).toEqual([]);
	}, 60000);

	it("Mountain IPC span labels use the generated ipc.command constant", () => {
		const RecordSource = readFileSync(
			resolve(
				LandRoot,

				"Element/Mountain/Configuration/Source/IPC/ReactorObservation/Record.rs",
			),

			"utf8",
		);

		expect(RecordSource).not.toContain('("ipc.command"');

		expect(RecordSource).toContain("OTelAttributes::IPCCommand");
	});

	it("Common Capture::Event exposes no unvalidated string emit entry", () => {
		const Source = readFileSync(
			resolve(
				LandRoot,

				"Element/Common/Configuration/Source/Communication/Telemetry/Capture/Event.rs",
			),

			"utf8",
		);

		expect(Source).not.toMatch(/pub fn Fn\s*\(/);

		expect(Source).toContain("pub fn Try_Fn");

		expect(Source).toContain("pub fn Typed");
	});

	it("Mountain instrumentation macros route through schema-checked emitters", () => {
		const Root = resolve(
			LandRoot,

			"Element/Mountain/Configuration/Source/Diagnostics",
		);

		const SpanMacro = readFileSync(
			resolve(Root, "Macro/OTelSpan.rs"),

			"utf8",
		);

		const EventMacro = readFileSync(
			resolve(Root, "Macro/OTelEvent.rs"),

			"utf8",
		);

		expect(SpanMacro).toContain("EmitSpan::Checked");

		expect(SpanMacro).not.toContain("EmitSpan::Fn");

		expect(EventMacro).toContain("EmitEvent::Checked");

		expect(EventMacro).not.toContain("EmitEvent::Fn");

		const SpanEmit = readFileSync(
			resolve(Root, "Emit/EmitSpan.rs"),

			"utf8",
		);

		const EventEmit = readFileSync(
			resolve(Root, "Emit/EmitEvent.rs"),

			"utf8",
		);

		expect(SpanEmit).toContain("Event::Resolve(Name)");

		expect(EventEmit).toContain("Event::Resolve(Name)");
	});

	it("Cocoon OTLP bridge validates first-party land:* spans against the generated schema", () => {
		const Source = readFileSync(
			resolve(
				LandRoot,

				"Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts",
			),

			"utf8",
		);

		expect(Source).toContain("ResolveTelemetryEvent");

		expect(Source).toContain('Name.startsWith("land:")');
	});

	it("direct Mountain emitter literals are limited to the documented deferred rows", () => {
		const Deferred = new Set([
			"mountain:feature:availability",

			"mountain:feature:fallback",

			"mountain.feature.fallback",
		]);

		const Literals: string[] = [];

		const Dynamic: string[] = [];

		for (const File of Files(
			resolve(LandRoot, "Element/Mountain/Configuration/Source"),

			".rs",
		)) {
			const Text = readFileSync(File, "utf8")
				.split("\n")
				.filter((Line) => !/^\s*\/\//.test(Line))
				.join("\n");

			for (const Invocation of Invocations(
				Text,

				/Diagnostics::Emit::(?:EmitSpan|EmitEvent|EmitMetric)::Fn\(/g,
			)) {
				const First = Invocation.trim().split(",")[0]?.trim() ?? "";

				if (First.startsWith('"') && First.endsWith('"'))

					Literals.push(First.slice(1, -1));

				else Dynamic.push(First);
			}
		}

		expect([...new Set(Literals)].sort()).toEqual([...Deferred].sort());

		expect(Dynamic.sort()).toEqual([
			"Metric.name.as_str()",

			"Name",

			"Span.name.as_str()",
		]);
	});

	it("every literal land:* mark in Sky resolves to a generated mark row", () => {
		const Unknown: string[] = [];

		for (const File of Files(
			resolve(LandRoot, "Element/Sky/Source"),

			".ts",
		).concat(Files(resolve(LandRoot, "Element/Sky/Source"), ".astro"))) {
			const Text = readFileSync(File, "utf8");

			for (const Match of Text.matchAll(/land:[A-Za-z0-9_.:-]+/g)) {
				const Name = Match[0];

				if (Name.endsWith(":") || Name.includes("${")) continue;

				if (!ResolveTelemetryEvent(Name))

					Unknown.push(`${File}: ${Name}`);
			}
		}

		expect(Unknown).toEqual([]);
	});

	it("Sky mark and measure call sites use generated TelemetryEvents constants", () => {
		const Offenders: string[] = [];

		let GeneratedUses = 0;

		const SkyFiles = Files(
			resolve(LandRoot, "Element/Sky/Source"),

			".ts",
		).concat(Files(resolve(LandRoot, "Element/Sky/Source"), ".astro"));

		for (const File of SkyFiles) {
			const Text = readFileSync(File, "utf8");

			GeneratedUses += [
				...Text.matchAll(/TelemetryEvents\.[A-Za-z0-9_]+/g),
			].length;

			for (const Invocation of Invocations(
				Text,

				/performance\.(?:mark|measure)\(/g,
			)) {
				const First = Invocation.trim().split(",")[0]?.trim() ?? "";

				if (/^["'`]land:/.test(First) && !First.includes("${"))

					Offenders.push(`${File}: literal mark name ${First}`);
			}

			const HasStaticLandMark = [
				...Text.matchAll(/performance\.(?:mark|measure)\(/g),
			].some((Match) => {
				const Rest = Text.slice(Match.index ?? 0);

				const Open = Rest.indexOf("(");

				const First = Rest.slice(Open + 1)
					.trim()
					.split(",")[0]
					?.trim();

				return (
					First !== undefined &&
					/^["'`]land:/.test(First) &&
					!First.includes("${")
				);
			});

			if (
				(Text.includes("TelemetryEvents.") || HasStaticLandMark) &&
				!Text.includes("Generated/TelemetrySchema.js") &&
				!Text.includes("Generated/TelemetrySchema/Constants.js")
			)

				Offenders.push(
					`${File}: mark site without the generated telemetry schema import`,
				);
		}

		expect(GeneratedUses).toBeGreaterThanOrEqual(50);

		expect(Offenders).toEqual([]);
	}, 60000);
});
