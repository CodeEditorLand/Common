/**
 * # Common/tests/TerminalRegistry.test.ts: generated terminal registry tests.
 *
 * @module Common/tests/TerminalRegistry
 *
 * ## Contract
 *
 * - `TerminalShells`, `TerminalProfiles`, `TerminalDefaultSteps`,
 *   `TerminalEnvironmentRows`, `TerminalOSCRows`, `TerminalPTYBackends` and
 *   `TerminalPersistenceRows` carry the pinned upstream facts and Land behavior
 *   with unique ids and symbols.
 * - `TerminalShellTypeValues` keeps the 15 vanilla `extHostTypes`
 *   `TerminalShellType` entries Cocoon consumes.
 * - `FindTerminalOSCRow(633, "EnvJson")` and `FindTerminalOSCRow(633, "EnvJSON")`
 *   resolve the same compatibility row; the Land parser code stays `EnvJSON`.
 * - `TerminalDefaultStepsFor` returns the ordered non-fallback steps and
 *   `TerminalFallbackFor` returns the platform fallback.
 * - `TerminalPersistenceRows` delegates the `terminal:layoutInfo` storage key
 *   to `Common::IPC::Channel` without duplicating its literal.
 *
 * ## Limits
 *
 * - Static registry and lookup tests only; runtime profile resolution and
 *   environment merging are owned by Rust `Common::Terminal::{Resolve,Environment}`.
 */

import { describe, expect, it } from "vitest";

import * as GeneratedTerminalRegistry from "../TypeScript/Generated/TerminalRegistry.js";

import * as GeneratedTerminalConstants from "../TypeScript/Generated/TerminalRegistry/Constants.js";
import {
	FindTerminalEnvironmentRow,
	FindTerminalOSCRow,
	FindTerminalPersistenceRow,
	FindTerminalProfile,
	FindTerminalPTYBackend,
	FindTerminalShell,
	FindTerminalShellByID,
	ResolveTerminalPlatform,
	TerminalDefaultStepsFor,
	TerminalEnvironmentRows,
	TerminalFallbackFor,
	TerminalOSCBell,
	TerminalOSCPrefix,
	TerminalOSCRows,
	TerminalOSCVSCodeCodes,
	TerminalOSCVSCodePrefix,
	TerminalPersistenceRows,
	TerminalPlatformMatches,
	TerminalProfiles,
	TerminalPTYBackends,
	TerminalShells,
	TerminalShellTypeValues,
} from "../TypeScript/Generated/TerminalRegistry.js";

