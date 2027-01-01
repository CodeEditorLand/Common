/**
 * # Common/tests/TerminalRegistry.test.ts: terminal registry lookup, compatibility and fallback behavior tests.
 *
 * @module Common/tests/TerminalRegistry
 *
 * ## Contract
 *
 * - Shell, profile, environment, OSC, PTY and persistence lookups resolve the
 *   generated rows; `TerminalDefaultStepsFor` returns the ordered non-fallback
 *   steps and `TerminalFallbackFor` returns the platform fallback.
 * - `FindTerminalOSCRow(633, "EnvJson")` and `FindTerminalOSCRow(633, "EnvJSON")`
 *   resolve the same compatibility row; the Land parser code stays `EnvJSON`.
 * - `FindTerminalPersistenceRow("TerminalLayoutInfo")` delegates the
 *   `terminal:layoutInfo` storage key to `Common::IPC::Channel` without
 *   duplicating its literal.
 *
 * ## Limits
 *
 * - Static registry and lookup tests only; runtime profile resolution and
 *   environment merging are owned by Rust `Common::Terminal::{Resolve,Environment}`.
 */

import { describe, expect, it } from "vitest";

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
	TerminalPersistenceRows,
	TerminalPlatformMatches,
	TerminalProfiles,
	TerminalPTYBackends,
	TerminalShells,
} from "../TypeScript/Generated/TerminalRegistry.js";

describe("generated terminal registry", () => {
	it("binary-search lookup helpers resolve every generated row", () => {
		for (const Row of TerminalShells) {
			expect(FindTerminalShellByID(Row.ID)).toEqual(Row);
		}

		for (const Row of TerminalProfiles) {
			expect(FindTerminalProfile(Row.Name)).toEqual(Row);
		}

		for (const Row of TerminalEnvironmentRows) {
			expect(FindTerminalEnvironmentRow(Row.Symbol)).toEqual(Row);
		}

		for (const Row of TerminalPTYBackends) {
			expect(FindTerminalPTYBackend(Row.ID)).toEqual(Row);
		}

		for (const Row of TerminalPersistenceRows) {
			expect(FindTerminalPersistenceRow(Row.ID)).toEqual(Row);
		}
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
