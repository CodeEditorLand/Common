<table>
	<tr>
		<td>
			<a href="https://github.com/CodeEditorLand/Common" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Common?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Common?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Common?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Common" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Common?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Common?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Common?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Common" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Common?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Common?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Common?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Common" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Common/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Common/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Common/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

---

# [**Common**][Common] 🧑🏻‍🏭

**Plane / Owner** - Product plane, owner [`Common`][Common] 🧑🏻‍🏭: declares the
shared contracts, DTOs, effect and environment system, transport and telemetry
vocabulary, and the product-plane boundary gate
(`Configuration/Source/Runtime/Boundary.rs`); never reads `Research/Keys`,
driver crates or `Research/` artifacts; the gate is exercised by
`Test/Boundary.rs`.

The Pure Abstract Foundation for Land 🏞️

> **`VS Code`'s codebase imports concrete implementations directly. Testing a
> single component means mocking entire subsystems. There is no dependency
> injection at the architecture level.**

_"Mock any service and test any element in isolation, no running editor
required."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Common/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85+-blue.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![TypeScript](https://img.shields.io/badge/TypeScript-ESM-blue.svg)](https://www.typescriptlang.org/)

**[Rust API Documentation](https://rust.documentation.common.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Plane and ownership](#plane-and-ownership)
9. [Getting Started](#getting-started)
10. [Security](#security)
11. [Compatibility](#compatibility)
12. [API Reference](#api-reference)
13. [Related Documentation](#related-documentation)
14. [License](#license)
15. [Changelog](#changelog)
16. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Common**][Common] 🧑🏻‍🏭 is the architectural core of the [`Land`][Land] 🏞️ Code
Editor and the shared vocabulary every Element speaks. It declares the async
service contracts, the Rust effect and capability system, the shared DTO and
error vocabulary, the transport contracts, the OTLP telemetry surface and the
dependency-free TypeScript companions. Concrete hosts such as
[`Mountain`][Mountain] ⛰️ implement the contracts; [`Common`][Common] 🧑🏻‍🏭 itself
ships no backend.

[`Common`][Common] 🧑🏻‍🏭 gives the editor one shared vocabulary for services, data,
errors and communication. Operations are described as values, so they can be
tested without a running editor.

Shared data shapes keep the host and its sidecars in step, while one transport
contract hides the wire protocol. Telemetry stays opt-in, and one define table
keeps the bundlers aligned.

It defines several things that the rest of the system depends on:

- **Service contracts** - Abstract `async trait`s and effect constructors for 35
  service modules across the `Contract`, `Workbench` and `Services` namespaces:
  `Authentication`, `Chat`, `Command`, `Comments`, `Configuration`,
  `CustomEditor`, `Debug`, `Decoration`, `Diagnostic`, `Document`,
  `ExtensionManagement`, `FileSystem`, `IPC`, `Keybinding`, `LanguageFeature`,
  `LanguageModel`, `Localization`, `Notebook`, `Output`, `Progress`, `Search`,
  `Secret`, `SourceControlManagement`, `Storage`, `Synchronization`, `Tasks`,
  `Workspace`, `Testing`, `StatusBar`, `Terminal`, `TreeView`, `URIHandler`,
  `UserInterface`, `Webview` and `Window`. Each trait says _what_ needs to
  happen, never _how_.
- **Effect system** - `Effect::Action::EffectActionRow` describes an async
  operation as a first-class value (`Effect::Action::Once::ActionOnce` for a
  one-shot operation), `Effect::RunTime::EffectRunTime` executes it against an
  environment, and `Effect::Execute::Fn` is the generic run helper. Operations
  can be inspected, composed and tested before execution.
- **Environment and DI** - `Environment::RuntimeEnvironment` is the
  capability-provider marker; `Environment::Has::EnvironmentHas` exposes the
  environment a runtime holds;
  `Environment::Requires::EnvironmentRequires<Capability>` obtains a shared
  capability at compile time; `Environment::Keys` owns the shared key vocabulary
  and `Environment::Values` is the `env` namespace contract.
- **Data Transfer Objects (DTOs)** - Serde-compatible `Struct` and `Enum` rows
  per service domain plus the top-level `DTO` module, serialized in `camelCase`.
  Maintain's typed `DeriveDTO::DTO::Manifest` family table
  (`Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs`) names each
  family's source and its generated [`Sky`][Sky] 🌌 and
  [`Mountain`][Mountain] ⛰️ outputs.
- **Unified error handling** - `Error::Common::Enum` covers filesystem,
  configuration, command, language-provider, test, TreeView/Webview, secret,
  serialization and general failures, with conversions from `std::io::Error`
  (via `FromStandardIOError`), `serde_json::Error`,
  `std::string::FromUtf8Error`, `url::ParseError`, `uuid::Error` and
  `tauri::Error`.
- **Transport contract** - `Transport::Strategy::ContractStrategy` defines
  connect, disconnect, request, notification, streaming, capability and metrics
  operations without committing to a wire protocol. `Transport::Manifest` owns
  the typed row schema and static checks; concrete `gRPC`, `IPC` and `WASM`
  strategies live in [`Grove`][Grove] 🌳, and the gRPC wire is the
  [`Vine`][Vine] 🌿 protocol.
- **Telemetry** - `Configuration/Source/Communication/Telemetry/` is the shared
  `OTLP` telemetry surface consumed by all `Rust` sidecars. Emission is
  development-only and opt-in: `Allowed::OTLP` requires `debug_assertions` plus
  `Capture` and `Emit`. [`Common`][Common] 🧑🏻‍🏭's loader reads `Capture`, `Emit`
  and `Pipe` and falls back to `false`, `false` and `http://127.0.0.1:4318`; the
  `.env.Land.Telemetry` overlay ships `Emit=false`, `Capture=false`, `Trace=`
  empty and `Record=0`. The authored schema in
  `Configuration/Source/Communication/Telemetry/Schema.rs` owns the closed event
  table; wire event ids, OTel names and 1DS names are frozen external
  identifiers preserved verbatim (`lifecycle:config:initialize`,
  `mountain:exthost:request`), while generated Rust/TS variant names use
  canonical full words (`LifecycleConfigurationInitialize`,
  `MountainExtensionHostRequest`).
- **Build defines** - `Build::Define::Table` is the shared JavaScript bundler
  define vocabulary; [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌 and
  [`Cocoon`][Cocoon] 🦋 substitute it, and [`Wind`][Wind] 🍃 mirrors it into
  `Element/Wind/Source/Configuration/Defines.ts` with `ResolveDefines`.
  `Maintain Codegen Sync` writes the mirror.
- **TypeScript companions** - `Configuration/Source/Container.ts`,
  `Configuration/Source/EffectSmol.ts`, `Configuration/Source/Errors.ts`,
  `Configuration/Source/PubSub.ts`, `Configuration/Source/Ref.ts` and
  `Configuration/Source/Result.ts` (with their subdirectories) provide the
  dependency-free `Container`, `EffectSmol`, `PubSub`, `Ref`, `Result` and
  `Errors` runtime helpers. `EffectSmol` is the `Async<T, E>` result helper:
  failures are values, not exceptions. `TypeScript/Function/` and
  `TypeScript/Interface/` hold the Workers crypto/access helpers with a `vitest`
  suite.
- **Canonical type system** - `Configuration/Source/Notice.rs` and
  `Configuration/Source/NoticeSupport.rs` re-export the domain-neutral
  `Substrate/Carrier` crate (`pub use Carrier::*;`) and add Common domain
  subjects and aliases: `Container<Subject: Kind>` = `Notice<Subject: Kind>`,
  `Row`/`Item`, `Link<R>`/`Edge<R>` with closed `RelationKind::Enum` markers,
  `Facet`/`Facets`, `Channel`/`NoticeChannelRoute`/`NoticeChannelDelivery`,
  `Placeholder<Container = ContainerRef, Notice = EntityID>`, Container
  measurement types (`ContainerCount`/`ContainerWeight`/`ContainerRatio`/
  `ContainerMeasure`/`ContainerDimension::Enum`) and `Define_Notice_Kind!`.
  `Surface` is a thin domain namespace over `Notice<SurfaceKind>`
  (`Container<SurfaceKind>`) with `TypeShape`, `Gap`, `Report`, `Project`,
  `Operation`, `Process`, `Knowledge`, `Effect`, `Facet`, `Channel`, `Mapping`,
  `Validate`, `Measurement`, `Descriptor`, `Kind`, `Pattern` and `State` views;
  the deleted `Surface::Graph`/`Schema`/`Closure` and `SurfaceTaxonomy` copies
  are folded into the one schema. The Canonical Type Ontology layer
  (`TypeDescriptor`, `TypeRegistry`, `TypeGraph`, `TypeSchema`, `TypeInstance`,
  `TypeRelation`, `TypeFamily`, `TypeCategory`, `MetaType`, `TypeRole`,
  `Capability`, `UniversalType`) lives at
  `Substrate/Carrier/Source/Ontology.rs` + `Source/Ontology/**` and is
  re-exported through `Common::Notice`. See
  [Container / Carrier Algebra](../../Documentation/GitHub/ContainerCarrierAlgebra.md).

**[`Common`][Common] 🧑🏻‍🏭 is engineered to:**

1. **Define Pure Abstractions** - Every application capability is expressed as
   an `async trait` with zero concrete implementation logic in the Rust
   contracts.
2. **Enable Compile-Time DI** - The `Environment` traits let components declare
   what services they need without hard-coding where those services come from.
3. **Stabilize Data Contracts** - All DTOs and error types form the stable IPC
   contract between [`Mountain`][Mountain] ⛰️, [`Sky`][Sky] 🌌 and all sidecars.
4. **Provide Transport-Agnostic Communication** - The `Transport::Strategy`
   trait abstracts the wire protocol so the same handler code works over `gRPC`,
   `IPC` or `WASM` without changes.
5. **Keep Bundlers in Lockstep** - One define table in
   `Configuration/Source/Runtime/Build/Define.rs` is mirrored to
   [`Wind`][Wind] 🍃 so [`Rest`][Rest] ⛱️ and `Vite` cannot drift.
6. **Guard the Product Plane** - The boundary gate refuses forbidden tokens,
   forbidden dependencies, local classification ledgers and `pub use` facades.

---

## Key Features ⚙️

- **Declarative action system.**

    Operations are described as values, not called immediately. A one-shot
    variant refuses a second run, and a runtime executes them against the
    environment.

- **Compile-time dependency injection.**

    Components declare the capabilities they need through environment traits. A
    file system user never cares whether the source is real, mocked or virtual.

- **DTO library for IPC.**

    Every shared data structure is serializable and defined once. That keeps the
    backend and its sidecars on the same IPC contract.

- **Channel and Event Registries.**

    `Configuration/Source/Workbench/IPC/Channel.rs` defines 581
    [`Wind`][Wind] 🍃↔[`Mountain`][Mountain] ⛰️ channels (577 `prefix:method`
    colon wires plus 4 non-colon wires) and
    `Configuration/Source/Workbench/IPC/SkyEvent.rs` defines 170 `sky://`
    events; [`Wind`][Wind] 🍃 mirrors both tables. The `sky://` catalog has no
    `sky://chat/*` or `sky://languageModel/*` wire; chat and language-model
    state is owned by the stock renderer and not bridged over `sky://`.

- **Provider contracts and language-feature types.**

    `CustomEditor`, `Debug`, `ExtensionManagement`, `Keybinding`, `Search`,
    `Synchronization` and `Testing` declare their traits in
    [`Common`][Common] 🧑🏻‍🏭. `LanguageFeature::DTO::ProviderType::DTOProviderType`
    has 55 variants with fixed discriminants from `Completion = 0` to
    `StructuralDiff = 54`.

- **Unified error handling.**

    One structured error type covers every service domain. Conversions from I/O,
    JSON, UTF-8, URL, UUID and Tauri errors keep handling consistent.

- **Transport-agnostic communication.**

    A transport contract separates handlers from the wire protocol. The same
    handler code runs over gRPC, IPC or WASM. The gRPC wire is the
    [`Vine`][Vine] 🌿 protocol (loopback with a per-session token and optional
    TLS).

- **OTLP telemetry.**

    Shared OTLP telemetry is a no-op in release builds. `Allowed::OTLP` opens
    only in a debug build when both `Capture` and `Emit` are true.
    [`Common`][Common] 🧑🏻‍🏭's loader reads `Capture`, `Emit` and `Pipe` and falls
    back to `false`, `false` and `http://127.0.0.1:4318`; the
    `.env.Land.Telemetry` overlay ships `Emit=false`, `Capture=false`, `Trace=`
    empty and `Record=0`.

- **Shared build define vocabulary.**

    One define table holds the shared build flags, render switch, telemetry keys
    and diagnostic switches. `Maintain Codegen Sync` mirrors it to
    [`Wind`][Wind] 🍃.

- **TypeScript runtime companions.**

    Dependency-free helpers cover containers, async results, event fan-out,
    reactive state, results and tagged errors. Workers crypto and access helpers
    sit alongside them.

- **Minimal dependencies.**

    The crate keeps its dependency set small and contains no gRPC server or
    transport implementation. The `tauri` dependency supplies only the
    `From<tauri::Error>` conversion; Tauri wire kinds (`TauriIPC`,
    `TauriChannel`, `TauriEvents`) are string vocabulary in the transport
    manifest. [`Common`][Common] 🧑🏻‍🏭 has no `redb` or `oxc` dependency.

---

## Core Architecture Principles 🏗️

| Principle                   | Description                                                                                                                           | Key Components                                                                                                                           |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| **Abstraction**             | Define every application capability as an abstract `async trait`. No concrete backend lives in the Rust contracts.                    | `Configuration/Source/Contract/`, `Configuration/Source/Workbench/`, `Configuration/Source/Services/`                                    |
| **Declarativism**           | Represent every operation as an `Effect::Action::EffectActionRow` value. The crate provides one constructor per operation.            | `Configuration/Source/Runtime/Effect/`                                                                                                   |
| **Composability**           | The action system and trait-based DI compose complex workflows from simple, reusable pieces.                                          | `Configuration/Source/Runtime/Environment/`, `Configuration/Source/Runtime/Effect/`                                                      |
| **Contract-First**          | Define all data structures and error types first. These form the stable contract for all other components.                            | `Configuration/Source/Runtime/Error.rs`, `Configuration/Source/Runtime/DTO.rs`, Maintain's typed `DeriveDTO::DTO::Manifest` family table |
| **Single Define Table**     | Keep the bundler define vocabulary in one Rust table and mirror it to [`Wind`][Wind] 🍃 so bundlers cannot drift.                     | `Configuration/Source/Runtime/Build/Define.rs`                                                                                           |
| **No Element Dependencies** | The manifest depends on Substrate crates and the external crates in `Cargo.toml`; no Element crate is a dependency.                   | `Cargo.toml`                                                                                                                             |
| **Purity**                  | No `gRPC` server, network transport implementation or Tauri application logic; `tauri` supplies only `From<tauri::Error>`.            | `Cargo.toml`, `Configuration/Source/Runtime/Error.rs`                                                                                    |
| **Boundary Gate**           | The product-plane boundary gate refuses forbidden tokens, forbidden dependencies, local classification ledgers and `pub use` facades. | `Configuration/Source/Runtime/Boundary.rs`                                                                                               |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef common    fill:#d4f5d4,stroke:#27ae60,stroke-width:2px,color:#0a3a0a;
    classDef mountain  fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef consumer  fill:#cce8ff,stroke:#2980b9,stroke-width:1px,color:#00304a;
    classDef transport fill:#fff3c0,stroke:#f39c12,stroke-width:1px,stroke-dasharray:5 5,color:#5a3e00;

    subgraph COMMON["Common 🧩 - Abstract Contract Layer"]
        direction TB
        subgraph CORE["Effect + Environment"]
            Action["Effect::Action::EffectActionRow<br/>reusable async operation value"]:::common
            Runtime["Effect::RunTime::EffectRunTime<br/>executes actions via environment"]:::common
            Env["Environment::{Trait,Has,Requires}<br/>capability-based DI"]:::common
            Action -. requires capability .-> Env
            Runtime --> Action
        end
        subgraph DATA["Data Contracts"]
            Services["35 service modules<br/>traits + effect constructors"]:::common
            DTOs["DTO + per-domain DTOs<br/>serde-compatible camelCase"]:::common
            Errors["Error::Common::Enum<br/>universal error enum"]:::common
        end
        subgraph INFRA["Infrastructure"]
            Transport["Transport::Strategy::ContractStrategy<br/>Retry \ CircuitBreaker \ Manifest \ Selector \ Registry"]:::transport
            Telemetry["Telemetry - OTLP"]:::common
            Build["Build::Define::Table<br/>shared bundler defines"]:::common
            TS["TypeScript companions<br/>Container \ EffectSmol \ PubSub \ Ref \ Result \ Errors"]:::common
        end
    end

    subgraph MOUNTAIN["Mountain ⛰️ - Primary Consumer"]
        MEnv["Environment providers"]:::mountain
        MRun["ApplicationRunTime<br/>Echo-backed"]:::mountain
        MEnv -.implements.-> Services
        MRun -.executes.-> Action
        MRun -.uses.-> DTOs
    end

    subgraph GROVE["Grove 🌳 - Transport + Telemetry"]
        GTrans["Concrete transport strategies<br/>gRPC \ IPC \ WASM"]:::consumer
        GTrans -.concrete strategies.-> Transport
    end

    Air["Air 🪁 daemon"]:::consumer
    Air -.uses.-> Telemetry
    Maintain["Maintain 💪🏻 build CLI"]:::consumer
    Maintain -.uses.-> Transport
    Maintain -.uses.-> Build

    Tests["tests/ + Test/"]:::consumer
    Tests -.contracts / assembly.-> Services
```

**Connection paths:**

| Path                                                                                                    | Relationship                                                                                                     | Use Case                                                                |
| ------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ → [`Common`][Common] 🧑🏻‍🏭                                                       | Implements traits, consumes effects and DTOs                                                                     | Primary consumer of all service definitions                             |
| [`Grove`][Grove] 🌳 → [`Common`][Common] 🧑🏻‍🏭 transport layer                                             | Owns the concrete transport strategies                                                                           | `gRPC`, `IPC` and `WASM` transports; the gRPC wire is [`Vine`][Vine] 🌿 |
| [`Maintain`][Maintain] 💪🏻 → [`Common`][Common] 🧑🏻‍🏭 transport + build                                     | Derives transport manifest rows; reads build defines and policy tables                                           | Build, update and format CLI                                            |
| [`Rest`][Rest] ⛱️ → [`Common`][Common] 🧑🏻‍🏭 policy tables                                                 | Reads `Agent`, `RouteShell`, `LifecyclePhase`, `TauriConfig`, `Build` and `IPC` vocabulary                       | Route-shell, lifecycle and Tauri-config facts                           |
| [`Air`][Air] 🪁 / [`Echo`][Echo] 📣 / [`Mist`][Mist] 🌫️ / [`SideCar`][SideCar] 🚃 / [`Cache`][Cache] 📦 | Telemetry surface, `Probe` policy tables and the boundary gate                                                   | Sidecar telemetry and product-plane checks                              |
| [`Wind`][Wind] 🍃 / [`Sky`][Sky] 🌌 / [`Cocoon`][Cocoon] 🦋 → [`Common`][Common] 🧑🏻‍🏭 defines             | Substitute `Build::Define::Table`; [`Wind`][Wind] mirrors it into `Element/Wind/Source/Configuration/Defines.ts` | Bundler define parity                                                   |
| `tests/` + `Test/` → [`Common`][Common] 🧑🏻‍🏭                                                              | Runtime contract and assembly tests                                                                              | Fast, isolated unit and declaration tests                               |

---

## Key Components 🧩

| Component          | Path                                                                                                                                                                                                           | Description                                                                                                                                                                                                                                                                                                              |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Library Root       | `Configuration/Source/Library.rs`                                                                                                                                                                              | Crate root, module declarations and re-exports.                                                                                                                                                                                                                                                                          |
| Notice / Container | `Configuration/Source/Notice.rs` + `Configuration/Source/NoticeSupport.rs`                                                                                                                                     | Canonical row aliases over `Substrate/Carrier`: `Container<Subject: Kind>` = `Notice`, `Row`/`Item`, `Link<R>`/`Edge<R>`, `Facet`/`Facets`, `Channel`, `Placeholder`, measurement types, `Define_Notice_Kind!` and Common domain subjects.                                                                               |
| Surface Framework  | `Configuration/Source/Surface.rs` + `Configuration/Source/Surface/`                                                                                                                                            | Thin domain namespace over `Notice<SurfaceKind>`: `Kind`, `Pattern`, `State`, `Validate` (with `Conform`), `Measurement`, `Descriptor`, `TypeShape` (`DescriptionCatalog`, `ShapeFactCatalog`), `Gap` (with `Graph`), `Report`, `Project`, `Operation`, `Process`, `Knowledge`, `Effect`, `Facet`, `Channel`, `Mapping`. |
| Ontology           | `Substrate/Carrier/Source/Ontology.rs` + `Substrate/Carrier/Source/Ontology/` (re-exported through `Common::Notice`)                                                                                           | Canonical Type Ontology metadata layer: `TypeDescriptor`, `TypeRegistry`, `TypeGraph`, `TypeSchema`, `TypeInstance`, `TypeRelation`, `TypeFamily`, `TypeCategory`, `MetaType`, `TypeRole`, `Capability`, `UniversalType`, role/capability `Profile` presets and the derived `Inventory` row schema (`Migration/Inventory`).                                                               |
| Home               | `Configuration/Source/Runtime/Home.rs`                                                                                                                                                                         | Compile-time `Root` and `Source` paths.                                                                                                                                                                                                                                                                                  |
| Assembly           | `Configuration/Source/Runtime/Assembly.rs`                                                                                                                                                                     | `Compositional::Element_Assembly!` declaration: twelve materials, `Requires: ["clock"]` and `Provides: ["contracts"]`.                                                                                                                                                                                                   |
| Export             | `Configuration/Source/Runtime/Export.rs`                                                                                                                                                                       | `common.contract@0.1\|contract,dto` dialect and the `contract` and `dto` payload contracts.                                                                                                                                                                                                                              |
| Boundary           | `Configuration/Source/Runtime/Boundary.rs`                                                                                                                                                                     | Product-plane boundary gate shared by every product Element.                                                                                                                                                                                                                                                             |
| Surface            | `Configuration/Source/Runtime/Surface.rs` + `Configuration/Source/Runtime/Surface/`                                                                                                                            | Surface id grammar (`Identity`) and tree path scheme (`Path`).                                                                                                                                                                                                                                                           |
| Template Lexeme    | `Configuration/Source/Template.rs`                                                                                                                                                                             | Local `C!` lexeme for metadata parsing and `InvalidArgument` refusals.                                                                                                                                                                                                                                                   |
| Build Defines      | `Configuration/Source/Runtime/Build.rs` + `Configuration/Source/Runtime/Build/`                                                                                                                                | Shared bundler define table (`Define.rs`), `Dev` and `Increment` derivations.                                                                                                                                                                                                                                            |
| Effect             | `Configuration/Source/Runtime/Effect.rs` + `Configuration/Source/Runtime/Effect/`                                                                                                                              | `Action::EffectActionRow`, `Action::Once`, `RunTime::EffectRunTime`, `Execute::Fn`.                                                                                                                                                                                                                                      |
| Environment        | `Configuration/Source/Runtime/Environment.rs` + `Configuration/Source/Runtime/Environment/`                                                                                                                    | `Trait`, `Has::EnvironmentHas`, `Requires::EnvironmentRequires`, `Keys`, `Values`.                                                                                                                                                                                                                                       |
| Error              | `Configuration/Source/Runtime/Error.rs`                                                                                                                                                                        | `Error::Common::Enum` and its conversions.                                                                                                                                                                                                                                                                               |
| DTO                | `Configuration/Source/Runtime/DTO.rs`                                                                                                                                                                          | Workspace edit DTO; per-domain DTOs live in each service module.                                                                                                                                                                                                                                                         |
| Utility            | `Configuration/Source/Runtime/Utility.rs`                                                                                                                                                                      | `URLSerializationHelper` for `url::Url` serde support.                                                                                                                                                                                                                                                                   |
| Contract           | `Configuration/Source/Contract.rs` + `Configuration/Source/Contract/`                                                                                                                                          | `Service` and `Editor` category routers and eleven service contracts.                                                                                                                                                                                                                                                    |
| Workbench          | `Configuration/Source/Workbench.rs` + `Configuration/Source/Workbench/`                                                                                                                                        | Eleven workspace-facing service contracts.                                                                                                                                                                                                                                                                               |
| Services           | `Configuration/Source/Services.rs` + `Configuration/Source/Services/`                                                                                                                                          | `Project`, `Quality` and `Surface` service contracts.                                                                                                                                                                                                                                                                    |
| Communication      | `Configuration/Source/Communication.rs` + `Configuration/Source/Communication/`                                                                                                                                | `Transport` and `Telemetry` namespaces.                                                                                                                                                                                                                                                                                  |
| Transport          | `Configuration/Source/Communication/Transport.rs` + `Configuration/Source/Communication/Transport/`                                                                                                            | `Strategy::ContractStrategy`, `Retry`, `CircuitBreaker`, `Manifest`, `Selector`, `Environment`, `Registry`, `Correlation`, `Timestamp` and `Message`.                                                                                                                                                                    |
| Telemetry          | `Configuration/Source/Communication/Telemetry.rs` + `Configuration/Source/Communication/Telemetry/`                                                                                                            | `Allowed`, `Capture`, `Client`, `Configuration`, `EmitOTLPSpan`, `Initialize`, `Tier` and `Traceparent`.                                                                                                                                                                                                                 |
| Domain             | `Configuration/Source/Domain.rs` + `Configuration/Source/Domain/`                                                                                                                                              | `Agent`, `Probe`, `Profile`, `RouteShell`, `LifecyclePhase` and `TauriConfig` policy tables.                                                                                                                                                                                                                             |
| DTO Inventory      | `Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs`                                                                                                                                                     | Typed DTO family inventory and each family's generated [`Sky`][Sky] 🌌 and [`Mountain`][Mountain] ⛰️ outputs.                                                                                                                                                                                                            |
| Build Script       | `Configuration/Build.rs`                                                                                                                                                                                       | Emits the package version and build identity.                                                                                                                                                                                                                                                                            |
| TypeScript Runtime | `Configuration/Source/Container.ts`, `Configuration/Source/EffectSmol.ts`, `Configuration/Source/Errors.ts`, `Configuration/Source/PubSub.ts`, `Configuration/Source/Ref.ts`, `Configuration/Source/Result.ts` | Dependency-free runtime companions for the TypeScript side.                                                                                                                                                                                                                                                              |
| Workers Crypto API | `TypeScript/Function/`, `TypeScript/Interface/`                                                                                                                                                                | `Access`, `Decrypt`, `Encrypt`, `Get`, `Put`, `Redirect`, `Response`, `Uint8ArrayFromObject`.                                                                                                                                                                                                                            |
| Element Card       | `Source/Template.rs`                                                                                                                                                                                           | Index-card renderer for the Element (`🧑🏻‍🏭`).                                                                                                                                                                                                                                                                              |
| Scripts            | `Source/prepublishOnly.sh`, `Source/RestBinary.source`                                                                                                                                                         | Compiles `Configuration/Source` with [`Rest`][Rest] ⛱️; resolves the [`Rest`][Rest] executable.                                                                                                                                                                                                                          |
| Tests              | `Test/`, `tests/`                                                                                                                                                                                              | Rust targets `Assembly`, `Boundary`, `IPCVocabulary`, `Surface`, `TransportManifest`, `TypeSystem`; Vitest tests `AsyncAbort`, `Container`, `EffectSmol`, `Uint8ArrayFromObject`.                                                                                                                                        |

### Service Domains 📋

Each module lives under `Configuration/Source/Contract/`,
`Configuration/Source/Workbench/`, `Configuration/Source/Services/Project/`,
`Configuration/Source/Services/Quality/` or
`Configuration/Source/Services/Surface/`. Each service module is a router that
declares its children; each child owns one trait, one DTO module or one effect
constructor.

| Namespace   | Module                             | Contract traits                                                                                                                                                   | Domain                                         |
| ----------- | ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------- |
| `Contract`  | `Authentication`                   | `Authentication::ContractAuthentication`                                                                                                                          | Authentication providers/sessions              |
| `Contract`  | `Chat`                             | DTO-only (SurfaceDescriptor: `VSCodeDTSSurface` + `MainThreadProtocol`)                                                                                           | Chat wire DTOs (stock-owned; no model backend) |
| `Contract`  | `Command`                          | `Command::Executor::CommandExecutor`                                                                                                                              | Command registration/execution                 |
| `Contract`  | `Comments`                         | `Comments::ContractComments`                                                                                                                                      | Comment controllers and threads                |
| `Contract`  | `Configuration`                    | `Configuration::Provider::ConfigurationProvider`, `Configuration::Inspector::ConfigurationInspector`                                                              | Settings                                       |
| `Contract`  | `CustomEditor`                     | `CustomEditor::ContractCustomEditor`                                                                                                                              | Custom editors                                 |
| `Contract`  | `Debug`                            | `Debug::ContractDebug`                                                                                                                                            | Debug sessions                                 |
| `Contract`  | `Decoration`                       | `Decoration::ContractDecoration`                                                                                                                                  | Decorations                                    |
| `Contract`  | `Diagnostic`                       | `Diagnostic::Manager::DiagnosticManager`                                                                                                                          | Diagnostics                                    |
| `Contract`  | `Document`                         | `Document::Provider::DocumentProviderTrait`                                                                                                                       | Text documents                                 |
| `Contract`  | `ExtensionManagement`              | `ExtensionManagement::ContractExtensionManagement`                                                                                                                | Extension discovery/management                 |
| `Workbench` | `FileSystem`                       | `FileSystem::Reader::ContractReader`, `FileSystem::Writer::ContractWriter`, `FileSystem::Watcher::ContractWatcher`, `FileSystem::Provider::ContractProviderTrait` | File I/O and watching                          |
| `Workbench` | `IPC`                              | `IPC::Provider::IPCProviderTrait`                                                                                                                                 | Sidecar communication                          |
| `Workbench` | `Keybinding`                       | `Keybinding::WorkbenchKeybinding`                                                                                                                                 | Keybinding resolution                          |
| `Workbench` | `LanguageFeature`                  | `LanguageFeature::Registry::ContractRegistryTrait`                                                                                                                | Language intelligence                          |
| `Workbench` | `LanguageModel`                    | DTO-only (SurfaceDescriptor: `VSCodeDTSSurface` + `MainThreadProtocol`)                                                                                           | LM wire DTOs (stock-owned; no model backend)   |
| `Workbench` | `Localization`                     | `Localization::WorkbenchLocalization`                                                                                                                             | Localization bundles                           |
| `Workbench` | `Notebook`                         | `Notebook::WorkbenchNotebook`                                                                                                                                     | Notebook documents                             |
| `Workbench` | `Output`                           | `Output::Manager::OutputManagerTrait`                                                                                                                             | Output channels                                |
| `Workbench` | `Progress`                         | `Progress::WorkbenchProgress`                                                                                                                                     | Progress reporting                             |
| `Workbench` | `Search`                           | `Search::WorkbenchSearch`                                                                                                                                         | Workspace text search                          |
| `Workbench` | `Secret`                           | `Secret::Provider::SecretProviderTrait`                                                                                                                           | Secret storage                                 |
| `Services`  | `Project::SourceControlManagement` | `SourceControlManagement::Provider::SourceControlManagementProviderTrait`                                                                                         | Source control                                 |
| `Services`  | `Project::Storage`                 | `Storage::Provider::StorageProviderTrait`                                                                                                                         | Key-value storage                              |
| `Services`  | `Project::Synchronization`         | `Synchronization::ProjectSynchronization`                                                                                                                         | Workspace synchronization                      |
| `Services`  | `Project::Tasks`                   | `Tasks::ProjectTasks`                                                                                                                                             | Task execution                                 |
| `Services`  | `Project::Workspace`               | `Workspace::Provider::WorkspaceProviderTrait`, `Workspace::EditApplier::WorkspaceEditApplier`                                                                     | Workspace folders, edits and trust             |
| `Services`  | `Quality::Testing`                 | `Testing::QualityTesting`                                                                                                                                         | Test controllers                               |
| `Services`  | `Surface::StatusBar`               | `StatusBar::Provider::StatusBarProviderTrait`                                                                                                                     | Status bar items                               |
| `Services`  | `Surface::Terminal`                | `Terminal::Provider::TerminalProviderTrait`, `Terminal::ShellIntegration::TerminalShellIntegrationTrait`                                                          | Terminals                                      |
| `Services`  | `Surface::TreeView`                | `TreeView::Provider::TreeViewProviderTrait`                                                                                                                       | Tree views                                     |
| `Services`  | `Surface::URIHandler`              | `URIHandler::SurfaceURIHandler`                                                                                                                                   | External URI handling                          |
| `Services`  | `Surface::UserInterface`           | `UserInterface::Provider::UserInterfaceProviderTrait`                                                                                                             | Dialogs, messages and prompts                  |
| `Services`  | `Surface::Webview`                 | `Webview::Provider::WebviewProviderTrait`                                                                                                                         | Webview panels                                 |
| `Services`  | `Surface::Window`                  | `Window::SurfaceWindow`                                                                                                                                           | Window and editor surface                      |

---

## Project Structure 🗺️

```text
Element/Common/
├── Configuration/
│   ├── Build.rs                      # Build script: package version and build identity
│   └── Source/
│       ├── Library.rs                # Crate root and module index
│       ├── Notice.rs                 # Canonical Container/Notice row aliases over Substrate/Carrier
│       ├── NoticeSupport.rs          # Supporting views, traits, channel route/delivery rows
│       ├── Surface.rs + Surface/     # Thin Notice<SurfaceKind> domain namespace (TypeShape, Gap, Report, ...)
│       ├── Template.rs               # Common's C! lexeme
│       ├── Contract.rs               # Contract namespace router (Service / Editor)
│       ├── Contract/                 # Authentication, Chat, Command, Comments, Configuration,
│       │                             # CustomEditor, Debug, Decoration, Diagnostic, Document,
│       │                             # ExtensionManagement
│       ├── Workbench.rs              # Workbench namespace router
│       ├── Workbench/                # FileSystem, IPC, Keybinding, LanguageFeature, LanguageModel,
│       │                             # Localization, Notebook, Output, Progress, Search, Secret
│       ├── Services.rs               # Services namespace router (Project / Quality / Surface)
│       ├── Services/                 # Project (SourceControlManagement, Storage, Synchronization,
│       │                             # Tasks, Workspace), Quality (Testing), Surface (StatusBar,
│       │                             # Terminal, TreeView, URIHandler, UserInterface, Webview, Window)
│       ├── Runtime.rs                # Runtime namespace router
│       ├── Runtime/
│       │   ├── Assembly.rs           # Composite assembly declaration (12 materials)
│       │   ├── Boundary.rs           # Product-plane boundary gate
│       │   ├── Build.rs + Build/     # Bundler define vocabulary (Define, Dev, Increment)
│       │   ├── DTO.rs                # Workspace edit DTO
│       │   ├── Effect.rs + Effect/   # Action, Action::Once, RunTime, Execute
│       │   ├── Environment.rs + Environment/  # Trait, Has, Requires, Keys, Values
│       │   ├── Error.rs              # Error::Common::Enum
│       │   ├── Export.rs + Export/   # Export dialect and payload contracts
│       │   ├── Home.rs               # Compile-time Root and Source paths
│       │   ├── Surface.rs + Surface/ # Surface identity grammar and path roots
│       │   └── Utility.rs            # URLSerializationHelper
│       ├── Domain.rs                 # Domain namespace router
│       ├── Domain/                   # Agent, Probe, Profile, RouteShell, LifecyclePhase, TauriConfig
│       ├── Communication.rs          # Communication namespace router
│       ├── Communication/
│       │   ├── Transport.rs + Transport/  # Strategy, Retry, CircuitBreaker, Manifest,
│       │   │                              # Selection (Selector, Environment, Registry), Time, Message
│       │   └── Telemetry.rs + Telemetry/  # Allowed, Capture, Client, Configuration,
│       │                                  # EmitOTLPSpan, Initialize, Tier, Traceparent
│       ├── Container.ts + Container/ # TypeScript service-token container
│       ├── EffectSmol.ts + EffectSmol/  # TypeScript Async result primitives
│       ├── Errors.ts + Errors/       # TypeScript tagged error factories
│       ├── PubSub.ts + PubSub/       # TypeScript event bus
│       ├── Ref.ts + Ref/             # TypeScript state cell
│       └── Result.ts + Result/       # TypeScript Ok/Err narrowing helpers
├── Source/
│   ├── prepublishOnly.sh             # Compiles Configuration/Source with Rest
│   ├── RestBinary.source             # Resolves the Rest executable
│   └── Template.rs                   # Element index card
├── TypeScript/
│   ├── Function/                     # Access, Decrypt, Encrypt, Get, Put, Redirect, Response, Uint8ArrayFromObject
│   └── Interface/                    # Matching interfaces + Data, Object
├── Test/
│   ├── Assembly.rs                   # Element assembly declaration test
│   ├── Boundary.rs                   # Product-plane boundary gate tests
│   ├── IPCVocabulary.rs              # Dispatch vocabulary vs the channel registry
│   ├── Surface.rs                    # Surface id and path round-trip tests
│   ├── TypeSystem.rs + TypeSystem/   # Container/Carrier/Notice type-system behavior contracts
│   └── TransportManifest.rs          # Transport manifest contract tests
├── tests/
│   ├── AsyncAbort.test.ts
│   ├── Container.test.ts
│   ├── EffectSmol.test.ts
│   └── Uint8ArrayFromObject.test.ts
├── Documentation/GitHub/
│   ├── README.md
│   ├── Architecture.md
│   └── DeepDive.md
├── Cargo.toml
├── package.json
├── tsconfig.json
├── tsconfig.check.json
├── vitest.config.ts
├── CHANGELOG.md
├── LICENSE
└── README.md
```

---

## In the Land Project 🔌

[`Common`][Common] 🧑🏻‍🏭 is the foundational contract layer upon which the entire
native backend is built. It has no knowledge of its consumers, but they are
entirely dependent on it.

The Cargo consumers are [`Air`][Air] 🪁, [`Cache`][Cache] 📦, [`Echo`][Echo] 📣,
[`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️,
[`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃 and
[`Vine`][Vine] 🌿. The JavaScript bundlers [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌
and [`Cocoon`][Cocoon] 🦋 substitute the shared build defines; [`Wind`][Wind] 🍃
mirrors the define table into `Element/Wind/Source/Configuration/Defines.ts`.

### Integration 🔗

| Consumer                                                          | How [`Common`][Common] 🧑🏻‍🏭 is Used                                                                                                                                                                                                                                                                                                                            |
| ----------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [**Mountain**][Mountain] ⛰️                                       | Primary consumer - implements the traits with concrete providers, runs `Effect::Action` values through its Echo-backed `ApplicationRunTime`, and consumes the DTO, transport and IPC vocabulary.                                                                                                                                                             |
| [**Grove**][Grove] 🌳                                             | Owns the concrete gRPC, IPC and WASM transport strategies; uses the shared error, trait and boundary vocabulary.                                                                                                                                                                                                                                             |
| [**Maintain**][Maintain] 💪🏻                                       | Derives transport manifest rows from [`Rest`][Rest] ⛱️ facts, [`Common`][Common] 🧑🏻‍🏭 IPC/SkyEvent registries and Domain Route tables, the derived protocol rows in `Target/Knowledge.redb`, and Maintain's ReverseRoutes/HandlerRegistry/EffectClaims/ChannelServer tables; reads the policy tables and build defines; owns the build, update and format CLI. |
| [**Rest**][Rest] ⛱️                                               | Reads the policy tables (`Agent`, `RouteShell`, `LifecyclePhase`, `TauriConfig`), the `IPC` vocabulary and the telemetry surface.                                                                                                                                                                                                                            |
| [**Air**][Air] 🪁                                                 | Reads the `Probe` policy tables, initializes the shared telemetry surface and runs the product-plane boundary gate.                                                                                                                                                                                                                                          |
| [**Echo**][Echo] 📣                                               | Uses the telemetry capture surface and runs the product-plane boundary gate.                                                                                                                                                                                                                                                                                 |
| [**Mist**][Mist] 🌫️                                               | Uses the telemetry capture surface and runs the product-plane boundary gate.                                                                                                                                                                                                                                                                                 |
| [**SideCar**][SideCar] 🚃                                         | Initializes the shared telemetry surface and runs the product-plane boundary gate.                                                                                                                                                                                                                                                                           |
| [**Cache**][Cache] 📦                                             | Runs the product-plane boundary gate.                                                                                                                                                                                                                                                                                                                        |
| [**Vine**][Vine] 🌿                                               | Uses the `IPC` vocabulary and runs the product-plane boundary gate.                                                                                                                                                                                                                                                                                          |
| [**Wind**][Wind] 🍃 / [**Sky**][Sky] 🌌 / [**Cocoon**][Cocoon] 🦋 | Substitute `Build::Define::Table`; [`Wind`][Wind] mirrors the table into `Element/Wind/Source/Configuration/Defines.ts` with `ResolveDefines`.                                                                                                                                                                                                               |
| **Tests**                                                         | Mock trait providers and the `tests/` runtime contracts enable isolated unit testing.                                                                                                                                                                                                                                                                        |

---

## Plane and ownership 🧭

- **Plane:** Product plane.
- **Owner:** [`Common`][Common] 🧑🏻‍🏭.
- **Writes:** The shared contracts, DTOs, effect and environment system,
  transport and telemetry vocabulary, the DTO inventory and the product-plane
  boundary gate.
- **Gates:** `cargo test -p Common`, `pnpm test`, `pnpm run type-check` and the
  product-plane boundary gate (`Test/Boundary.rs`).
- **Boundary:** `Configuration/Source/Runtime/Boundary.rs` is the shared
  product-plane gate; `Test/Boundary.rs` runs `Common::Boundary_Tests!(Common)`.
  [`Common`][Common] 🧑🏻‍🏭 has no Element dependencies.
- **Scripts:** `Source/prepublishOnly.sh` compiles `Configuration/Source` with
  [`Rest`][Rest] ⛱️'s `Compile` verb; `Source/RestBinary.source` resolves the
  [`Rest`][Rest] ⛱️ executable. [`Maintain`][Maintain] 💪🏻 owns the build, update
  and format CLI.

---

## Getting Started 🚀

### Prerequisites 📦

- **`Rust`** 1.85 or later (edition 2024; the workspace pins a nightly toolchain
  with `rustfmt`, `clippy`, `rust-src`, `rust-analyzer`, `miri`, `llvm-tools`
  and `rust-docs`)
- **Node.js** and **pnpm** for the TypeScript runtime companions and the
  `vitest` suite

### Build 📦

[`Common`][Common] 🧑🏻‍🏭 is a local workspace dependency within the
[`Land`][Land] 🏞️ workspace:

```toml
[dependencies]
Common = { workspace = true }
```

```bash
cd Element/Common
cargo build -p Common
pnpm install
pnpm run type-check
```

[`Maintain`][Maintain] 💪🏻 owns the full build, update and format CLI; builds are
single-Variant through `Maintain Build --Variant <name>` or
`Maintain Build --Profile <name>`. [`Common`][Common] 🧑🏻‍🏭 keeps
`Source/prepublishOnly.sh` and `Source/RestBinary.source` for the
[`Rest`][Rest] ⛱️ compile step.

### Test 🧪

```bash
# Rust tests
cargo test -p Common

# TypeScript contract tests (vitest)
pnpm test

# TypeScript type check
pnpm run type-check
```

`pnpm test` runs `vitest --run` over `tests/AsyncAbort.test.ts`,
`tests/Container.test.ts`, `tests/EffectSmol.test.ts` and
`tests/Uint8ArrayFromObject.test.ts`. `cargo test -p Common` runs the
`Assembly`, `Boundary`, `IPCVocabulary`, `Surface` and `TransportManifest`
targets from `Test/`.

### Usage 🚀

1. **Implement a Trait:** In the consuming Element, provide the concrete
   implementation for a [`Common`][Common] 🧑🏻‍🏭 trait.

```rust
// In the consuming Element

use async_trait::async_trait;
use Common::FileSystem;
use Common::Error::Common as ErrorCommon;

#[async_trait]
impl FileSystem::Reader::ContractReader for MountainEnvironment {
    async fn ReadFile(&self, Path: &PathBuf) -> Result<Vec<u8>, ErrorCommon::Enum> {
        // ... actual tokio::fs call ...
    }
    // ... StatFile, ReadDirectory ...
}
```

2. **Create and Execute an Effect:** In business logic, create an
   `Effect::Action::EffectActionRow` and run it through an
   `Effect::RunTime::EffectRunTime`.

```rust
// In a Mountain service or command

use std::path::PathBuf;
use std::sync::Arc;

use Common::Effect::{Execute, RunTime};
use Common::FileSystem;
use Common::Error::Common as ErrorCommon;

async fn SomeLogic(RunTime: Arc<impl RunTime::Trait>) -> Result<Vec<u8>, ErrorCommon::Enum> {
    let ReadEffect = FileSystem::ReadFile::Fn(PathBuf::from("/my/file.txt"));

    Execute::Fn(RunTime, ReadEffect).await
}
```

### Key Dependencies 🧩

| Crate / package                                                      | Purpose                                                                                 |
| -------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `serde`, `serde_json`                                                | Serialization for all DTOs and error payloads                                           |
| `tokio`                                                              | Async runtime for trait definitions and tests                                           |
| `async-trait`                                                        | Enables `async fn` in trait definitions                                                 |
| `thiserror`                                                          | Derive macro for `Error::Common::Enum`                                                  |
| `url`, `uuid`, `futures`, `anyhow`, `log`, `rand`                    | Supporting types for URLs, IDs, streams, errors and logging                             |
| `tauri`                                                              | `From<tauri::Error>` conversion; Tauri wire kinds in the transport manifest vocabulary  |
| `Composite`, `Compositional`, `Console`, `Hosted`, `Lexeme`, `Store` | Workspace substrates for lexemes, assembly, composition, telemetry, hosting and storage |
| `Identity` (build)                                                   | Emits the package version and build identity                                            |
| `bbtree`                                                             | Ordered map substrate for transport messages, registries and endpoint validation        |
| `@cloudflare/workers-types`, `@types/node`, `vitest` (dev)           | Workers types, Node type definitions and the TypeScript test runner                     |

---

## Security 🔒

[`Common`][Common] 🧑🏻‍🏭 enforces security at the architectural level:

| Layer              | Mechanism                                                                                                                       |
| ------------------ | ------------------------------------------------------------------------------------------------------------------------------- |
| **Architecture**   | No concrete service implementations - consumers cannot bypass trait boundaries                                                  |
| **Type system**    | All capabilities are abstract `async trait`s with explicit type signatures                                                      |
| **Error types**    | Single `Error::Common::Enum` prevents information leakage through ad-hoc error types                                            |
| **Dependencies**   | No `gRPC` server or network transport implementation; `tauri` supplies only `From<tauri::Error>`; no `redb` or `oxc` dependency |
| **Telemetry**      | Capture is a no-op in release builds; `Allowed::OTLP` requires `debug_assertions` and both `Capture` and `Emit`                 |
| **Data contracts** | `serde`-compatible DTOs with explicit schemas prevent deserialization attacks                                                   |
| **Boundary**       | Product-plane gate refuses forbidden tokens, forbidden dependencies, local classification ledgers and `pub use` facades         |
| **Testing**        | Mock implementations and runtime contract tests allow security-critical paths to be tested in isolation                         |

---

## Compatibility 🔌

[`Common`][Common] 🧑🏻‍🏭 is designed to be compatible with:

| Target                                                            | Integration                                                                                                                      |
| ----------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️                                       | Primary consumer - implements traits, executes effects, consumes DTOs and transport vocabulary                                   |
| [**Grove**][Grove] 🌳                                             | Owns the concrete gRPC, IPC and WASM transport strategies; uses shared telemetry and error vocabulary                            |
| [**Maintain**][Maintain] 💪🏻                                       | Reads transport manifest contracts, environment, IPC, policy tables and build defines; owns the build, update and format CLI     |
| [**Rest**][Rest] ⛱️                                               | Reads the policy tables, `IPC` vocabulary and telemetry surface                                                                  |
| [**Air**][Air] 🪁                                                 | Reads `Probe` policy tables, uses telemetry and the boundary gate                                                                |
| [**Echo**][Echo] 📣                                               | Uses the telemetry capture surface and boundary gate                                                                             |
| [**Mist**][Mist] 🌫️                                               | Uses the telemetry capture surface and boundary gate                                                                             |
| [**SideCar**][SideCar] 🚃                                         | Uses the telemetry surface and boundary gate                                                                                     |
| [**Cache**][Cache] 📦                                             | Uses the boundary gate                                                                                                           |
| [**Vine**][Vine] 🌿                                               | Uses the `IPC` vocabulary and boundary gate                                                                                      |
| [**Wind**][Wind] 🍃 / [**Sky**][Sky] 🌌 / [**Cocoon**][Cocoon] 🦋 | Substitute the shared build defines; [`Wind`][Wind] mirrors the define table into `Element/Wind/Source/Configuration/Defines.ts` |
| **Tests**                                                         | Mock implementations and `vitest` / assembly tests enable isolated verification                                                  |

---

## API Reference 📖

- [Architecture](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md) -
  abstract core traits, DTO layout and transport contract
- [Deep Dive](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/DeepDive.md) -
  the effect system, trait-based dependency injection, and guide for adding new
  services
- [Element README](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/README.md) -
  current shape, source map and boundaries
- **[Rust API Documentation](https://rust.documentation.common.editor.land/)** 📖
- [Library Root](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Library.rs) -
  module index and re-exports
- [Effect System](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Runtime/Effect/) -
  `Action`, `RunTime` and `Execute`
- [Environment](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Runtime/Environment/) -
  `Trait`, `Has`, `Requires`, `Keys` and `Values`
- [Transport Contract](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Communication/Transport/Contract/Strategy.rs) -
  `Transport::Strategy::ContractStrategy`
- [Telemetry](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Communication/Telemetry.rs) -
  shared `OTLP` surface
- [Boundary Gate](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Runtime/Boundary.rs) -
  product-plane checks
- [Build Defines](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Runtime/Build/Define.rs) -
  shared bundler define table
- [DTO Inventory](https://github.com/CodeEditorLand/Maintain/tree/Current/DeriveDTO/Source/DTO/Manifest/Family.rs) -
  DTO families and generated outputs

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Common/tree/Current/CHANGELOG.md) -
  version history
- [Architecture Overview](https://Editor.Land/Doc/architecture) - internal
  module structure
- [**Mountain**][Mountain] ⛰️ - primary consumer implementing
  [`Common`][Common] 🧑🏻‍🏭 traits -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Grove**][Grove] 🌳 - `Rust`/`WASM` extension host and transport
  implementations - [GitHub](https://github.com/CodeEditorLand/Grove)
- [**Cocoon**][Cocoon] 🦋 - vanilla `VS Code` extension host, single-process -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- [**Wind**][Wind] 🍃 - service layer and shared build defines -
  [GitHub](https://github.com/CodeEditorLand/Wind)
- [**Echo**][Echo] 📣 - work-stealing scheduler -
  [GitHub](https://github.com/CodeEditorLand/Echo)
- [**Air**][Air] 🪁 - background daemon -
  [GitHub](https://github.com/CodeEditorLand/Air)
- [**Maintain**][Maintain] 💪🏻 - maintenance toolkit and build CLI -
  [GitHub](https://github.com/CodeEditorLand/Maintain)
- [**Rest**][Rest] ⛱️ - `TypeScript` compiler and output-transform Element -
  [GitHub](https://github.com/CodeEditorLand/Rest)
- [**Vine**][Vine] 🌿 - `gRPC` protocol layer -
  [GitHub](https://github.com/CodeEditorLand/Vine)
- [**Cache**][Cache] 📦 - cache Element -
  [GitHub](https://github.com/CodeEditorLand/Cache)
- [**Mist**][Mist] 🌫️ - filesystem indexing sidecar -
  [GitHub](https://github.com/CodeEditorLand/Mist)
- [**SideCar**][SideCar] 🚃 - sidecar download and bootstrap -
  [GitHub](https://github.com/CodeEditorLand/SideCar)
- [Why Rust](https://Editor.Land/Doc/why-rust)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the
[`LICENSE`](https://github.com/CodeEditorLand/Common/tree/Current/LICENSE) file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Common/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Common) |
[Report an Issue](https://github.com/CodeEditorLand/Common/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