describe("generated terminal registry", () => {
	it("re-exports the compact constants module from the main projection", () => {
		expect(GeneratedTerminalRegistry.TerminalShellTypeValues).toBe(
			GeneratedTerminalConstants.TerminalShellTypeValues,
		);

		expect(GeneratedTerminalRegistry.TerminalOSCPrefix).toBe(
			GeneratedTerminalConstants.TerminalOSCPrefix,
		);

		expect(GeneratedTerminalRegistry.TerminalOSCVSCodeCodes).toBe(
			GeneratedTerminalConstants.TerminalOSCVSCodeCodes,
		);
	});


	it("declares unique rows and pinned counts", () => {
		expect(TerminalShells).toHaveLength(21);

		expect(TerminalProfiles).toHaveLength(12);

		expect(TerminalDefaultStepsFor("Windows")).toHaveLength(4);

		expect(TerminalDefaultStepsFor("Unix")).toHaveLength(9);

		expect(TerminalEnvironmentRows).toHaveLength(18);

		expect(TerminalOSCRows).toHaveLength(24);

		expect(TerminalPTYBackends).toHaveLength(4);

		expect(TerminalPersistenceRows).toHaveLength(18);

		expect(new Set(TerminalShells.map((Each) => Each.ID)).size).toBe(21);

		expect(new Set(TerminalShells.map((Each) => Each.Symbol)).size).toBe(
			21,
		);

		expect(new Set(TerminalOSCRows.map((Each) => Each.Symbol)).size).toBe(
			24,
		);

		expect(new Set(TerminalProfiles.map((Each) => Each.Name)).size).toBe(
			12,
		);
	});

	it("keeps the 15 vanilla TerminalShellType entries", () => {
		expect(TerminalShellTypeValues).toEqual({
			bash: 2,
			cmd: 7,
			commandprompt: 7,
			csh: 4,
			fish: 3,
			gitbash: 8,
			julia: 11,
			ksh: 5,
			node: 13,
			nushell: 12,
			powershell: 9,
			python: 10,
			sh: 1,
			xonsh: 14,
			zsh: 6,
		});

		expect(Object.keys(TerminalShellTypeValues)).toHaveLength(15);
	});

	it("resolves shell ids and aliases", () => {
		expect(FindTerminalShell("PowerShell")?.ID).toBe("pwsh");

		expect(FindTerminalShell("git bash")?.ID).toBe("gitbash");

		expect(FindTerminalShell("cmd.exe")?.ID).toBe("cmd");

		expect(FindTerminalShellByID("bash")?.LandType).toBe("Bash");

		expect(FindTerminalShellByID("cmd")?.LandType).toBe("Unknown");

		expect(FindTerminalShellByID("missing")).toBeUndefined();

		expect(FindTerminalProfile("Git Bash")?.Shell).toBe("gitbash");
	});

	it("keeps EnvJson and EnvJSON on the same compatibility row", () => {
		const Upstream = FindTerminalOSCRow(633, "EnvJson");

		const Land = FindTerminalOSCRow(633, "EnvJSON");

		expect(Upstream?.Symbol).toBe("VSCode_EnvironmentJSON");

		expect(Land?.Symbol).toBe("VSCode_EnvironmentJSON");

		expect(Upstream?.Code).toBe("EnvJson");

		expect(Land?.LandCode).toBe("EnvJSON");

		expect(Upstream?.Handled).toBe(true);

		expect(FindTerminalOSCRow(133, "A")?.Handled).toBe(false);

		expect(FindTerminalOSCRow(633, "P")?.LandFormat).toContain("cwd=");

		expect(TerminalOSCVSCodeCodes.EnvironmentJSON).toBe("EnvJSON");

		expect(TerminalOSCPrefix).toBe("\x1b]");

		expect(TerminalOSCBell).toBe("\x07");

		expect(TerminalOSCVSCodePrefix).toBe("\x1b]633;");
	});

	it("returns ordered default steps and platform fallbacks", () => {
		expect(
			TerminalDefaultStepsFor("Windows").map((Each) => Each.Order),
		).toEqual([0, 1, 2, 3]);

		expect(
			TerminalDefaultStepsFor("Unix").map((Each) => Each.Order),
		).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8]);

		expect(TerminalFallbackFor("Windows")?.Value).toBe("cmd.exe");

		expect(TerminalFallbackFor("Unix")?.Value).toBe("sh");

		expect(ResolveTerminalPlatform("win32")).toBe("Windows");

		expect(ResolveTerminalPlatform("darwin")).toBe("Unix");

		expect(ResolveTerminalPlatform("linux")).toBe("Unix");

		expect(TerminalPlatformMatches("Any", "linux")).toBe(true);

		expect(TerminalPlatformMatches("Windows", "linux")).toBe(false);
	});

	it("owns environment, PTY and persistence rows", () => {
		expect(FindTerminalEnvironmentRow("TermProgram")?.Value).toBe("vscode");

		expect(FindTerminalEnvironmentRow("VSCodeNonce")?.Key).toBe(
			"VSCODE_NONCE",
		);

		expect(FindTerminalPTYBackend("portable-pty")?.Status).toBe(
			"Implemented",
		);

		expect(FindTerminalPTYBackend("node-pty")?.Status).toBe("UpstreamOnly");

		expect(FindTerminalPTYBackend("winpty")?.Status).toBe("Removed");

		expect(FindTerminalPersistenceRow("DefaultProfile")?.Key).toBe(
			"terminal.integrated.defaultProfile",
		);

		const Storage = FindTerminalPersistenceRow("TerminalLayoutInfo");

		expect(Storage?.Key).toBe("");

		expect(Storage?.Owner).toContain("Common::IPC::Channel");
	});
});