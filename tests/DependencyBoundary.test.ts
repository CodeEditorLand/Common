/**
 * # Common/tests/DependencyBoundary.test.ts: static dependency-boundary ratchet for Element sources.
 *
 * ## Contract
 *
 * - `flags new cross-Element relative source imports against the recorded baseline`:
 *   every relative import/require in an Element's authored TypeScript/JavaScript/Astro
 *   source that resolves inside another Element is reported. The test passes only while
 *   the observed set equals the recorded baseline below.
 * - `requires workspace declarations for @codeeditorland package imports`: an Element
 *   that imports `@codeeditorland/<package>` must declare that package in its own
 *   `package.json`; pnpm links it to the sibling workspace package (`link:../<Element>`).
 *   Existing undeclared edges are recorded exactly in `UndeclaredPackageBaseline`.
 * - `flags cross-Element Rust path and include directives`: a Rust `#[path = "..."]` or
 *   `include!("...")` that resolves into another Element is reported; the current tree
 *   has none.
 *
 * ## Limits
 *
 * - Static text scan of imports and manifest declarations, not a resolver or compiler.
 * - Skips `Target`, `node_modules`, `Generated`, `Test`, `tests`, `Documentation`, `dist`.
 * - The baseline records existing debt with its reason; shrink it when an edge is fixed,
 *   never grow it. `LibraryMaintain::Boundary` remains the Rust build gate for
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
 * Existing cross-Element relative source edges. Each is debt, not a pattern:
 * - Rest -> Common: Rest's rewrite polyfills read Common base64 sources by relative path.
 *   Rest's package manifest does not declare `@codeeditorland/common`; move them to
 *   `@codeeditorland/common/Target/Function/*` once Rest's compiler resolves workspace links.
 * - Sky/Wind -> Common: `RecordDiagnostic` source imports in Sky's Progress/Diagnostic and
 *   Wind's MistWebSocketTransport exist because Common's Target artifact for that helper has
 *   not been rebuilt yet; both Elements already declare `@codeeditorland/common`.
 * - Sky -> Wind: astro.config.ts imports Wind's build-time config source before Wind's
 *   Target exists; Sky already declares `@codeeditorland/wind`.
 */
const RelativeImportBaseline: readonly string[] = [
	"Rest->Common|Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts|../../../../../Common/TypeScript/Function/DecodeBase64.js",
	"Rest->Common|Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts|../../../../../Common/TypeScript/Function/EncodeBytesBase64.js",
	"Rest->Common|Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts|../../../../../Common/TypeScript/Function/DecodeBase64.js",
	"Sky->Common|Element/Sky/Source/Function/Sky/Bridge/Diagnostic.ts|../../../../../Common/TypeScript/Function/RecordDiagnostic.js",
	"Sky->Common|Element/Sky/Source/Function/Sky/Bridge/Progress.ts|../../../../../Common/TypeScript/Function/RecordDiagnostic.js",
	"Sky->Wind|Element/Sky/astro.config.ts|../Wind/Source/Configuration/Defines",
	"Sky->Wind|Element/Sky/astro.config.ts|../Wind/Source/Configuration/Route/Plan/SelectTransport",
	"Sky->Wind|Element/Sky/astro.config.ts|../Wind/Source/Configuration/Route/Resolve/ResolveRoute",
	"Sky->Wind|Element/Sky/astro.config.ts|../Wind/Source/IPC/Channel",
	"Sky->Wind|Element/Sky/astro.config.ts|../Wind/Source/IPC/ChannelRouteMap",
	"Sky->Wind|Element/Sky/astro.config.ts|../Wind/Source/Service/TauriMainProcessService/Tier/Generated/RouteDispatch",
	"Wind->Common|Element/Wind/Source/Service/MistWebSocketTransport/Function/invoke.ts|../../../../../Common/TypeScript/Function/RecordDiagnostic.js",
	"Wind->Common|Element/Wind/Source/Service/MistWebSocketTransport/Trace/_WarnMalformedReply.ts|../../../../../Common/TypeScript/Function/RecordDiagnostic.js",
];

/**
 * Existing Element package imports without a matching `package.json` declaration.
 * Rest's rewrite polyfill sources import Wind's built Target modules while Rest declares no
 * `@codeeditorland/*` dependency (Wind depends on Rest, so declaring Wind in Rest would form a
 * pnpm workspace cycle). The polyfill text is resolved by Rest's rewrite/bundler path, not by
 * Rest's own runtime. Keep this list exact: new undeclared package imports fail the test.
 */
