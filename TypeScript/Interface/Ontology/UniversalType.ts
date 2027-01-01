/**
 * # Common/TypeScript/Interface/Ontology/UniversalType: typed metadata view over one type descriptor.
 *
 * @module Interface/Ontology/UniversalType
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::UniversalType: UniversalType =
 *   Container<UniversalTypeKind> is a metadata view holding an optional
 *   TypeDescriptor row plus its typed Roles and Capabilities (multiple
 *   allowed); it is not a parallel root and never re-declares descriptor rows.
 * - Absence law L7: the optional descriptor is TypeDescriptor | undefined;
 *   validation refuses a view without a descriptor, roles or capabilities.
 */

import type { Container, Facets, Kind } from "../Container.js";
import type { Capability } from "./Capabilities.js";
import type { TypeRole } from "./Classification.js";
import type { TypeDescriptor } from "./Descriptor.js";

/** Typed body row of one UniversalType Container. */
export interface UniversalTypeRow {
	readonly Descriptor: TypeDescriptor | undefined;

	readonly Roles: readonly TypeRole[];

	readonly Capabilities: readonly Capability[];
}

/** Kind of the canonical UniversalType metadata view. */
export interface UniversalTypeKind extends Kind {
	readonly Body: UniversalTypeRow;

	readonly Name: "UniversalType";

	readonly Facets: Facets;
}

/** Canonical universal type metadata view: Container<UniversalTypeKind>. */
export type UniversalType = Container<UniversalTypeKind>;
