/**
 * # Common/TypeScript/Interface/Ontology/Classification: closed MetaType/TypeFamily/TypeCategory/TypeRole families.
 *
 * @module Interface/Ontology/Classification
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Classification: MetaType, TypeFamily and
 *   TypeCategory are closed typed families; classification is metadata/facets,
 *   never an inheritance tree and never a parallel row type.
 * - A type carries multiple families/roles/capabilities; TypeCategoryFamily maps
 *   every concrete category to its canonical family; MetaTypeFamily maps 1:1 by
 *   domain.
 * - Structure family types: Container, Collection, Group, Aggregate, Composite,
 *   Namespace, Repository, Registry, Environment, Scope, Context, Domain,
 *   Enclosure, Storage, Partition, BoundaryContainer.
 * - Information family types: Notice, Notification, Announcement, Alert, Warning,
 *   Advisory, Message, Bulletin, Declaration, Disclosure, Statement, Report,
 *   Reminder, Signal, InformationNotice, SystemNotice, StatusNotice, LegalNotice.
 */

/** Closed meta-type family: the top-level semantic domain of one type descriptor. */
export type MetaType =
	| "Entity"
	| "Process"
	| "State"
	| "Event"
	| "Relation"
	| "Property"
	| "Structure"
	| "Function"
	| "Constraint"
	| "Modality"
	| "Information"
	| "Semantic"
	| "Cognitive"
	| "Transformation"
	| "Emanation"
	| "Severance";

/** Closed MetaType labels in stable order. */
export const MetaType: {
	readonly Entity: "Entity";

	readonly Process: "Process";

	readonly State: "State";

	readonly Event: "Event";

	readonly Relation: "Relation";

	readonly Property: "Property";

	readonly Structure: "Structure";

	readonly Function: "Function";

	readonly Constraint: "Constraint";

	readonly Modality: "Modality";

	readonly Information: "Information";

	readonly Semantic: "Semantic";

	readonly Cognitive: "Cognitive";

	readonly Transformation: "Transformation";

	readonly Emanation: "Emanation";

	readonly Severance: "Severance";

	readonly All: readonly MetaType[];
} = {
	All: [
		"Entity",

		"Process",

		"State",

		"Event",

		"Relation",

		"Property",

		"Structure",

		"Function",

		"Constraint",

		"Modality",

		"Information",

		"Semantic",

		"Cognitive",

		"Transformation",

		"Emanation",

		"Severance",
	],

	Cognitive: "Cognitive",

	Constraint: "Constraint",

	Emanation: "Emanation",

	Entity: "Entity",

	Event: "Event",

	Function: "Function",

	Information: "Information",

	Modality: "Modality",

	Process: "Process",

	Property: "Property",

	Relation: "Relation",

	Semantic: "Semantic",

	Severance: "Severance",

	State: "State",

	Structure: "Structure",

	Transformation: "Transformation",
};

/** Canonical type family of one meta-type. */
export const MetaTypeFamily: Readonly<Record<MetaType, TypeFamily>> = {
	Cognitive: "Cognitive",

	Constraint: "Constraint",

	Emanation: "Emanation",

	Entity: "Entity",

	Event: "Event",

	Function: "Function",

	Information: "Information",

	Modality: "Modality",

	Process: "Process",

	Property: "Property",

	Relation: "Relation",

	Semantic: "Semantic",

	Severance: "Severance",

	State: "State",

	Structure: "Structure",

	Transformation: "Transformation",
};

/** Closed type family: the canonical grouping of a type descriptor. */
export type TypeFamily =
	| "Entity"
	| "Process"
	| "State"
	| "Event"
	| "Relation"
	| "Property"
	| "Structure"
	| "Function"
	| "Constraint"
	| "Modality"
	| "Information"
	| "Semantic"
	| "Cognitive"
	| "Transformation"
	| "Emanation"
	| "Severance";

