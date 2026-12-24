# Common - Shared Contracts and Primitives Element

`Common` is the shared contract and primitive Element for `Land`. It declares
the async service contracts, the Rust effect and capability system, the shared
DTO and error vocabulary, the transport contracts, the OTLP telemetry surface
and the dependency-free TypeScript companions. Concrete hosts such as `Mountain`
implement the contracts; `Common` itself ships no backend.

Refer to [Architecture.md](./Architecture.md) for the architecture overview and
[DeepDive.md](./DeepDive.md) for component-level details.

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
- **Rust effect system.** `Effect::Action::Struct` describes an async operation
  as a value, `Effect::Action::Once::Struct` is the one-shot sibling,
  `Effect::RunTime::Trait` executes against an environment and
  `Effect::Execute::Fn` is the generic run helper.
  `Environment::Requires::Trait` injects a shared capability at compile time.
  `Mountain`'s `ApplicationRunTime` is the Echo-backed runtime.
- **DTOs and error model.** Each service owns a `DTO` module of `Struct` and
  `Enum` rows serialized in `camelCase`. `Configuration/DTO.json` is the family
  inventory and names each family's generated Sky and Mountain outputs.
  `Error::Common::Enum` is the single error type for every contract.
- **Transport contracts.** `Configuration/Source/Communication/Transport/`
  declares `Strategy`, `Retry`, `CircuitBreaker`, `Manifest`, `Selector`,
  `Environment`, `Registry`, `Correlation` and `Timestamp`. Concrete gRPC, IPC
  and WASM strategies live in `Grove`; the gRPC wire is the `Vine` protocol
  (loopback with a per-session token and optional TLS).
- **Telemetry.** OTLP only and development opt-in. `Telemetry::Allowed::OTLP`
  opens only in a debug build when both `Capture` and `Emit` are true.
  `.env.Land.Telemetry` ships `Pipe` = `http://127.0.0.1:4318`, `Emit` =
  `false`, `Capture` = `false`, `Trace` empty and `Record` = `0`; `Common`'s
  loader reads `Capture`, `Emit` and `Pipe` and falls back to `false`, `false`
  and `http://127.0.0.1:4318`. Span timestamps are Unix-epoch nanoseconds;
  transport timestamps are Unix-epoch microseconds.
- **TypeScript companions.** `EffectSmol` is a dependency-free `Async<T, E>`
  result helper (not the Effect-TS library; neither `Wind` nor `Cocoon` depends
  on Effect-TS). `Container`, `PubSub`, `Ref`, `Result` and `Errors` provide the
  synchronous container, event bus, state cell, result narrowing and tagged
  error helpers. `TypeScript/` holds the Workers crypto and access helpers.
- **Assembly, export and boundary.** `Configuration/Source/Runtime/Assembly.rs`
  declares twelve materials, `Requires: ["clock"]` and
  `Provides: ["contracts"]`. `Configuration/Source/Runtime/Export.rs` declares
  the `common.contract@0.1|contract,dto` dialect.
  `Configuration/Source/Runtime/Boundary.rs` is the product-plane boundary gate.
- **Build.** `Maintain` owns the build, update and format CLI. Builds are
  single-Variant through `Maintain Build --Variant <name>` or
  `Maintain Build --Profile <name>`. `Common` keeps its helper scripts at
  `Source/prepublishOnly.sh` (compiles `Configuration/Source` with Rest) and
  `Source/RestBinary.sh` (resolves the Rest binary); `Configuration/Build.rs`
  emits the package version and build identity.
- **Tests.** Rust targets live under `Test/` and are declared in `Cargo.toml`;
  the TypeScript suite lives under `tests/` and runs through `vitest`.

---

## Source map 🗺️

