/**
 * # Common/TypeScript/Interface/Ontology: Canonical Type Ontology barrel inside the Container/Carrier algebra.
 *
 * @module Interface/Ontology
 *
 * ## Contract
 *
 * - Metadata/classification layer inside Container/Carrier, never a parallel
 *   architecture: TypeDescriptor is a Container row, TypeRegistry is a Container
 *   registry view, TypeGraph is the Notice/Link graph, TypeRelation is
 *   Link<R>, TypeSchema is Kind, TypeInstance is Entity.
 * - Canonical names mirror Rust Common::Ontology: TypeID, FamilyID, TypeFamily,
 *   TypeCategory, MetaType, TypeRole, Capability, TypeDescriptor, TypeField,
 *   SlotDescriptor, TypeLink, TypeRelation, TypeRegistry,
 *   TypeGraph, TypeSchema, TypeInstance, UniversalType.
 * - Multiple families/roles/capabilities per type; no inheritance tree.
 *
 * ## Limits
 *
 * - Type declarations and closed label constants; runtime constructors live in
 *   @codeeditorland/common/Target/Function/Ontology.js.
 */

export * from "./Ontology/Capabilities.js";

export * from "./Ontology/Classification.js";

export * from "./Ontology/Descriptor.js";

export * from "./Ontology/Identity.js";

export * from "./Ontology/Instances.js";

export * from "./Ontology/Registry.js";

export * from "./Ontology/Relations.js";

export * from "./Ontology/SelfSolution.js";

export * from "./Ontology/UniversalType.js";

export * from "./Ontology/Validation.js";
