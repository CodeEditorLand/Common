/**
 * # Common/tests/DependencyBoundary.test.ts: static dependency-boundary ratchet for Element sources.
 *
 * ## Contract
 *
 * - `flags new cross-Element relative source imports against the recorded baseline`:
 *   every relative import/require in an Element's authored TypeScript/JavaScript/Astro
 *   source that resolves inside another Element is reported. The baseline is empty:
 *   all original and follow-up edges are gone. Cross-Element consumers use
 *   `@codeeditorland/<package>/...` workspace imports resolved through each
 *   package's exports map.
 * - `requires workspace declarations for @codeeditorland package imports`: an Element
 *   that imports `@codeeditorland/<package>` must declare that package in its own
 *   `package.json`; pnpm links it to the sibling workspace package (`link:../<Element>`).
 *   Existing undeclared edges are recorded exactly in `UndeclaredPackageBaseline`.
 * - `maps Common Function exports to authored types and generated Target runtime`: the
 *   `@codeeditorland/common/Target/Function/<Name>.js` subpath resolves its types from
 *   `TypeScript/Function/<Name>.ts` and its runtime from the Rest-compiled
 *   `Target/Function/<Name>.js`.
 * - `keeps the shared Rust route and marker contracts owned by Common`: Mountain reads
 *   Common's authored route tables and marker DTO directly, Vine re-exports the route
 *   tables instead of maintaining parallel definitions, and Maintain parses Common's
 *   table directory.
 * - `flags cross-Element Rust path and include directives`: a Rust `#[path = "..."]` or
 *   `include!("...")` that resolves into another Element is reported; the baseline is
 *   empty - every cross-Element Rust path/include edge is forbidden.
 *
 * ## Limits
 *
 * - Static text scan of imports and manifest declarations, not a resolver or compiler.
 * - Skips `Target`, `node_modules`, `Generated`, `Test`, `tests`, `Documentation`, `dist`.
 * - The baseline records existing debt with its reason; shrink it when an edge is fixed,
 *   never grow it. `Boundary` remains the Rust build gate for
 *   Element plane/owner, forbidden files, forbidden Cargo/npm dependencies and facades.
 */

import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

const ElementRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");

const LandRoot = resolve(ElementRoot, "..");

const SkippedDirectories = new Set([
	"Target",

	"target",

	"node_modules",

	"Generated",

	"Test",

	"tests",

	"Documentation",

	"dist",

	".astro",

	".turbo",

	".git",

	"Dependency",
]);

const ScriptExtensions = [".ts", ".mts", ".js", ".mjs", ".tsx", ".astro"];

/**
 * Existing cross-Element relative source edges. The burn-down is complete: every
 * consumer now imports through the owning workspace package.
 * - Rest -> Common: the rewrite polyfills import
 *   `@codeeditorland/common/Target/Function/{DecodeBase64,EncodeBytesBase64}.js`;
 *   Rest declares `@codeeditorland/common` and Common no longer depends on Rest.
 * - Sky/Wind -> Common: `RecordDiagnostic` is imported from
 *   `@codeeditorland/common/Target/Function/RecordDiagnostic.js`; the package
 *   exports map resolves its types from the authored `TypeScript/Function` source
 *   and its runtime from the Rest-compiled `Target/Function` artifact (the Sky and
 *   Wind vitest/Astro aliases already point at the source tree for tests/config).
 * - Sky -> Wind: `astro.config.ts` imports Wind's published build-time config
 *   outputs (`@codeeditorland/wind/Configuration/...` and `.../Target/...`); Wind's
 *   `prepublishOnly` runs before Sky's through the workspace task graph.
 */
const RelativeImportBaseline: readonly string[] = [];

/**
 * Cross-Element Rust path/include directives. The burn-down is complete: the
 * Rest-generated configuration projections now live in Mountain's generated
 * tree and are compiled from inside the Mountain crate root, so the baseline
 * is empty and new cross-Element directives fail.
 */
const RustPathBaseline: readonly string[] = [];

