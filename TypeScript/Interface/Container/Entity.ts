/**
 * # Common/TypeScript/Interface/Container/Entity: the universal typed carrier for EntitySort.
 *
 * @module Interface/Container/Entity
 *
 * ## Contract
 *
 * - Carrier<EntitySort> = Entity = Container/Notice | Link | Facet | Channel |
 *   Placeholder | Atom.
 * - Every first-party concept with identity/status/provenance/relations is a
 *   Container<XSubject>; Link/Facet/Channel/Placeholder are Container aliases.
 *
 * ## Limits
 *
 * - Type-only; Atom is the only non-Container branch.
 */

import type { Atom } from "./Atom.js";
import type { ChannelNotice } from "./Channel.js";
import type { Container } from "./Container.js";
import type { Facet } from "./Facet.js";
import type { Kind } from "./Kind.js";
import type { Link, RelationMarker } from "./Link.js";
import type { Placeholder } from "./Placeholder.js";

/** Universal typed carrier for EntitySort. */
export type Entity =
	| Container<Kind>
	| Link<RelationMarker>
	| Facet
	| ChannelNotice
	| Placeholder
	| Atom;

/** Alias of Entity (the universal typed carrier). */
export type UniversalEntity = Entity;
