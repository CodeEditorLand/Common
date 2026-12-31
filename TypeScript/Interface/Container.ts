/**
 * # Common/TypeScript/Interface/Container: canonical Container/Carrier algebra barrel.
 *
 * @module Interface/Container
 *
 * ## Contract
 *
 * - One canonical TypeScript owner for Carrier<S: Sort>, Entity, Container/Notice/
 *   Row, Link<R>/Edge<R>, Facet/Facets, Channel, Placeholder, Atom, Universe,
 *   ContainerGraph and Container measurement types.
 * - Mirrors Common::Notice in Rust (one generic row, aliases only); consumers
 *   import runtime helpers from @codeeditorland/common/Target/Function/Container.js
 *   and type-only declarations from this barrel.
 * - The Canonical Type Ontology layer (Interface/Ontology.ts) derives from this
 *   owner; it is not a parallel root.
 *
 * ## Limits
 *
 * - Type declarations and closed label constants only; no runtime row state.
 */

export * from "./Container/Atom.js";

export * from "./Container/Carrier.js";

export * from "./Container/Channel.js";

export * from "./Container/Container.js";

export * from "./Container/Entity.js";

export * from "./Container/Facet.js";

export * from "./Container/Graph.js";

export * from "./Container/Kind.js";

export * from "./Container/Link.js";

export * from "./Container/Measurement.js";

export * from "./Container/Placeholder.js";
