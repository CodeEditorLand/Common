//! # Common::Test::TypeSystem: Container/Carrier type-system behavior contracts
//!
//! ## Contract
//!
//! - `Row<Subject>` and `Notice<Subject>` are one row primitive (alias
//!   equality); `Kind` binds the typed slots; `From_Body` fills identity and body
//!   and defaults every other slot; `Project` returns the typed body;
//!   `Describe`/`Measure_Text` name Kind and NoticeID; `Validate`/`Verify`
//!   delegate to the Kind hook and refuse invalid bodies (L1, L7, L12).
//! - `NoticeStatus` is a closed lifecycle whose labels round-trip through
//!   `From_Str`; unknown labels refuse; Missing/Disabled score zero, Stub and
//!   FallbackOnly are explicit non-verified states, Verified scores highest.
//! - `Facets` is keyed by the closed `NoticeFacet` enum: inserting a facet family
//!   replaces that family (one owner per facet, L5), keeps other families, and
//!   validates every row; facet labels/fields round-trip.
//! - `Channel` is one typed route/delivery model; `Route_Of` and `Delivery_Of`
//!   project the matching fields without mutating the channel (L10);
//!   `ChannelKind` is closed, round-trips labels and defaults to Channel.
//! - Typed slot rows (`RuleFields`, `OriginFields`, `ContainerMeasure`, ...) are
//!   structured fields, not erased bags; `ContainerMeasure` carries typed
//!   Count/Weight/Support_Score/Coverage/Disabled (L8, L12).
//!
//! ## Limits
//!
//! - Pure value/type contracts over Common::Notice; no filesystem, transport,
//!   generation or runtime side effect.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "TypeSystem/Support.rs"]
mod Support;

#[path = "TypeSystem/Row_Is_Container_And_Notice_One_Primitive.rs"]
mod Row_Is_Container_And_Notice_One_Primitive;

#[path = "TypeSystem/Kind_Binds_Typed_Slots_And_Validates_Body.rs"]
mod Kind_Binds_Typed_Slots_And_Validates_Body;

#[path = "TypeSystem/NoticeStatus_Is_Closed_Lifecycle_With_Absence_States.rs"]
mod NoticeStatus_Is_Closed_Lifecycle_With_Absence_States;

#[path = "TypeSystem/Facets_Are_One_Owner_Per_Family.rs"]
mod Facets_Are_One_Owner_Per_Family;

#[path = "TypeSystem/Channel_Projects_Route_And_Delivery.rs"]
mod Channel_Projects_Route_And_Delivery;

#[path = "TypeSystem/Typed_Slot_Rows_Are_Not_Erased_Bags.rs"]
mod Typed_Slot_Rows_Are_Not_Erased_Bags;

#[path = "TypeSystem/Carrier_Sort_And_Entity_Sum.rs"]
mod Carrier_Sort_And_Entity_Sum;

#[path = "TypeSystem/Link_New_Builds_Typed_Relation_Row.rs"]
mod Link_New_Builds_Typed_Relation_Row;

#[path = "TypeSystem/ContainerGraph_Derives_Members_And_Rejects_Cycles.rs"]
mod ContainerGraph_Derives_Members_And_Rejects_Cycles;

#[path = "TypeSystem/Placeholder_States_And_Resolution_Contract.rs"]
mod Placeholder_States_And_Resolution_Contract;

#[path = "TypeSystem/Measurement_Laws_Disjoint_Additivity_And_Dimensions.rs"]
mod Measurement_Laws_Disjoint_Additivity_And_Dimensions;

#[path = "TypeSystem/Universe_Excludes_Self_And_Validates_Members.rs"]
mod Universe_Excludes_Self_And_Validates_Members;