| Path                                            | Role                                                                                                                                              |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Library.rs`               | Crate root: module declarations and re-exports                                                                                                    |
| `Configuration/Source/Contract.rs`              | `Contract` namespace router (`Service` and `Editor` categories)                                                                                   |
| `Configuration/Source/Workbench.rs`             | `Workbench` namespace router                                                                                                                      |
| `Configuration/Source/Services.rs`              | `Services` namespace router (`Project`, `Quality`, `Surface`)                                                                                     |
| `Configuration/Source/Contract/`                | Service contracts, DTOs and effect constructors for the editor domains                                                                            |
| `Configuration/Source/Workbench/`               | Workspace-facing contracts: FileSystem, IPC, Keybinding, LanguageFeature, LanguageModel, Localization, Notebook, Output, Progress, Search, Secret |
| `Configuration/Source/Services/`                | Project, Quality and Surface service contracts                                                                                                    |
| `Configuration/Source/Runtime/Effect/`          | `Action`, `Action::Once`, `RunTime` and `Execute`                                                                                                 |
| `Configuration/Source/Runtime/Environment/`     | `Trait`, `Has`, `Requires`, `Keys` and `Values`                                                                                                   |
| `Configuration/Source/Runtime/Error.rs`         | `Error::Common::Enum` and its conversions                                                                                                         |
| `Configuration/Source/Runtime/DTO.rs`           | Workspace-edit DTO                                                                                                                                |
| `Configuration/Source/Runtime/Assembly.rs`      | Assembly declaration (twelve materials)                                                                                                           |
| `Configuration/Source/Runtime/Export.rs`        | Export dialect and payload contracts                                                                                                              |
| `Configuration/Source/Runtime/Boundary.rs`      | Product-plane boundary gate                                                                                                                       |
| `Configuration/Source/Runtime/Build.rs`         | Bundler define vocabulary                                                                                                                         |
| `Configuration/Source/Runtime/Surface.rs`       | Surface identity grammar and path roots                                                                                                           |
| `Configuration/Source/Runtime/Utility.rs`       | `URLSerializationHelper` for DTO URL fields                                                                                                       |
| `Configuration/Source/Runtime/Home.rs`          | Compile-time `Root` and `Source` paths                                                                                                            |
| `Configuration/Source/Communication/Transport/` | Transport contracts and message values                                                                                                            |
| `Configuration/Source/Communication/Telemetry/` | OTLP telemetry surface and gates                                                                                                                  |
| `Configuration/Source/Domain/`                  | Agent, probe, profile, route-shell, lifecycle and Tauri-config policy tables                                                                      |
| `Configuration/Source/EffectSmol.ts`            | TypeScript `Async` result primitives                                                                                                              |
| `Configuration/Source/Container.ts`             | TypeScript service-token container                                                                                                                |
| `Configuration/Source/PubSub.ts`                | TypeScript event bus                                                                                                                              |
| `Configuration/Source/Ref.ts`                   | TypeScript state cell                                                                                                                             |
| `Configuration/Source/Result.ts`                | TypeScript `Ok`/`Err` narrowing helpers                                                                                                           |
| `Configuration/Source/Errors.ts`                | TypeScript tagged error factories                                                                                                                 |
| `Configuration/Source/Template.rs`              | Common's `C!` lexeme                                                                                                                              |
| `Configuration/DTO.json`                        | DTO family inventory and generated outputs                                                                                                        |
| `Configuration/Build.rs`                        | Build script: package version and build identity                                                                                                  |
| `Source/prepublishOnly.sh`                      | Compiles `Configuration/Source` with Rest's `Compile` verb                                                                                        |
| `Source/RestBinary.sh`                          | Resolves the Rest executable for the Element scripts                                                                                              |
| `TypeScript/`                                   | Workers crypto and access helpers                                                                                                                 |
| `Test/`                                         | Rust test targets: Assembly, Boundary, IPCVocabulary, Surface, TransportManifest                                                                  |
| `tests/`                                        | Vitest tests: AsyncAbort, Container, EffectSmol, Uint8ArrayFromObject                                                                             |

---

## Boundaries 🛡️

- **Land context.** `Land` comprises 17 Elements: `Air`, `Cache`, `Cocoon`,
  `Common`, `Echo`, `Exchange`, `Grove`, `Maintain`, `Mist`, `Mountain`, `Rest`,
  `SideCar`, `Sky`, `Vine`, `Water`, `Wind` and `Worker`. `Rest` owns the
  compiled VS Code tree. There is no Output Element; `Output` in `Common` is the
  output-channel service contract.
- **No Element dependencies.** The manifest depends on Substrate crates and the
  external crates listed in `Cargo.toml`; no Element crate is a dependency. The
  consumers are `Air`, `Cache`, `Echo`, `Grove`, `Maintain`, `Mist`, `Mountain`,
  `Rest`, `SideCar` and `Vine`.
- **Contracts, not implementations.** `Common` declares traits, DTOs, effects
  and policy tables. `Mountain` supplies the concrete providers. The crate has
  no gRPC server, transport implementation or Tauri application logic.
- **No `redb` or `oxc` dependency.** The manifest declares neither crate; the
  only OXC mention is a test assertion about the rendered route mirror.
- **Concrete transports live in `Grove`.** `Common` owns the transport contract
  and manifest schema; it does not dispatch, encode or select a transport at run
  time.
- **Telemetry is OTLP-only and development opt-in.** Release builds emit
  nothing, and the OTLP gate requires `Capture` and `Emit`. `Record` gates
  `Mountain`'s dev-log file sink, not an OTLP payload mirror.
- **Builds are single-Variant through `Maintain`.** `Common` keeps its own
  helper scripts (`Source/prepublishOnly.sh`, `Source/RestBinary.sh`); it does
  not own the build, update or format CLI.
- **Boundary gate.** The product-plane gate refuses forbidden tokens, forbidden
  dependencies, local classification ledgers and facades; `README.md` must
  declare the Product plane.

---

## Related Documentation 📚

- [Architecture.md](./Architecture.md) - architecture overview
- [DeepDive.md](./DeepDive.md) - component-level details
- [Mountain](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) -
  concrete contract implementations and the Echo-backed `ApplicationRunTime`
- [Echo](https://github.com/CodeEditorLand/Echo/tree/Current/Documentation/GitHub/Architecture.md) -
  work-stealing scheduler
- [RustInfrastructure](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  Rust backend components
- [Building](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Building.md) -
  build flow and `Maintain` commands

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Common) |
[Report an Issue](https://github.com/CodeEditorLand/Common/issues)
