/**
 * # Common/TypeScript/Interface/Ontology/Identity: canonical type identity.
 *
 * @module Interface/Ontology/Identity
 *
 * ## Contract
 *
 * - TypeID is the canonical identity of one TypeDescriptor and equals
 *   NoticeID/EntityID (Container row identity); FamilyID identifies a TypeFamily
 *   descriptor row. No separate type-identity registry exists.
 */

import type { EntityID, NoticeID } from "../Container.js";

/** Canonical type identity (NoticeID/EntityID of the TypeDescriptor row). */
export type TypeID = NoticeID;

/** Canonical family identity (NoticeID of the TypeFamily descriptor row). */
export type FamilyID = EntityID;