/** Closed TypeFamily labels in stable order. */
export const TypeFamily: {
	readonly Entity: "Entity";

	readonly Process: "Process";

	readonly State: "State";

	readonly Event: "Event";

	readonly Relation: "Relation";

	readonly Property: "Property";

	readonly Structure: "Structure";

	readonly Function: "Function";

	readonly Constraint: "Constraint";

	readonly Modality: "Modality";

	readonly Information: "Information";

	readonly Semantic: "Semantic";

	readonly Cognitive: "Cognitive";

	readonly Transformation: "Transformation";

	readonly Emanation: "Emanation";

	readonly Severance: "Severance";

	readonly All: readonly TypeFamily[];
} = {
	All: [
		"Entity",

		"Process",

		"State",

		"Event",

		"Relation",

		"Property",

		"Structure",

		"Function",

		"Constraint",

		"Modality",

		"Information",

		"Semantic",

		"Cognitive",

		"Transformation",

		"Emanation",

		"Severance",
	],

	Cognitive: "Cognitive",

	Constraint: "Constraint",

	Emanation: "Emanation",

	Entity: "Entity",

	Event: "Event",

	Function: "Function",

	Information: "Information",

	Modality: "Modality",

	Process: "Process",

	Property: "Property",

	Relation: "Relation",

	Semantic: "Semantic",

	Severance: "Severance",

	State: "State",

	Structure: "Structure",

	Transformation: "Transformation",
};

/** Canonical meta-type of one type family. */
export const TypeFamilyMetaType: Readonly<Record<TypeFamily, MetaType>> = {
	Cognitive: "Cognitive",

	Constraint: "Constraint",

	Emanation: "Emanation",

	Entity: "Entity",

	Event: "Event",

	Function: "Function",

	Information: "Information",

	Modality: "Modality",

	Process: "Process",

	Property: "Property",

	Relation: "Relation",

	Semantic: "Semantic",

	Severance: "Severance",

	State: "State",

	Structure: "Structure",

	Transformation: "Transformation",
};

/** Closed type category: the concrete classification of one type descriptor. */
export type TypeCategory =
	| "Entity"
	| "Process"
	| "State"
	| "Event"
	| "Relation"
	| "Property"
	| "Structure"
	| "Function"
	| "Constraint"
	| "Modality"
	| "Information"
	| "Semantic"
	| "Cognitive"
	| "Transformation"
	| "Emanation"
	| "Severance"
	| "Container"
	| "Collection"
	| "Group"
	| "Aggregate"
	| "Composite"
	| "Namespace"
	| "Repository"
	| "Registry"
	| "Environment"
	| "Scope"
	| "Context"
	| "Domain"
	| "Enclosure"
	| "Storage"
	| "Partition"
	| "BoundaryContainer"
	| "Notice"
	| "Notification"
	| "Announcement"
	| "Alert"
	| "Warning"
	| "Advisory"
	| "Message"
	| "Bulletin"
	| "Declaration"
	| "Disclosure"
	| "Statement"
	| "Report"
	| "Reminder"
	| "Signal"
	| "InformationNotice"
	| "SystemNotice"
	| "StatusNotice"
	| "LegalNotice"
	| "Link"
	| "Facet"
	| "Channel"
	| "Placeholder"
	| "Atom"
	| "Field"
	| "Slot"
	| "Schema"
	| "Instance"
	| "Graph"
	| "Universal"
	| "System"
	| "SystemDescriptor"
	| "Realization"
	| "Projection"
	| "FixedPoint"
	| "Certificate"
	| "Evidence"
	| "Equivalence"
	| "Parity"
	| "Conformance";

