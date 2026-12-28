/**
 * # Common/tests/PathLayout.test.ts: generated path-layout table, constants and validator tests.
 *
 * @module Common/tests/PathLayout
 *
 * ## Contract
 *
 * - `PathLayoutRows` carries every entry exactly once with its category, base
 *   and relative path.
 * - `PathLayout`, `PathLayoutBase` and `PathLayoutCategory` agree with every
 *   row.
 * - `ValidatePathLayout` returns no problems for the generated table and
 *   refuses an absolute, backslash, trailing-slash or traversal path.
 * - The pre-existing storage, build and manifest constants keep their exact
 *   relative values.
 *
 * ## Limits
 *
 * - Static table only; does not touch the filesystem or resolve absolute roots.
 */

import { describe, expect, it } from "vitest";

import {
	PathLayout,
	PathLayoutBase,
	PathLayoutCategory,
	PathLayoutRows,
	ValidatePathLayout,
	ValidatePathLayoutRows,
} from "../TypeScript/Generated/PathLayout.js";

describe("generated path layout", () => {
	it("declares one row per entry with unique names", () => {
		expect(PathLayoutRows.length).toBe(47);

		expect(new Set(PathLayoutRows.map((Each) => Each.entry)).size).toBe(
			PathLayoutRows.length,
		);
	});

	it("keeps the constants, bases and categories in agreement with the rows", () => {
		for (const Row of PathLayoutRows) {
			expect(PathLayout[Row.entry]).toBe(Row.relative);

			expect(PathLayoutBase[Row.entry]).toBe(Row.base);

			expect(PathLayoutCategory[Row.entry]).toBe(Row.category);
		}
	});

	it("keeps the pre-existing storage constants unchanged", () => {
		expect(PathLayout.UserDirectory).toBe("User");

		expect(PathLayout.GlobalStorageDirectory).toBe("User/globalStorage");

		expect(PathLayout.WorkspaceStorageDirectory).toBe(
			"User/workspaceStorage",
		);

		expect(PathLayout.WorkspaceStorageFile).toBe("storage.json");

		expect(PathLayout.KeybindingsLeaf).toBe("keybindings.json");

		expect(PathLayout.SettingsFile).toBe("User/settings.json");

		expect(PathLayout.HomeDataDirectory).toBe(".fiddee");
	});

	it("keeps the build, manifest and test-output constants unchanged", () => {
		expect(PathLayout.StoreFile).toBe("Target/Knowledge.redb");

		expect(PathLayout.GeneratedDirectory).toBe(".config/land/generated");

		expect(PathLayout.GeneratedProfilesDirectory).toBe(
			".config/land/generated/profiles",
		);

		expect(PathLayout.ProductManifest).toBe(
			"Element/Sky/Public/product.json",
		);

		expect(PathLayout.TauriConfiguration).toBe(
			"Element/Mountain/tauri.conf.json",
		);

		expect(PathLayout.TargetTempDirectory).toBe("Target/tmp");

		expect(PathLayoutBase.StoreFile).toBe("Repository");

		expect(PathLayoutBase.HomeDataDirectory).toBe("Home");

		expect(PathLayoutCategory.LogsDirectory).toBe("Runtime");

		expect(PathLayoutCategory.VerifyManifestFile).toBe("TestOutput");
	});

	it("validates the generated table cleanly", () => {
		expect(ValidatePathLayout()).toEqual([]);
	});

	it("refuses unclean relative paths", () => {
		const Unclean = [
			{
				base: "AppData",
				category: "Storage",
				entry: "Absolute",
				relative: "/User",
			},
			{
				base: "AppData",
				category: "Storage",
				entry: "Backslash",
				relative: "User\\settings.json",
			},
			{
				base: "AppData",
				category: "Storage",
				entry: "Trailing",
				relative: "User/",
			},
			{
				base: "AppData",
				category: "Storage",
				entry: "Traversal",
				relative: "User/../Target",
			},
			{
				base: "AppData",
				category: "Storage",
				entry: "Empty",
				relative: "",
			},
		] as const;

		for (const Row of Unclean) {
			expect(ValidatePathLayoutRows([Row]).length).toBeGreaterThan(0);
		}
	});
});