/**
 * Existing Element package imports without a matching `package.json` declaration.
 * Rest's rewrite polyfill sources import Wind's built Target modules. The polyfill text is
 * bundled by `Server::Polyfill`, which passes Wind as an explicit bundler alias; Rest's own
 * runtime never loads it. Declaring `@codeeditorland/wind` in Rest would form a pnpm
 * workspace cycle because Wind imports Rest's Target tree (`@codeeditorland/rest`). These
 * edges are therefore irreducible without moving polyfill ownership out of Rest; keep
 * this list exact: new undeclared package imports fail the test.
 */
const UndeclaredPackageBaseline: readonly string[] = [
	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts",

	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Class/IPCRendererImpl.ts",

	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/ChannelEvent/ResolveChannelEvent.ts",

	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Routing/CoerceTauriParameters.ts",

	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Function/Routing/MapChannelMethodToTauri.ts",

	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Value/FileSystemWirePrefix.ts",
];

const ScriptImportPattern =
	/(?:from\s+|import\s*\(\s*|import\s+|require\s*\(\s*)["']([^"']+)["']/g;

type ElementManifest = {
	readonly Owner: string;

	readonly Directory: string;

	readonly Name: string | undefined;

	readonly Declared: ReadonlySet<string>;
};

const CollectFiles = (
	Directory: string,

	Extensions: ReadonlySet<string>,

	Out: string[],
): void => {
	let Entries: string[];

	try {
		Entries = readdirSync(Directory);
	} catch {
		return;
	}

	for (const Entry of Entries) {
		const Full = join(Directory, Entry);

		let Stats;

		try {
			Stats = statSync(Full);
		} catch {
			continue;
		}

		if (Stats.isDirectory()) {
			if (!SkippedDirectories.has(Entry))
				CollectFiles(Full, Extensions, Out);

			continue;
		}

		const Dot = Entry.lastIndexOf(".");

		if (Dot < 0 || !Extensions.has(Entry.slice(Dot))) continue;

		if (Entry.endsWith(".d.ts")) continue;

		Out.push(Full);
	}
};

const ToPosix = (Value: string): string => Value.replaceAll("\\", "/");

const OwnerOf = (RelativePath: string): string =>
	RelativePath.split("/")[1] ?? "";

const ReadElementManifests = (): readonly ElementManifest[] => {
	const Manifests: ElementManifest[] = [];

	for (const Entry of readdirSync(ElementRoot)) {
		const Directory = join(ElementRoot, Entry);

		try {
			if (!statSync(Directory).isDirectory()) continue;
		} catch {
			continue;
		}

		let Manifest: {
			name?: string;

			dependencies?: Record<string, string>;

			devDependencies?: Record<string, string>;

			peerDependencies?: Record<string, string>;

			optionalDependencies?: Record<string, string>;
		};

		try {
			Manifest = JSON.parse(
				readFileSync(join(Directory, "package.json"), "utf8"),
			);
		} catch {
			continue;
		}

		const Declared = new Set<string>([
			...Object.keys(Manifest.dependencies ?? {}),
			...Object.keys(Manifest.devDependencies ?? {}),
			...Object.keys(Manifest.peerDependencies ?? {}),
			...Object.keys(Manifest.optionalDependencies ?? {}),
		]);

		Manifests.push({
			Declared,
			Directory,
			Name: Manifest.name,
			Owner: Entry,
		});
	}

	return Manifests;
};

const ReadElementScripts = (): readonly string[] => {
	const Files: string[] = [];

	const Extensions = new Set(ScriptExtensions);

	for (const Entry of readdirSync(ElementRoot)) {
		const Directory = join(ElementRoot, Entry);

		try {
			if (!statSync(Directory).isDirectory()) continue;
		} catch {
			continue;
		}

		CollectFiles(Directory, Extensions, Files);
	}

	return Files;
};

describe("dependency boundary", () => {
	it("flags new cross-Element relative source imports against the recorded baseline", () => {
		const Observed: string[] = [];

		for (const File of ReadElementScripts()) {
			const RelativeFile = ToPosix(relative(LandRoot, File));

			const Owner = OwnerOf(RelativeFile);

			const Text = readFileSync(File, "utf8");

			ScriptImportPattern.lastIndex = 0;

			let Match: RegExpExecArray | null;

			while ((Match = ScriptImportPattern.exec(Text)) !== null) {
				const Specifier = Match[1] ?? "";

				if (!Specifier.startsWith(".")) continue;

				const RelativeTarget = ToPosix(
					relative(LandRoot, resolve(dirname(File), Specifier)),
				);

				if (!RelativeTarget.startsWith("Element/")) continue;

				const TargetOwner = OwnerOf(RelativeTarget);

				if (TargetOwner === Owner) continue;

				Observed.push(
					`${Owner}->${TargetOwner}|${RelativeFile}|${Specifier}`,
				);
			}
		}

		expect(Observed.sort()).toEqual([...RelativeImportBaseline].sort());
	}, 60_000);

	it("requires workspace declarations for @codeeditorland package imports", () => {
		const Manifests = ReadElementManifests();

		const ByName = new Map(
			Manifests.filter((Each) => Each.Name).map((Each) => [
				Each.Name as string,

				Each,
			]),
		);

		const Observed = new Set<string>();

		for (const File of ReadElementScripts()) {
			const RelativeFile = ToPosix(relative(LandRoot, File));

			const Owner = OwnerOf(RelativeFile);

			const OwnerManifest = Manifests.find(
				(Each) => Each.Owner === Owner,
			);

			if (!OwnerManifest) continue;

			const Text = readFileSync(File, "utf8");

			ScriptImportPattern.lastIndex = 0;

			let Match: RegExpExecArray | null;

			while ((Match = ScriptImportPattern.exec(Text)) !== null) {
				const PackageMatch =
					/^(@codeeditorland\/[a-z0-9-]+)(?:\/|$)/.exec(
						Match[1] ?? "",
					);

				if (!PackageMatch) continue;

				const PackageName = PackageMatch[1] as string;

				const Target = ByName.get(PackageName);

				if (!Target || Target.Owner === Owner) continue;

				if (!OwnerManifest.Declared.has(PackageName)) {
					Observed.add(`${Owner}|${PackageName}|${RelativeFile}`);
				}
			}
		}

		expect([...Observed].sort()).toEqual(
			[...UndeclaredPackageBaseline].sort(),
		);
	});

	it("flags cross-Element Rust path and include directives", () => {
		const Files: string[] = [];

		const Extensions = new Set([".rs"]);

		for (const Entry of readdirSync(ElementRoot)) {
			const Directory = join(ElementRoot, Entry);

			try {
				if (!statSync(Directory).isDirectory()) continue;
			} catch {
				continue;
			}

			CollectFiles(Directory, Extensions, Files);
		}

		const Violations: string[] = [];

		for (const File of Files) {
			const RelativeFile = ToPosix(relative(LandRoot, File));

			const Owner = OwnerOf(RelativeFile);

			const Text = readFileSync(File, "utf8");

			for (const Pattern of [
				/#\[path\s*=\s*"([^"]+)"\]/g,

				/include!\s*\(\s*"([^"]+)"\s*\)/g,
			]) {
				Pattern.lastIndex = 0;

				let Match: RegExpExecArray | null;

				while ((Match = Pattern.exec(Text)) !== null) {
					const RelativeTarget = ToPosix(
						relative(
							LandRoot,

							resolve(dirname(File), Match[1] ?? ""),
						),
					);

					if (!RelativeTarget.startsWith("Element/")) continue;

					if (OwnerOf(RelativeTarget) === Owner) continue;

					Violations.push(
						`${RelativeFile}:${
							Text.slice(0, Match.index).split(/\r?\n/).length
						} -> ${RelativeTarget}`,
					);
				}
			}
		}

		expect(Violations.sort()).toEqual([...RustPathBaseline].sort());
	}, 60_000);

	it("maps Common Function exports to authored types and generated Target runtime", () => {
		const Manifest = JSON.parse(
			readFileSync(join(ElementRoot, "Common", "package.json"), "utf8"),
		) as { exports?: Record<string, unknown> };

		expect(Manifest.exports?.["./Target/Function/*.js"]).toEqual({
			default: "./Target/Function/*.js",
			types: "./TypeScript/Function/*.ts",
		});

		expect(Manifest.exports?.["./*"]).toBe("./*");
	});

	it("keeps the workspace manifest edges acyclic and declared", () => {
		const ReadManifest = (
			Owner: string,
		): Record<string, Record<string, string>> =>
			JSON.parse(
				readFileSync(join(ElementRoot, Owner, "package.json"), "utf8"),
			) as Record<string, Record<string, string>>;

		const Declared = (
			Manifest: Record<string, Record<string, string>>,
		): Set<string> =>
			new Set(
				[
					"dependencies",

					"devDependencies",

					"peerDependencies",

					"optionalDependencies",
				].flatMap((Field) => Object.keys(Manifest[Field] ?? {})),
			);

		const Common = Declared(ReadManifest("Common"));

		const Rest = Declared(ReadManifest("Rest"));

		const Sky = Declared(ReadManifest("Sky"));

		const Wind = Declared(ReadManifest("Wind"));

		expect(Common.has("@codeeditorland/rest")).toBe(false);

		expect(Rest.has("@codeeditorland/common")).toBe(true);

		expect(Rest.has("@codeeditorland/wind")).toBe(false);

		expect(Sky.has("@codeeditorland/common")).toBe(true);

		expect(Sky.has("@codeeditorland/wind")).toBe(true);

		expect(Wind.has("@codeeditorland/common")).toBe(true);
	});

	it("keeps the shared Rust route and marker contracts owned by Common", () => {
		const Read = (RelativePath: string): string =>
			readFileSync(join(LandRoot, RelativePath), "utf8");

		const MarkerContract = Read(
			"Element/Common/Configuration/Source/Contract/Diagnostic/DTO/MarkerData.rs",
		);

		expect(MarkerContract).toContain("pub struct Struct");

		expect(
			Read(
				"Element/Common/Configuration/Source/Contract/Diagnostic/DTO/MarkerSeverity.rs",
			),
		).toContain("pub enum Enum");

		const MountainDiagnostics = Read(
			"Element/Mountain/Configuration/Source/IPC/ReactorConformance/VSCode/Diagnostics.rs",
		);

		expect(MountainDiagnostics).toContain(
			"use Common::Contract::Diagnostic::DTO::{",
		);

		expect(MountainDiagnostics).toContain(
			"MarkerData::Struct as MarkerDataDTO",
		);

		expect(MountainDiagnostics).toContain(
			"MarkerSeverity::Enum as MarkerSeverity",
		);

		for (const Method of [
			"New",

			"ValidatePosition",

			"SetSource",

			"GetSeverity",

			"Error",

			"Warning",
		]) {
			expect(MarkerContract).toContain(`pub fn ${Method}(`);
		}

		for (const Table of ["Presets", "Profiles", "Overlays"]) {
			expect(
				Read(
					`Element/Common/Configuration/Source/Domain/Route/${Table}.rs`,
				),
			).toContain("pub const Const:");
		}

		for (const [Lookup, Table] of [
			["Preset", "Presets"],

			["Profile_Route", "Profiles"],

			["Overlay_Route", "Overlays"],
		]) {
			const Mountain = Read(
				`Element/Mountain/Configuration/Source/Route/Lookup/${Lookup}.rs`,
			);

			expect(Mountain).toContain(`use Common::Domain::Route::${Table};`);

			expect(Mountain).not.toContain("pub const Const:");

			expect(Mountain).not.toContain("Water");
		}

		for (const Table of ["Profiles", "Overlays"]) {
			const Vine = Read(
				`Element/Vine/Configuration/Source/Route/Table/${Table}.rs`,
			);

			expect(Vine).toContain(`&Common::Domain::Route::${Table}::Const;`);

			expect(Vine).not.toMatch(/pub const Const:[^=]+= &\[/);

			expect(Vine).not.toContain("Water");
		}

		expect(
			Read(
				"Element/Maintain/Configuration/Source/Build/Resolution/Route/Parse/RECORD.rs",
			),
		).toContain('"Element/Common/Configuration/Source/Domain/Route"');
	});
});
