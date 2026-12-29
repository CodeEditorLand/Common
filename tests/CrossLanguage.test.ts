/**
 * # Common/tests/CrossLanguage.test.ts: split generated cross-language DTO codec contract tests.
 *
 * @module Common/tests/CrossLanguage
 *
 * ## Contract
 *
 * - The Output family module (`TypeScript/Generated/Contract/CrossLanguage/Output.ts`)
 *   decodes the canonical `{ channel, value }` / `{ id, name }` wire shapes and
 *   the generated legacy aliases (`text`, `name`, `handle`, `label`, `id`),
 *   and encodes the canonical wire shape only.
 * - The Output module carries only the Output family: StatusBar/SourceControl
 *   codecs are not reachable from it, so a consumer that imports the Output
 *   family module does not evaluate the other contract families.
 * - The compatibility barrel (`CrossLanguage.ts`) re-exports the same codec
 *   bindings (object identity) as the per-family modules and the shared
 *   `Codec`/`JSONValue` module, and does not expose the internal compact
 *   `CodecRuntime` helpers.
 * - The generated compact runtime preserves the strict boundary contract for
 *   structs, tuples, arrays, referenced codecs, aliases and optional/nullable
 *   fields.
 * - Shared cross-family DTO types and their codecs (`AccessibilityInformation`)
 *   live in one family module and are reused by other family modules only
 *   through the generated imports.
 *
 * ## Limits
 *
 * - Pure codec behavior and export identity only; it does not type-check the
 *   generated modules (the Maintain tsrs/type gates own that).
 */

import { describe, expect, it } from "vitest";

import * as Barrel from "../TypeScript/Generated/Contract/CrossLanguage.js";

import * as Output from "../TypeScript/Generated/Contract/CrossLanguage/Output.js";

import {
	AccessibilityInformationCodec,
	StatusBarEntryPayloadCodec,
	StatusBarItemDTOCodec,
} from "../TypeScript/Generated/Contract/CrossLanguage/StatusBar.js";

import {
	SCMRawResourceCodec,
	SCMRawResourceSpliceCodec,
} from "../TypeScript/Generated/Contract/CrossLanguage/SourceControl.js";

import { StorageChangeEventDTOCodec } from "../TypeScript/Generated/Contract/CrossLanguage/Storage.js";

import {
	ITreeItemCheckboxStateCodec,
	ITreeItemLabelCodec,
} from "../TypeScript/Generated/Contract/CrossLanguage/TreeView.js";

describe("CrossLanguage Output family module", () => {
	it("decodes canonical and legacy Output payloads and encodes canonical wire JSON", () => {
		const Created = Output.OutputCreateDTOCodec.decode({
			handle: "git",
			label: "Git",
		});

		expect(Created).toEqual({ id: "git", name: "Git" });

		expect(Output.OutputCreateDTOCodec.encode(Created)).toEqual({
			id: "git",
			name: "Git",
		});

		const Appended = Output.OutputAppendDTOCodec.decode({
			name: "git",
			text: "line\n",
		});

		expect(Appended).toEqual({ channel: "git", value: "line\n" });

		expect(Output.OutputAppendDTOCodec.encode(Appended)).toEqual({
			channel: "git",
			value: "line\n",
		});

		const Replaced = Output.OutputReplaceDTOCodec.decode({
			handle: "git",
			text: "all",
		});

		expect(Replaced).toEqual({ channel: "git", value: "all" });

		expect(Output.OutputClearDTOCodec.decode({ name: "git" })).toEqual({
			channel: "git",
		});

		const Shown = Output.OutputShowDTOCodec.decode({
			handle: "git",
			preserveFocus: true,
			visible: false,
		});

		expect(Shown).toEqual({
			channel: "git",
			preserveFocus: true,
			visible: false,
		});

		expect(Output.OutputShowDTOCodec.encode(Shown)).toEqual({
			channel: "git",
			preserveFocus: true,
			visible: false,
		});

		expect(
			Output.OutputShowDTOCodec.encode(
				Output.OutputShowDTOCodec.decode({ id: "git" }),
			),
		).toEqual({ channel: "git" });

		expect(Output.OutputHideDTOCodec.decode({ handle: "git" })).toEqual({
			channel: "git",
		});

		expect(Output.OutputDisposeDTOCodec.decode({ name: "git" })).toEqual({
			channel: "git",
		});
	});

	it("preserves compact runtime boundary errors and omission semantics", () => {
		expect(() => Output.OutputCreateDTOCodec.decode({})).toThrow(
			"OutputCreateDTO.id: missing required field",
		);

		expect(() =>
			Output.OutputCreateDTOCodec.decode({ id: null, name: "Git" }),
		).toThrow("OutputCreateDTO.id: null is not allowed");

		expect(() =>
			Output.OutputCreateDTOCodec.decode({
				id: "git",
				name: "Git",
				extra: true,
			}),
		).toThrow("OutputCreateDTO.extra: unknown field");

		expect(() =>
			Output.OutputShowDTOCodec.decode({
				channel: "git",
				preserveFocus: null,
			}),
		).toThrow("OutputShowDTO.preserveFocus: null is not allowed");

		expect(
			Output.OutputShowDTOCodec.encode({ channel: "git", visible: true }),
		).toEqual({ channel: "git", visible: true });
	});

	it("carries only the Output family and not other contract families", () => {
		expect("OutputCreateDTOCodec" in Output).toBe(true);

		expect("StatusBarEntryPayloadCodec" in Output).toBe(false);

		expect("AccessibilityInformationCodec" in Output).toBe(false);
	});
});