/** Closed TypeCategory labels in stable order. */
export const TypeCategory: {
	readonly Entity: "Entity";

	readonly Process: "Process";

	readonly State: "State";

	readonly Event: "Event";

	readonly Relation: "Relation";

	readonly Property: "Property";

	readonly Structure: "Structure";

	readonly Function: "Function";

	readonly Constraint: "Constraint";

	readonly Modality: "Modality";

	readonly Information: "Information";

	readonly Semantic: "Semantic";

	readonly Cognitive: "Cognitive";

	readonly Transformation: "Transformation";

	readonly Emanation: "Emanation";

	readonly Severance: "Severance";

	readonly Container: "Container";

	readonly Collection: "Collection";

	readonly Group: "Group";

	readonly Aggregate: "Aggregate";

	readonly Composite: "Composite";

	readonly Namespace: "Namespace";

	readonly Repository: "Repository";

	readonly Registry: "Registry";

	readonly Environment: "Environment";

	readonly Scope: "Scope";

	readonly Context: "Context";

	readonly Domain: "Domain";

	readonly Enclosure: "Enclosure";

	readonly Storage: "Storage";

	readonly Partition: "Partition";

	readonly BoundaryContainer: "BoundaryContainer";

	readonly Notice: "Notice";

	readonly Notification: "Notification";

	readonly Announcement: "Announcement";

	readonly Alert: "Alert";

	readonly Warning: "Warning";

	readonly Advisory: "Advisory";

	readonly Message: "Message";

	readonly Bulletin: "Bulletin";

	readonly Declaration: "Declaration";

	readonly Disclosure: "Disclosure";

	readonly Statement: "Statement";

	readonly Report: "Report";

	readonly Reminder: "Reminder";

	readonly Signal: "Signal";

	readonly InformationNotice: "InformationNotice";

	readonly SystemNotice: "SystemNotice";

	readonly StatusNotice: "StatusNotice";

	readonly LegalNotice: "LegalNotice";

	readonly Link: "Link";

	readonly Facet: "Facet";

	readonly Channel: "Channel";

	readonly Placeholder: "Placeholder";

	readonly Atom: "Atom";

	readonly Field: "Field";

	readonly Slot: "Slot";

	readonly Schema: "Schema";

	readonly Instance: "Instance";

	readonly Graph: "Graph";

	readonly Universal: "Universal";

	readonly System: "System";

	readonly SystemDescriptor: "SystemDescriptor";

	readonly Realization: "Realization";

	readonly Projection: "Projection";

	readonly FixedPoint: "FixedPoint";

	readonly Certificate: "Certificate";

	readonly Evidence: "Evidence";

	readonly Equivalence: "Equivalence";

	readonly Parity: "Parity";

	readonly Conformance: "Conformance";

	readonly All: readonly TypeCategory[];
} = {
	Advisory: "Advisory",

	Aggregate: "Aggregate",

	Alert: "Alert",

	All: [
		"Entity",

		"Process",

		"State",

		"Event",

		"Relation",

		"Property",

		"Structure",

		"Function",

		"Constraint",

		"Modality",

		"Information",

		"Semantic",

		"Cognitive",

		"Transformation",

		"Emanation",

		"Severance",

		"Container",

		"Collection",

		"Group",

		"Aggregate",

		"Composite",

		"Namespace",

		"Repository",

		"Registry",

		"Environment",

		"Scope",

		"Context",

		"Domain",

		"Enclosure",

		"Storage",

		"Partition",

		"BoundaryContainer",

		"Notice",

		"Notification",

		"Announcement",

		"Alert",

		"Warning",

		"Advisory",

		"Message",

		"Bulletin",

		"Declaration",

		"Disclosure",

		"Statement",

		"Report",

		"Reminder",

		"Signal",

		"InformationNotice",

		"SystemNotice",

		"StatusNotice",

		"LegalNotice",

		"Link",

		"Facet",

		"Channel",

		"Placeholder",

		"Atom",

		"Field",

		"Slot",

		"Schema",

		"Instance",

		"Graph",

		"Universal",

		"System",

		"SystemDescriptor",

		"Realization",

		"Projection",

		"FixedPoint",

		"Certificate",

		"Evidence",

		"Equivalence",

		"Parity",

		"Conformance",
	],

	Announcement: "Announcement",

	Atom: "Atom",

	BoundaryContainer: "BoundaryContainer",

	Bulletin: "Bulletin",

	Certificate: "Certificate",

	Channel: "Channel",

	Cognitive: "Cognitive",

	Collection: "Collection",

	Composite: "Composite",

	Conformance: "Conformance",

	Constraint: "Constraint",

	Container: "Container",

	Context: "Context",

	Declaration: "Declaration",

	Disclosure: "Disclosure",

	Domain: "Domain",

	Emanation: "Emanation",

	Enclosure: "Enclosure",

	Entity: "Entity",

	Environment: "Environment",

	Equivalence: "Equivalence",

	Event: "Event",

	Evidence: "Evidence",

	Facet: "Facet",

	Field: "Field",

	FixedPoint: "FixedPoint",

	Function: "Function",

	Graph: "Graph",

	Group: "Group",

	Information: "Information",

	InformationNotice: "InformationNotice",

	Instance: "Instance",

	LegalNotice: "LegalNotice",

	Link: "Link",

	Message: "Message",

	Modality: "Modality",

	Namespace: "Namespace",

	Notice: "Notice",

	Notification: "Notification",

	Parity: "Parity",

	Partition: "Partition",

	Placeholder: "Placeholder",

	Process: "Process",

	Projection: "Projection",

	Property: "Property",

	Realization: "Realization",

	Registry: "Registry",

	Relation: "Relation",

	Reminder: "Reminder",

	Report: "Report",

	Repository: "Repository",

	Schema: "Schema",

	Scope: "Scope",

	Semantic: "Semantic",

	Severance: "Severance",

	Signal: "Signal",

	Slot: "Slot",

	State: "State",

	Statement: "Statement",

	StatusNotice: "StatusNotice",

	Storage: "Storage",

	Structure: "Structure",

	System: "System",

	SystemDescriptor: "SystemDescriptor",

	SystemNotice: "SystemNotice",

	Transformation: "Transformation",

	Universal: "Universal",

	Warning: "Warning",
};