const UndeclaredPackageBaseline: readonly string[] = [
	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/FileProtocol.ts",
	"Rest|@codeeditorland/wind|Element/Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer.ts",
];

const ScriptImportPattern =
	/(?:from\s+|import\s*\(\s*|import\s+|require\s*\(\s*)["']([^"']+)["']/g;

const RustPathPattern = /#\[path\s*=\s*"([^"]+)"\]/g;

const RustIncludePattern = /include!\s*\(\s*"([^"]+)"\s*\)/g;

const PackageImportPattern = /^(@codeeditorland\/[a-z0-9-]+)(?:\/|$)/;

type ElementManifest = {
	readonly Owner: string;

	readonly Directory: string;

	readonly Name: string | undefined;

	readonly Declared: ReadonlySet<string>;
};

const CollectFiles = (Directory: string, Extensions: ReadonlySet<string>, Out: string[]): void => {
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
			if (!SkippedDirectories.has(Entry)) CollectFiles(Full, Extensions, Out);

			continue;
		}

		const Dot = Entry.lastIndexOf(".");

		if (Dot < 0 || !Extensions.has(Entry.slice(Dot))) continue;

		if (Entry.endsWith(".d.ts")) continue;

		Out.push(Full);
	}
};

const ToPosix = (Value: string): string => Value.replaceAll("\\", "/");

const OwnerOf = (RelativePath: string): string => RelativePath.split("/")[1] ?? "";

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
			Manifest = JSON.parse(readFileSync(join(Directory, "package.json"), "utf8"));
		} catch {
			continue;
		}

		const Declared = new Set<string>([
			...Object.keys(Manifest.dependencies ?? {}),
			...Object.keys(Manifest.devDependencies ?? {}),
			...Object.keys(Manifest.peerDependencies ?? {}),
			...Object.keys(Manifest.optionalDependencies ?? {}),
		]);

		Manifests.push({ Owner: Entry, Directory, Name: Manifest.name, Declared });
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

				const Target = resolve(dirname(File), Specifier);

				const RelativeTarget = ToPosix(relative(LandRoot, Target));

				if (!RelativeTarget.startsWith("Element/")) continue;

				const TargetOwner = OwnerOf(RelativeTarget);

				if (TargetOwner === Owner) continue;

				Observed.push(`${Owner}->${TargetOwner}|${RelativeFile}|${Specifier}`);
			}
		}

		expect(Observed.sort()).toEqual([...RelativeImportBaseline].sort());
	});

	it("requires workspace declarations for @codeeditorland package imports", () => {
		const Manifests = ReadElementManifests();

		const ByName = new Map(
			Manifests.filter((Each) => Each.Name).map((Each) => [Each.Name as string, Each]),
		);

		const Observed = new Set<string>();

		for (const File of ReadElementScripts()) {
			const RelativeFile = ToPosix(relative(LandRoot, File));

			const Owner = OwnerOf(RelativeFile);

			const OwnerManifest = Manifests.find((Each) => Each.Owner === Owner);

			if (!OwnerManifest) continue;

			const Text = readFileSync(File, "utf8");

			ScriptImportPattern.lastIndex = 0;

			let Match: RegExpExecArray | null;

			while ((Match = ScriptImportPattern.exec(Text)) !== null) {
				const PackageMatch = PackageImportPattern.exec(Match[1] ?? "");

				if (!PackageMatch) continue;

				const PackageName = PackageMatch[1] as string;

				const Target = ByName.get(PackageName);

				if (!Target || Target.Owner === Owner) continue;

				if (!OwnerManifest.Declared.has(PackageName)) {
					Observed.add(`${Owner}|${PackageName}|${RelativeFile}`);
				}
			}
		}

		expect([...Observed].sort()).toEqual([...UndeclaredPackageBaseline].sort());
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

			for (const Pattern of [RustPathPattern, RustIncludePattern]) {
				Pattern.lastIndex = 0;

				let Match: RegExpExecArray | null;

				while ((Match = Pattern.exec(Text)) !== null) {
					const Target = resolve(dirname(File), Match[1] ?? "");

					const RelativeTarget = ToPosix(relative(LandRoot, Target));

					if (!RelativeTarget.startsWith("Element/")) continue;

					const TargetOwner = OwnerOf(RelativeTarget);

					if (TargetOwner === Owner) continue;

					const Line = Text.slice(0, Match.index).split(/\r?\n/).length;

					Violations.push(`${RelativeFile}:${Line} -> ${RelativeTarget}`);
				}
			}
		}

		expect(Violations.sort()).toEqual([]);
	});
});
