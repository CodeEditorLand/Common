# [`Common`][Common] 🧑🏻‍🏭 - Shared Contracts and Primitives Element

[`Common`][Common] 🧑🏻‍🏭 is the shared contract and primitive Element for
[`Land`][Land] 🏞️. It declares the async service contracts, the Rust effect and
capability system, the shared DTO and error vocabulary, the transport contracts,
the OTLP telemetry surface and the dependency-free TypeScript companions.
Concrete hosts such as [`Mountain`][Mountain] ⛰️ implement the contracts;
[`Common`][Common] 🧑🏻‍🏭 itself ships no backend.

Refer to [Architecture.md][CommonArch] for the architecture overview and
[DeepDive.md][CommonDeep] for component-level details.

---

## Table of Contents 📑

1. [Current shape](#current-shape)
2. [Source map](#source-map)
3. [Boundaries](#boundaries)
4. [Related Documentation](#related-documentation)

---

## Current shape 📋

- **Rust contract library.** The crate root is
  `Configuration/Source/Library.rs`. The manifest is `Cargo.toml`; the crate has
  no binary target and no concrete host implementation. The `tauri` crate
  supplies only the `From<tauri::Error>` conversion; no Tauri application logic
  lives here.
- **Three contract namespaces.** `Configuration/Source/Contract/` holds
  `Authentication`, `Chat`, `Command`, `Comments`, `Configuration`,
  `CustomEditor`, `Debug`, `Decoration`, `Diagnostic`, `Document` and
  `ExtensionManagement`. `Configuration/Source/Workbench/` holds `FileSystem`,
  `IPC`, `Keybinding`, `LanguageFeature`, `LanguageModel`, `Localization`,
  `Notebook`, `Output`, `Progress`, `Search` and `Secret`.
  `Configuration/Source/Services/` holds `Project`, `Quality` and `Surface`.
- **Rust effect system.** `Effect::Action::EffectActionRow` describes an async
  operation as a value, `Effect::Action::Once::ActionOnce` is the one-shot
  sibling, `Effect::RunTime::EffectRunTime` executes against an environment and
  `Effect::Execute::Fn` is the generic run helper.
  `Environment::Requires::EnvironmentRequires` injects a shared capability at
  compile time. [`Mountain`][Mountain] ⛰️'s `ApplicationRunTime` is the
  Echo-backed runtime.
- **DTOs and error model.** Each service owns a `DTO` module of `Struct` and
  `Enum` rows serialized in `camelCase`. Maintain's typed
  `DeriveDTO::DTO::Manifest` family table
  (`Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs`) is the family
  inventory and names each family's generated [`Sky`][Sky] 🌌 and
  [`Mountain`][Mountain] ⛰️ outputs. `Error::Common::Enum` is the single error
  type for every contract.
- **Transport contracts.** `Configuration/Source/Communication/Transport/`
  declares `Strategy`, `Retry`, `CircuitBreaker`, `Manifest`, `Selector`,
  `Environment`, `Registry`, `Correlation` and `Timestamp`. Concrete gRPC, IPC
  and WASM strategies live in [`Grove`][Grove] 🌳; the gRPC wire is the
  [`Vine`][Vine] 🌿 protocol (loopback with a per-session token and optional
  TLS).
- **Telemetry.** OTLP only and development opt-in. `Telemetry::Allowed::OTLP`
  opens only in a debug build when both `Capture` and `Emit` are true.
  `.env.Land.Telemetry` ships `Pipe` = `http://127.0.0.1:4318`, `Emit` =
  `false`, `Capture` = `false`, `Trace` empty and `Record` = `0`;
  [`Common`][Common] 🧑🏻‍🏭's loader reads `Capture`, `Emit` and `Pipe` and falls
  back to `false`, `false` and `http://127.0.0.1:4318`. Span timestamps are
  Unix-epoch nanoseconds; transport timestamps are Unix-epoch microseconds.
- **TypeScript companions.** `EffectSmol` is a dependency-free `Async<T, E>`
  result helper (not the Effect-TS library; neither [`Wind`][Wind] 🍃 nor
  [`Cocoon`][Cocoon] 🦋 depends on Effect-TS). `Container`, `PubSub`, `Ref`,
  `Result` and `Errors` provide the synchronous container, event bus, state
  cell, result narrowing and tagged error helpers. `TypeScript/` holds the
  Workers crypto and access helpers.
- **Assembly, export and boundary.** `Configuration/Source/Runtime/Assembly.rs`
  declares twelve materials, `Requires: ["clock"]` and
  `Provides: ["contracts"]`. `Configuration/Source/Runtime/Export.rs` declares
  the `common.contract@0.1|contract,dto` dialect.
  `Configuration/Source/Runtime/Boundary.rs` is the product-plane boundary gate.
- **Build.** [`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI.
  Builds are single-Variant through `Maintain Build --Variant <name>` or
  `Maintain Build --Profile <name>`. [`Common`][Common] 🧑🏻‍🏭 keeps its helper
  scripts at `Source/prepublishOnly.sh` (compiles `Configuration/Source` with
  [`Rest`][Rest] ⛱️) and `Source/RestBinary.source` (resolves the
  [`Rest`][Rest] ⛱️ binary); `Configuration/Build.rs` emits the package version
  and build identity.
- **Tests.** Rust targets live under `Test/` and are declared in `Cargo.toml`;
  the TypeScript suite lives under `tests/` and runs through `vitest`.

---

## Source map 🗺️

| Path                                                       | Role                                                                                                                                                                                                                                                                                                                    |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`                          | Crate root: module declarations and re-exports (`Common::Ontology` re-export)                                                                                                                                                                                                                                           |
| `Configuration/Source/Notice.rs` + `NoticeSupport.rs`      | Canonical Container/Notice row aliases over `Substrate/Carrier`: `Container<Subject: Kind>` = `Notice`, `Row`/`Item`, `Link<R>`/`Edge<R>`, `Facet`/`Facets`, `Channel`/`NoticeChannelRoute`/`NoticeChannelDelivery`, `Placeholder`, measurement types, `Define_Notice_Kind!` and Common domain subjects                 |
| `Configuration/Source/Surface.rs` + `Surface/`             | Thin domain namespace over `Notice<SurfaceKind>`: `Kind`, `Pattern`, `State`, `Validate` (with `Conform`), `Measurement`, `Descriptor`, `TypeShape` (`DescriptionCatalog`, `ShapeFactCatalog`), `Gap` (with `Graph`), `Report`, `Project`, `Operation`, `Process`, `Knowledge`, `Effect`, `Facet`, `Channel`, `Mapping` |
| `Substrate/Carrier/Source/Ontology.rs` + `Ontology/`       | Canonical Type Ontology layer (re-exported through `Carrier` and `Common::Notice`): `TypeDescriptor`, `TypeRegistry`, `TypeGraph`, `TypeSchema`, `TypeInstance`, `TypeRelation`, `TypeFamily`, `TypeCategory`, `MetaType`, `TypeRole`, `Capability`, `UniversalType`, role/capability `Profile` presets and the derived `Inventory` row schema (`Migration/Inventory`)                   |
| `Configuration/Source/Contract.rs`                         | `Contract` namespace router (`Service` and `Editor` categories)                                                                                                                                                                                                                                                         |
| `Configuration/Source/Workbench.rs`                        | `Workbench` namespace router                                                                                                                                                                                                                                                                                            |
| `Configuration/Source/Services.rs`                         | `Services` namespace router (`Project`, `Quality`, `Surface`)                                                                                                                                                                                                                                                           |
| `Configuration/Source/Contract/`                           | Service contracts, DTOs and effect constructors for the editor domains                                                                                                                                                                                                                                                  |
| `Configuration/Source/Workbench/`                          | Workspace-facing contracts: FileSystem, IPC, Keybinding, LanguageFeature, LanguageModel, Localization, Notebook, Output, Progress, Search, Secret                                                                                                                                                                       |
| `Configuration/Source/Services/`                           | Project, Quality and Surface service contracts                                                                                                                                                                                                                                                                          |
| `Configuration/Source/Runtime/Effect/`                     | `Action`, `Action::Once`, `RunTime` and `Execute`                                                                                                                                                                                                                                                                       |
| `Configuration/Source/Runtime/Environment/`                | `Trait`, `Has`, `Requires`, `Keys` and `Values`                                                                                                                                                                                                                                                                         |
| `Configuration/Source/Runtime/Error.rs`                    | `Error::Common::Enum` and its conversions                                                                                                                                                                                                                                                                               |
| `Configuration/Source/Runtime/DTO.rs`                      | Workspace-edit DTO                                                                                                                                                                                                                                                                                                      |
| `Configuration/Source/Runtime/Assembly.rs`                 | Assembly declaration (twelve materials)                                                                                                                                                                                                                                                                                 |
| `Configuration/Source/Runtime/Export.rs`                   | Export dialect and payload contracts                                                                                                                                                                                                                                                                                    |
| `Configuration/Source/Runtime/Boundary.rs`                 | Product-plane boundary gate                                                                                                                                                                                                                                                                                             |
| `Configuration/Source/Runtime/Build.rs`                    | Bundler define vocabulary                                                                                                                                                                                                                                                                                               |
| `Configuration/Source/Runtime/Surface.rs`                  | Surface identity grammar and path roots                                                                                                                                                                                                                                                                                 |
| `Configuration/Source/Runtime/Utility.rs`                  | `URLSerializationHelper` for DTO URL fields                                                                                                                                                                                                                                                                             |
| `Configuration/Source/Runtime/Home.rs`                     | Compile-time `Root` and `Source` paths                                                                                                                                                                                                                                                                                  |
| `Configuration/Source/Communication/Transport/`            | Transport contracts and message values                                                                                                                                                                                                                                                                                  |
| `Configuration/Source/Communication/Telemetry/`            | OTLP telemetry surface and gates                                                                                                                                                                                                                                                                                        |
| `Configuration/Source/Domain/`                             | Agent, probe, profile, route-shell, lifecycle and Tauri-config policy tables                                                                                                                                                                                                                                            |
| `Configuration/Source/EffectSmol.ts`                       | TypeScript `Async` result primitives                                                                                                                                                                                                                                                                                    |
| `Configuration/Source/Container.ts`                        | TypeScript service-token container (distinct from the canonical `Container<Subject: Kind>` row; converted with first-party TypeScript)                                                                                                                                                                                  |
| `Configuration/Source/PubSub.ts`                           | TypeScript event bus                                                                                                                                                                                                                                                                                                    |
| `Configuration/Source/Ref.ts`                              | TypeScript state cell                                                                                                                                                                                                                                                                                                   |
| `Configuration/Source/Result.ts`                           | TypeScript `Ok`/`Err` narrowing helpers                                                                                                                                                                                                                                                                                 |
| `Configuration/Source/Errors.ts`                           | TypeScript tagged error factories                                                                                                                                                                                                                                                                                       |
| `Configuration/Source/Template.rs`                         | [`Common`][Common] 🧑🏻‍🏭's `C!` lexeme                                                                                                                                                                                                                                                                                     |
| `Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs` | Typed DTO family inventory and generated outputs                                                                                                                                                                                                                                                                        |
| `Configuration/Build.rs`                                   | Build script: package version and build identity                                                                                                                                                                                                                                                                        |
| `Source/prepublishOnly.sh`                                 | Compiles `Configuration/Source` with [`Rest`][Rest] ⛱️'s `Compile` verb                                                                                                                                                                                                                                                 |
| `Source/RestBinary.source`                                 | Resolves the [`Rest`][Rest] ⛱️ executable for the Element scripts                                                                                                                                                                                                                                                       |
| `TypeScript/`                                              | Workers crypto and access helpers                                                                                                                                                                                                                                                                                       |
| `Test/`                                                    | Rust test targets: Assembly, Boundary, IPCVocabulary, Surface, TransportManifest, TypeSystem (`Test/TypeSystem/**` Container/Carrier behavior contracts)                                                                                                                                                                |
| `tests/`                                                   | Vitest tests: AsyncAbort, Container, EffectSmol, Uint8ArrayFromObject                                                                                                                                                                                                                                                   |

---

## Boundaries 🛡️

- **Land context.** [`Land`][Land] 🏞️ comprises 17 Elements: [`Air`][Air] 🪁,
  [`Cache`][Cache] 📦, [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭,
  [`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
  [`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️,
  [`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌,
  [`Vine`][Vine] 🌿, [`Water`][Water] 💧, [`Wind`][Wind] 🍃 and
  [`Worker`][Worker] 🍩. [`Rest`][Rest] ⛱️ owns the compiled VS Code tree. There
  is no Output Element; `Output` in [`Common`][Common] 🧑🏻‍🏭 is the output-channel
  service contract.
- **No Element dependencies.** The manifest depends on Substrate crates and the
  external crates listed in `Cargo.toml`; no Element crate is a dependency. The
  consumers are [`Air`][Air] 🪁, [`Cache`][Cache] 📦, [`Echo`][Echo] 📣,
  [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️,
  [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃 and
  [`Vine`][Vine] 🌿.
- **Contracts, not implementations.** [`Common`][Common] 🧑🏻‍🏭 declares traits,
  DTOs, effects and policy tables. [`Mountain`][Mountain] ⛰️ supplies the
  concrete providers. The crate has no gRPC server, transport implementation or
  Tauri application logic.
- **No `redb` or `oxc` dependency.** The manifest declares neither crate; the
  only OXC mention is a test assertion about the rendered route mirror.
- **Concrete transports live in [`Grove`][Grove] 🌳.** [`Common`][Common] 🧑🏻‍🏭
  owns the transport contract and manifest schema; it does not dispatch, encode
  or select a transport at run time.
- **Telemetry is OTLP-only and development opt-in.** Release builds emit
  nothing, and the OTLP gate requires `Capture` and `Emit`. `Record` gates
  [`Mountain`][Mountain] ⛰️'s dev-log file sink, not an OTLP payload mirror.
- **Builds are single-Variant through [`Maintain`][Maintain] 💪🏻.**
  [`Common`][Common] 🧑🏻‍🏭 keeps its own helper scripts
  (`Source/prepublishOnly.sh`, `Source/RestBinary.source`); it does not own the
  build, update or format CLI.
- **Boundary gate.** The product-plane gate refuses forbidden tokens, forbidden
  dependencies, local classification ledgers and facades; `README.md` must
  declare the Product plane.

---

## Related Documentation 📚

- [Architecture.md][CommonArch] - architecture overview
- [DeepDive.md][CommonDeep] - component-level details
- [Mountain][MountainArch] ⛰️ - concrete contract implementations and the
  Echo-backed `ApplicationRunTime`
- [Echo][EchoArch] 📣 - work-stealing scheduler
- [RustInfrastructure][LandRustInfrastructure] - Rust backend components
- [Building][LandBuilding] - build flow and [`Maintain`][Maintain] 💪🏻 commands

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Common) |
[Report an Issue](https://github.com/CodeEditorLand/Common/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[CommonArch]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[CommonDeep]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/DeepDive.md
[MountainArch]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[EchoArch]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[LandRustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[LandBuilding]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
