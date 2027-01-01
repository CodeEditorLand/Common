/**
 * # Common/TypeScript/Interface/Ontology/Validation: typed validation outcome for ontology rows.
 *
 * @module Interface/Ontology/Validation
 *
 * ## Contract
 *
 * - OntologyValidation is the typed outcome of the Ontology validation
 *   functions implemented in Function/Ontology.ts, mirroring Rust
 *   Carrier::Ontology::Validation laws: classification consistency, non-empty
 *   roles/capabilities, unique parents/fields/slots, relation source/target
 *   integrity, resolved registry/graph targets and acyclic hierarchy/containment.
 *
 * ## Limits
 *
 * - Type-only; runtime validators live in Function/Ontology.ts.
 */

/** Typed validation outcome for ontology rows. */
export interface OntologyValidation {
	readonly Valid: boolean;

	readonly Errors: readonly string[];
}
