/**
 * # Common/TypeScript/Interface/Ontology/Capabilities: closed Capability family and typed role/capability profiles.
 *
 * @module Interface/Ontology/Capabilities
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Capabilities: Capability is closed
 *   (Contain, Store, Organize, Notify, Announce, Transform, Separate, Generate,
 *   Observe, Reference); each capability maps to a canonical TypeRole and
 *   communication/structure capabilities are marked.
 * - CapabilityProfile is a typed { Roles, Capabilities } pair; descriptors and
 *   UniversalType carry multiple roles/capabilities (no inheritance tree, no
 *   stringly bag).
 * - Container is the Structure-family role (Container role: Contain/Store/
 *   Organize/Separate); Notice is the Information-family role (Subject/
 *   Communicator/Contained roles: Notify/Announce/Reference/Observe).
 */

import type { TypeRole } from "./Classification.js";

/** Closed capability family: what a type can do in the Container/Notice algebra. */
export type Capability =
	| "Contain"
	| "Store"
	| "Organize"
	| "Notify"
	| "Announce"
	| "Transform"
	| "Separate"
	| "Generate"
	| "Observe"
	| "Reference";

/** Closed Capability labels in stable order. */
export const Capability: {
	readonly Contain: "Contain";

	readonly Store: "Store";

	readonly Organize: "Organize";

	readonly Notify: "Notify";

	readonly Announce: "Announce";

	readonly Transform: "Transform";

	readonly Separate: "Separate";

	readonly Generate: "Generate";

	readonly Observe: "Observe";

	readonly Reference: "Reference";

	readonly All: readonly Capability[];
} = {
	All: [
		"Contain",

		"Store",

		"Organize",

		"Notify",

		"Announce",

		"Transform",

		"Separate",

		"Generate",

		"Observe",

		"Reference",
	],

	Announce: "Announce",

	Contain: "Contain",

	Generate: "Generate",

	Notify: "Notify",

	Observe: "Observe",

	Organize: "Organize",

	Reference: "Reference",

	Separate: "Separate",

	Store: "Store",

	Transform: "Transform",
};

/** Canonical role of one capability. */
export const CapabilityRole: Readonly<Record<Capability, TypeRole>> = {
	Announce: "Communicator",

	Contain: "Container",

	Generate: "Origin",

	Notify: "Communicator",

	Observe: "Observer",

	Organize: "Container",

	Reference: "Subject",

	Separate: "Origin",

	Store: "Container",

	Transform: "Origin",
};

/** Whether one capability is a communication capability (Notify/Announce). */
export const CommunicationCapabilities: readonly Capability[] = [
	"Notify",

	"Announce",
];

/** Whether one capability is a structure capability (Contain/Store/Organize/Separate). */
export const StructureCapabilities: readonly Capability[] = [
	"Contain",

	"Store",

	"Organize",

	"Separate",
];

/** Typed role/capability profile carried by descriptors and UniversalType. */
export interface CapabilityProfile {
	readonly Roles: readonly TypeRole[];

	readonly Capabilities: readonly Capability[];
}

/** Container = Structure-family role: Container role with structure capabilities. */
export const ContainerRoles: readonly TypeRole[] = ["Container"];

/** Container = Structure-family capabilities. */
export const ContainerCapabilities: readonly Capability[] = [
	"Contain",

	"Store",

	"Organize",

	"Separate",
];

/** Notice = Information-family role: Subject/Communicator/Contained roles. */
export const NoticeRoles: readonly TypeRole[] = [
	"Subject",

	"Communicator",

	"Contained",
];

/** Notice = Information-family capabilities. */
export const NoticeCapabilities: readonly Capability[] = [
	"Notify",

	"Announce",

	"Reference",

	"Observe",
];

/** Builds the canonical Container profile (Structure family role). */
export const ContainerProfile = (): CapabilityProfile => ({
	Capabilities: ContainerCapabilities,
	Roles: ContainerRoles,
});

/** Builds the canonical Notice profile (Information family role). */
export const NoticeProfile = (): CapabilityProfile => ({
	Capabilities: NoticeCapabilities,
	Roles: NoticeRoles,
});