/** Canonical family of one concrete type category. */
export const TypeCategoryFamily: Readonly<Record<TypeCategory, TypeFamily>> = {
	Advisory: "Information",

	Aggregate: "Structure",

	Alert: "Information",

	Announcement: "Information",

	Atom: "Entity",

	BoundaryContainer: "Structure",

	Bulletin: "Information",

	Certificate: "Information",

	Channel: "Process",

	Cognitive: "Cognitive",

	Collection: "Structure",

	Composite: "Structure",

	Conformance: "Relation",

	Constraint: "Constraint",

	Container: "Structure",

	Context: "Structure",

	Declaration: "Information",

	Disclosure: "Information",

	Domain: "Structure",

	Emanation: "Emanation",

	Enclosure: "Structure",

	Entity: "Entity",

	Environment: "Structure",

	Equivalence: "Relation",

	Event: "Event",

	Evidence: "Information",

	Facet: "Structure",

	Field: "Property",

	FixedPoint: "Structure",

	Function: "Function",

	Graph: "Structure",

	Group: "Structure",

	Information: "Information",

	InformationNotice: "Information",

	Instance: "Entity",

	LegalNotice: "Information",

	Link: "Relation",

	Message: "Information",

	Modality: "Modality",

	Namespace: "Structure",

	Notice: "Information",

	Notification: "Information",

	Parity: "Relation",

	Partition: "Structure",

	Placeholder: "Structure",

	Process: "Process",

	Projection: "Structure",

	Property: "Property",

	Realization: "Structure",

	Registry: "Structure",

	Relation: "Relation",

	Reminder: "Information",

	Report: "Information",

	Repository: "Structure",

	Schema: "Structure",

	Scope: "Structure",

	Semantic: "Semantic",

	Severance: "Severance",

	Signal: "Information",

	Slot: "Property",

	State: "State",

	Statement: "Information",

	StatusNotice: "Information",

	Storage: "Structure",

	Structure: "Structure",

	System: "Structure",

	SystemDescriptor: "Structure",

	SystemNotice: "Information",

	Transformation: "Transformation",

	Universal: "Entity",

	Warning: "Information",
};

/** Closed type role: what a type plays in the Container/Notice algebra. */
export type TypeRole =
	| "Container"
	| "Contained"
	| "Origin"
	| "Manifestation"
	| "Observer"
	| "Communicator"
	| "Recipient"
	| "Actor"
	| "Subject";

/** Closed TypeRole labels in stable order. */
export const TypeRole: {
	readonly Container: "Container";

	readonly Contained: "Contained";

	readonly Origin: "Origin";

	readonly Manifestation: "Manifestation";

	readonly Observer: "Observer";

	readonly Communicator: "Communicator";

	readonly Recipient: "Recipient";

	readonly Actor: "Actor";

	readonly Subject: "Subject";

	readonly All: readonly TypeRole[];
} = {
	Actor: "Actor",

	All: [
		"Container",

		"Contained",

		"Origin",

		"Manifestation",

		"Observer",

		"Communicator",

		"Recipient",

		"Actor",

		"Subject",
	],

	Communicator: "Communicator",

	Contained: "Contained",

	Container: "Container",

	Manifestation: "Manifestation",

	Observer: "Observer",

	Origin: "Origin",

	Recipient: "Recipient",

	Subject: "Subject",
};

/** Structure-family type names (role/capability labels, not inheritance). */
export const StructureFamilyTypes: readonly string[] = [
	"Container",

	"Collection",

	"Group",

	"Aggregate",

	"Composite",

	"Namespace",

	"Repository",

	"Registry",

	"Environment",

	"Scope",

	"Context",

	"Domain",

	"Enclosure",

	"Storage",

	"Partition",

	"BoundaryContainer",
];

/** Information-family type names (role/capability labels, not inheritance). */
export const InformationFamilyTypes: readonly string[] = [
	"Notice",

	"Notification",

	"Announcement",

	"Alert",

	"Warning",

	"Advisory",

	"Message",

	"Bulletin",

	"Declaration",

	"Disclosure",

	"Statement",

	"Report",

	"Reminder",

	"Signal",

	"InformationNotice",

	"SystemNotice",

	"StatusNotice",

	"LegalNotice",
];
