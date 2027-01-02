//! # Common::Generated: generated projections owned by Maintain Codegen
//!
//! ## Contract
//!
//! - `ProductIdentity`: product identity constants projected from
//!   `Element/Sky/Public/product.json` by `Maintain Codegen Identity`; the
//!   compact `ProductIdentity/Constants.ts` scalar module is re-exported by the
//!   main TypeScript projection, and the Rust projection also carries the
//!   `ProductExtensionsGallery*` constants Common's `Probe::Gallery` reads.
//! - `Endpoint`: fixed-endpoint constants projected from
//!   `Common::Endpoint::Table` by `Maintain Codegen Endpoint`; the compact
//!   `Endpoint/Constants.ts` scalar module is re-exported by the main
//!   TypeScript projection.
//! - `URISchemeRegistry`: scheme constants projected from
//!   `Common::URI::Scheme::Table` by `Maintain Codegen URISchemeRegistry`; the
//!   compact `URISchemeRegistry/Constants.ts` symbol and policy-predicate
//!   module is re-exported by the main TypeScript projection.
//! - `ObjectOwnership`: per-object ownership family constants projected from
//!   `Common::ObjectOwnership::Table` by `Maintain Codegen ObjectOwnership`.
//! - `TerminalRegistry`: shell, profile, OSC, environment, PTY and persistence
//!   constants projected from `Common::Terminal::Table` by `Maintain Codegen
//!   TerminalRegistry` and mirrored by
//!   `Element/Common/TypeScript/Generated/TerminalRegistry.ts`; the compact
//!   `TerminalRegistry/Constants.ts` OSC and shell-type module is re-exported
//!   by the main TypeScript projection.
//! - `ValueConverters`: upstream wire value converters (`Position`, `Range`,
//!   `Location`, `TextEdit`, `Diagnostic`, `MarkdownString`, `NotebookRange`,
//!   debug `Thread` and `StackFrame`) projected from
//!   `Common::Value::Converter::Table` by `Maintain Codegen ValueConverters`
//!   and mirrored by `Element/Common/TypeScript/Generated/ValueConverters.ts`,
//!   a compatibility barrel re-exporting one module per converter family and
//!   the shared helper module under
//!   `Element/Common/TypeScript/Generated/ValueConverters/`.
//! - `IdentifierVocabulary`: the folded compile-time `LanguageID` enum, the
//!   typed `Vocabulary` enum and the re-exported `Entry`/`View` BBTreeMap read
//!   model over the store-backed VS Code identifier rows in
//!   `Target/Knowledge.redb`, projected by `Maintain Codegen Identity`.
//! - `ContextKey`: the compact Rust typed accessor over the store-backed
//!   `ContextKey` vocabulary rows in `Target/Knowledge.redb` (`All`/`Contains`
//!   through `Common::Vocabulary::View`) and the matching generated TypeScript
//!   catalog (`Element/Common/TypeScript/Generated/ContextKey.ts`), projected by
//!   `Maintain Codegen Identity`.
//! - `ErrorTaxonomy`: the closed `Code` enum, wire accessors and
//!   `Error_Common::Enum` conversions projected from the one authored table in
//!   `Substrate/Hosted/Source/ErrorTaxonomy.rs` by Common's build script.
//! - `TelemetrySchema`: the closed `Event` enum, property/attribute constants
//!   and OTel/1DS mapping table projected from the one authored table in
//!   `Common::Telemetry::Schema` by Common's build script. The compact
//!   event/attribute constants module
//!   `Element/Common/TypeScript/Generated/TelemetrySchema/Constants.ts` is
//!   re-exported by the main TypeScript projection, which keeps the event
//!   table, mappings and validators.
//! - `Contract`: the generated cross-language contract DTOs/codecs projected
//!   from the one authored `Maintain::Contract` schema by
//!   `Maintain.Codegen.DTO` (`dto/8`). Mountain/Vine producers construct these
//!   Rust structs directly; Sky consumers decode the matching TypeScript
//!   codecs.
//! - `TransportPolicy`: the carrier, envelope-field, coalescing, channel and
//!   limit policy projected from `Common::Transport::Policy` and the Common IPC
//!   channel registry by Common's build script, mirrored by
//!   `Element/Common/TypeScript/Generated/TransportPolicy.ts`. The compact
//!   carrier, envelope-field and coalescing policy module
//!   `Element/Common/TypeScript/Generated/TransportPolicy/Policy.ts` is
//!   re-exported by the main projection, which keeps `CHANNEL_POLICIES` and
//!   `ResolveChannel`; the scalar constants live in the compact generated
//!   `Element/Common/TypeScript/Generated/TransportPolicy/Constants.ts` module
//!   re-exported by the policy projection.
//! - `TypeDescriptorCatalog`: canonical TypeDescriptor/TypeRegistry/TypeGraph
//!   projection over `Element/Common/Configuration/Source/Surface.rs` and
//!   `Surface/**/*.rs`, projected from `Common::Notice` (`Carrier::Ontology`)
//!   rows by `Maintain Codegen Transport`
//!   (`DeriveTransport::Transport::Project::TypeShape::Render_Rust`; regen
//!   `cargo run -q -p Maintain -- Codegen Transport`) as
//!   `Element/Common/Configuration/Source/Generated/TypeDescriptorCatalog.rs`.
//!   The module declaration below is enabled once that regeneration writes
//!   the file, because Common compiles the module and a missing file would
//!   fail before Maintain can run the generator.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

/// Canonical TypeScript Container-owner import header for generated
/// projections, owned once by Common so Maintain and Common renderers emit
/// identical bytes.
pub const TS_Container_Import: &str = "import { CreateContainer, type Container, type ContainerSlots, type Kind, type NoFacets, type NoticeID } from \"@codeeditorland/common/Target/Function/Container.js\";\n\n";

pub mod ProductIdentity;

pub mod BuildInfo;

pub mod Endpoint;

pub mod URISchemeRegistry;

pub mod ProviderRegistration;

pub mod ObjectOwnership;

pub mod TerminalRegistry;

pub mod ValueConverters;

pub mod IdentifierVocabulary;

pub mod ContextKey;

pub mod ErrorTaxonomy;

pub mod TelemetrySchema;


/// Typed NLS projections owned by Maintain Tools NLS.
#[path = "NLS.rs"]
pub mod NLS;

pub mod Contract;

pub mod TransportPolicy;

// Canonical TypeDescriptor/TypeRegistry projection owned by Maintain Codegen
// (Carrier::Ontology rows); the generated file is produced by
// `cargo run -q -p Maintain -- Codegen Transport`. Uncomment once present:
// pub mod TypeDescriptorCatalog;
