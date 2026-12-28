/**
 * # Common/tests/GeneratedSinglePackage.test.ts: static single-package generated-artifact drift gate.
 *
 * @module Common/tests/GeneratedSinglePackage
 *
 * ## Contract
 *
 * - `no Element contains a byte-identical mirror of a Common generated artifact`:
 *   every checked-in generated TypeScript file under
 *   `Element/Common/TypeScript/Generated/**` and every generated Rust file under
 *   `Element/Common/Configuration/Source/Generated/**` is hashed once; any file
 *   under another Element with the same bytes is reported as a duplicate mirror.
 * - `exports the generated package subpath`: `@codeeditorland/common` maps
 *   `./Generated/*.js` types to `TypeScript/Generated/*.ts` and runtime to the
 *   Rest-compiled `Target/Generated/*.js`, mirroring the `Target/Function/*.js`
 *   workspace-dependency export.
 *
 * ## Limits
 *
 * - Static filesystem hash scan only; it does not run a generator, build, or
 *   type checker. Build output and dependency trees (`Target`, `target`,
 *   `node_modules`, `dist`, `.git`, `.astro`, `.turbo`) and `Documentation` are
 *   skipped; `Common` itself is the owner and is never a mirror candidate.
 */

import { createHash } from "node:crypto";

import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";

import { dirname, join, relative, resolve } from "node:path";

import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

const CommonRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");

const ElementRoot = resolve(CommonRoot, "..");

const LandRoot = resolve(ElementRoot, "..");

const CommonGeneratedRoots = [
	join(CommonRoot, "TypeScript", "Generated"),

	join(CommonRoot, "Configuration", "Source", "Generated"),
];

const SkippedDirectories = new Set([
	"Target",
	"target",
	"node_modules",
	"dist",
	".git",
	".astro",
	".turbo",
	"Documentation",
]);

function Sha256(At: string): string {
	return createHash("sha256").update(readFileSync(At)).digest("hex");
}

function Walk(At: string, Out: string[]): void {
	for (const Entry of readdirSync(At, { withFileTypes: true })) {
		const Full = join(At, Entry.name);

		if (Entry.isSymbolicLink()) continue;

		if (Entry.isDirectory()) {
			if (!SkippedDirectories.has(Entry.name)) Walk(Full, Out);
		} else if (Entry.isFile()) {
			Out.push(Full);
		}
	}
}

function Relative(At: string): string {
	return relative(LandRoot, At).replaceAll("\\", "/");
}

function CommonGeneratedFiles(): string[] {
	const Out: string[] = [];

	for (const Root of CommonGeneratedRoots) {
		if (existsSync(Root)) Walk(Root, Out);
	}

	return Out;
}

function OtherElementFiles(): string[] {
	const Out: string[] = [];

	for (const Entry of readdirSync(ElementRoot, { withFileTypes: true })) {
		if (!Entry.isDirectory() || Entry.name === "Common") continue;

		if (SkippedDirectories.has(Entry.name)) continue;

		Walk(join(ElementRoot, Entry.name), Out);
	}

	return Out;
}

describe("generated single package", () => {
	it("contains no byte-identical mirror of a Common generated artifact in another Element", () => {
		const CommonArtifacts = CommonGeneratedFiles().map((At) => ({
			At,

			Hash: Sha256(At),

			Size: statSync(At).size,
		}));

		const ByHash = new Map<string, string[]>();

		const Sizes = new Set<number>();

		for (const Artifact of CommonArtifacts) {
			Sizes.add(Artifact.Size);

			const Paths = ByHash.get(Artifact.Hash) ?? [];

			Paths.push(Relative(Artifact.At));

			ByHash.set(Artifact.Hash, Paths);
		}

		const Mirrors: string[] = [];

		for (const Candidate of OtherElementFiles()) {
			if (!Sizes.has(statSync(Candidate).size)) continue;

			const Owners = ByHash.get(Sha256(Candidate));

			if (Owners !== undefined) {
				Mirrors.push(`${Relative(Candidate)} <=> ${Owners.join(", ")}`);
			}
		}

		expect(CommonArtifacts.length).toBeGreaterThan(0);

		expect(Mirrors).toEqual([]);
	});

	it("exports the generated package subpath for workspace consumers", () => {
		const Manifest = JSON.parse(
			readFileSync(join(CommonRoot, "package.json"), "utf8"),
		) as { exports?: Record<string, unknown> };

		expect(Manifest.exports?.["./Generated/*.js"]).toEqual({
			default: "./Target/Generated/*.js",

			types: "./TypeScript/Generated/*.ts",
		});

		expect(Manifest.exports?.["./Target/Function/*.js"]).toEqual({
			default: "./Target/Function/*.js",

			types: "./TypeScript/Function/*.ts",
		});
	});
});