describe("CrossLanguage compatibility barrel", () => {
	it("re-exports the same codec bindings as the split modules", () => {
		expect(Barrel.OutputCreateDTOCodec).toBe(
			Output.OutputCreateDTOCodec,
		);

		expect(Barrel.OutputAppendDTOCodec).toBe(
			Output.OutputAppendDTOCodec,
		);

		expect(Barrel.StatusBarEntryPayloadCodec).toBe(
			StatusBarEntryPayloadCodec,
		);

		expect(Barrel.AccessibilityInformationCodec).toBe(
			AccessibilityInformationCodec,
		);

		expect(Barrel.ITreeItemCheckboxStateCodec).toBe(
			ITreeItemCheckboxStateCodec,
		);

		expect("Define_Codec" in Barrel).toBe(false);

		expect("Define_Tuple_Codec" in Barrel).toBe(false);

		expect("CodecRuntime" in Barrel).toBe(false);
	});
});

describe("CrossLanguage compact runtime arrays, tuples and nullable fields", () => {
	it("round-trips arrays, tuples and referenced codecs through the shared runtime", () => {
		expect(
			StorageChangeEventDTOCodec.decode({
				isGlobalScope: false,
				keys: ["a", "b"],
			}),
		).toEqual({ isGlobalScope: false, keys: ["a", "b"] });

		expect(() =>
			StorageChangeEventDTOCodec.decode({
				isGlobalScope: false,
				keys: [1],
			}),
		).toThrow("StorageChangeEventDTO.keys[0]: expected a string");

		const Raw = [
			1,
			{ scheme: "file" },
			{},
			"tip",
			false,
			true,
			"ctx",
			null,
			null,
			null,
		];

		expect(SCMRawResourceCodec.decode(Raw)).toEqual(Raw);

		expect(SCMRawResourceCodec.encode(Raw)).toEqual(Raw);

		expect(() => SCMRawResourceCodec.decode([1])).toThrow(
			"SCMRawResource: expected 10 slots, received 1",
		);

		const Splice = SCMRawResourceSpliceCodec.decode([0, 1, [Raw]]);

		expect(Splice).toEqual([0, 1, [Raw]]);

		expect(SCMRawResourceSpliceCodec.encode(Splice)).toEqual([0, 1, [Raw]]);
	});

	it("omits optional nullable fields on both sides", () => {
		const Payload = { id: "entry-1", text: "Ready" };

		expect(
			StatusBarEntryPayloadCodec.decode({
				...Payload,
				name: null,
				priority: null,
			}),
		).toEqual(Payload);

		expect(
			StatusBarEntryPayloadCodec.encode({
				...Payload,
				name: null,
				priority: null,
			}),
		).toEqual(Payload);
	});
});

describe("CrossLanguage shared DTO types", () => {
	it("round-trips AccessibilityInformation and the TreeView payload that embeds it", () => {
		expect(
			AccessibilityInformationCodec.encode({
				label: "Toggle",
				role: "checkbox",
			}),
		).toEqual({ label: "Toggle", role: "checkbox" });

		expect(
			AccessibilityInformationCodec.decode({
				label: "Toggle",
				role: "checkbox",
			}),
		).toEqual({ label: "Toggle", role: "checkbox" });

		const State = ITreeItemCheckboxStateCodec.decode({
			isChecked: true,
			tooltip: "Include",
			accessibilityInformation: { label: "Include" },
		});

		expect(State).toEqual({
			isChecked: true,
			tooltip: "Include",
			accessibilityInformation: { label: "Include" },
		});
	});

	it("accepts null for required JSON fields and round-trips referenced codecs", () => {
		expect(ITreeItemLabelCodec.decode({ label: null })).toEqual({
			label: null,
		});

		expect(ITreeItemLabelCodec.encode({ label: null })).toEqual({
			label: null,
		});

		expect(() => ITreeItemLabelCodec.decode({})).toThrow(
			"ITreeItemLabel.label: missing required field",
		);

		const Entry = {
			entryId: "entry-1",
			alignLeft: true,
			name: "Ready",
			text: "$(check) Ready",
			accessibilityInformation: { label: "Ready" },
		};

		expect(StatusBarItemDTOCodec.decode(Entry)).toEqual(Entry);

		expect(StatusBarItemDTOCodec.encode(Entry)).toEqual(Entry);
	});
});
