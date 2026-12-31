/**
 * # Common/TypeScript/Interface/Ontology/Instances: TypeSchema and TypeInstance aliases.
 *
 * @module Interface/Ontology/Instances
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Instances: TypeSchema is the canonical Kind
 *   schema (typed slots + Name + Validate hook); TypeSchemaRow is the schema
 *   carrier payload { Name, Columns, Shape, Version }.
 * - TypeInstance<Subject extends TypeSchema = TypeDescriptorKind> is a
 *   Container<Subject> row instance of that schema; TypeInstanceID is TypeID.
 * - No parallel instance type exists: every instance is a Container<Subject> row.
 */

import type { TypeDescriptorKind } from "./Descriptor.js";
import type { TypeID } from "./Identity.js";

import type { Container, Kind } from "../Container.js";

/** Canonical type schema: the Kind interface (typed slots + Name + Validate hook). */
export type TypeSchema = Kind;

/** Canonical schema carrier payload row. */
export interface TypeSchemaRow {
	readonly Name: string;
	readonly Columns: readonly string[];
	readonly Shape: string;
	readonly Version: string;
}

/** Canonical typed instance of one schema: a Container<Subject> row. */
export type TypeInstance<
	Subject extends TypeSchema = TypeDescriptorKind,
> = Container<Subject>;

/** Canonical instance identity: the TypeID identity space. */
export type TypeInstanceID = TypeID;
