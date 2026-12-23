# **Common**

**Plane / Owner** - Product plane, owner `Common`: consumes observed/classified
`RouteState` rows and generated contracts; never reads `Research/Keys`, driver
crates or `Research/` artifacts; boundary audited by `Maintain::Boundary`
(`MaintainBoundary` / `ElementBoundary` gates).

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Common" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Common?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Common?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Common?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Common" target="_blank">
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
			<a href="https://GitHub.Com/CodeEditorLand/Common" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Common/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Common/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Common/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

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

## Overview 📋

**Common** is the architectural core of the Land Code Editor and the shared
vocabulary every Element speaks. It defines the contracts and the small
supporting primitives, not the service implementations. Think of it as the
agreement that `Mountain` ⛰️, `Grove` 🌳, `Cocoon` 🦋, `Wind` 🍃 and every
sidecar build against.

Common gives the editor one shared vocabulary for services, data, errors and
communication. Operations are described as values, so they can be tested without
a running editor.

Shared data shapes keep the host and its sidecars in step, while one transport
contract hides the wire protocol. Telemetry stays opt-in, and one define table
keeps the bundlers aligned.

It defines several things that the rest of the system depends on:

- **Service contracts** - Abstract `async trait`s and effect constructors for
  the editor domains: `Authentication`, `Chat`, `Comments`, `Command`,
  `Configuration`, `CustomEditor`, `Debug`, `Diagnostic`, `Document`,
  `Environment`, `ExtensionManagement`, `FileSystem`, `IPC`, `Keybinding`,
  `LanguageFeature`, `LanguageModel`, `Localization`, `Notebook`, `Output`,
  `Progress`, `Search`, `Secret`, `SourceControlManagement`, `StatusBar`,
  `Storage`, `Synchronization`, `Tasks`, `Terminal`, `Testing`, `TreeView`,
  `UriHandler`, `UserInterface`, `Webview`, `Window` and `Workspace`. Each trait
  says _what_ needs to happen, never _how_.
- **Effect system** - `Effect::Action::Struct` describes an async operation as a
  first-class value (`Action::Once::Struct` for a one-shot operation),
  `Effect::RunTime::Trait` executes it against an environment, and
  `Effect::Execute::Fn` is the generic run helper. Operations can be inspected,
  composed and tested before execution.
- **Environment and DI** - `Environment::Trait` is the capability-provider
  marker; `Environment::Has::Trait` exposes an environment and
  `Environment::Requires::Trait<Capability>` obtains a shared capability.
- **Data Transfer Objects (DTOs)** - Serde-compatible structs per service domain
  plus the top-level `DTO` module, forming the stable IPC contract between
  `Mountain` ⛰️, `Cocoon` 🦋, `Grove` 🌳 and all sidecars.
- **Unified error handling** - `Error::Common::Enum` covers filesystem,
  configuration, command, language-feature, IPC, test, tree-view, webview and
  general failures, with conversions from `std::io::Error`, `serde_json::Error`
  and `tauri::Error`.
- **Transport contract** - `Transport::Strategy::Trait` defines connect,
  disconnect, request, notification, streaming, capability and metrics
  operations without committing to a wire protocol. Concrete `gRPC`, `IPC`,
  `WASM` and `Mist` transports live in `Grove` 🌳.
- **Telemetry** - `Telemetry/` is the shared `OTLP` telemetry surface consumed
  by all `Rust` sidecars. `PostHog` is decommissioned; emission is
  development-only and opt-in through `.env.Land.Telemetry`.
- **Build defines** - `Build::Define::Table` is the `Rest`/`Vite` define
  vocabulary mirrored into `Wind` 🍃's `Defines.ts` with `ResolveDefines`.
- **TypeScript companions** - `Configuration/Source/*.ts` provides the
  dependency-free `Container`, `EffectSmol`, `PubSub`, `Ref`, `Result` and
  `Errors` runtime helpers, and `TypeScript/{Function,Interface}` holds the
  Workers crypto/access helpers with a `vitest` suite.

**Common is engineered to:**

1. **Define Pure Abstractions** - Every application capability is expressed as
   an `async trait` with zero concrete implementation logic in the Rust
   contracts.
2. **Enable Compile-Time DI** - The `Environment` traits let components declare
   what services they need without hard-coding where those services come from.
3. **Stabilize Data Contracts** - All DTOs and error types form the stable IPC
   contract between `Mountain` ⛰️, `Cocoon` 🦋, `Grove` 🌳 and all sidecars.
4. **Provide Transport-Agnostic Communication** - The `Transport::Strategy`
   trait abstracts the wire protocol so the same handler code works over `gRPC`,
   `IPC`, `WASM` or `Mist` without changes.
5. **Keep Bundlers in Lockstep** - One define table in `Build/Define.rs` is
   mirrored to `Wind` 🍃 so `Rest` and `Vite` cannot drift.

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

    `Configuration/Source/IPC/Channel.rs` defines 572 Wind↔Mountain channels
    (568 `prefix:method` colon wires plus 4 legacy non-colon wires) and
    `IPC/SkyEvent.rs` defines 182 `sky://` events (the four notebook kernel
    channels included); `Wind` mirrors both tables. Chat and language-model
    state is intentionally absent from the `sky://` catalog: Sky has no chat or
    language-model UI bridge, so no `sky://chat/*` or `sky://languageModel/*`
    channel exists; the workbench reads its own services and the ext-host side
    runs through Cocoon reverse routes, with `sky://aiSettingsSearch/*` the one
    LM family that has a live Sky listener (`InstallSearch`).
    `LanguageFeature/DTO/ProviderType.rs` has 55 variants, with
    `DocumentRangeSemanticTokens` (52), `NewSymbolNames` (53) and
    `StructuralDiff` (54) added at the end. The seven provider-contract modules
    `CustomEditor`, `Debug`, `ExtensionManagement`, `Keybinding`, `Search`,
    `Synchronization` and `Testing` declare their traits here. Provenance note:
    `SkyChannels.ts` `EmittedFrom` is a syntactic scan of Mountain emit sites;
    it skips `//! ## Legacy` modules, so the unreachable typed gRPC handler
    files under `Mountain/Configuration/Source/RPC/CocoonService/` are no longer
    listed as emitters. The two dead task channels (`sky://task/execute`,
    `sky://task/terminate`) and the two dead terminal channels
    (`sky://terminal/closed`, `sky://terminal/opened`) were removed together
    with their Sky listeners; dynamic `format!` channels narrow to the suffix
    literals named in their module, and the webview find-in-frame rows name
    their live `IPC/WindServiceHandlers/Webview.rs` emitter. The four rows that
    previously named only legacy helpers (`sky://decorations/changed`,
    `sky://editor/saveAll`, `sky://output/hide`, `sky://progress/update`) name
    their live callers. The Common wire tables changed only by removing those
    four dead task/terminal wires (`SkyEvent.rs` 186 -> 182 rows); the
    `Registry::Trait` signature is unchanged by the Mountain/Sky/Cocoon edits.
    Verification status: these edits are static-only; no build, typecheck or
    test has exercised them.

- **Unified error handling.**

    One structured error type covers every service domain. Conversions from I/O,
    JSON and Tauri errors keep handling consistent.

- **Transport-agnostic communication.**

    A transport contract separates handlers from the wire protocol. The same
    handler code runs over gRPC, IPC, WASM or Mist.

- **OTLP telemetry.**

    Shared OTLP telemetry is a no-op in release builds. Capture stays off unless
    development collection is enabled through `.env.Land.Telemetry` (`Pipe`,
    `Emit`, `Capture`, `Trace`, `Record`), and honors `Capture=false`.

- **Shared build define vocabulary.**

    One define table holds the shared build flags, render switch, telemetry keys
    and diagnostic switches. Maintain Codegen Sync mirrors it to `Wind` 🍃.

- **TypeScript runtime companions.**

    Dependency-free helpers cover containers, async results, event fan-out,
    reactive state, results and tagged errors. Workers crypto and access helpers
    sit alongside them.

- **Minimal dependencies.**

    The crate keeps its dependency set small and contains no gRPC server or
    transport implementation. The `tauri` dependency supplies only the error
    conversion.

---

## Core Architecture Principles 🏗️

| Principle               | Description                                                                                                                   | Key Components                                                                              |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| **Abstraction**         | Define every application capability as an abstract `async trait`. No concrete backend lives in the Rust contracts.            | `Configuration/Source/*/Provider.rs`, `Reader.rs`, `Writer.rs`, `Executor.rs`, `Manager.rs` |
| **Declarativism**       | Represent every operation as an `Effect::Action::Struct` value. The crate provides one constructor per operation.             | `Configuration/Source/Effect/*`, effect constructor files                                   |
| **Composability**       | The action system and trait-based DI are designed to compose complex workflows from simple, reusable pieces.                  | `Configuration/Source/Environment/*`, `Effect/*`                                            |
| **Contract-First**      | Define all data structures and error types first. These form the stable contract for all other components.                    | `Configuration/Source/*/DTO.rs`, `Error.rs`, `DTO.rs`                                       |
| **Single Define Table** | Keep the bundler define vocabulary in one Rust table and mirror it to `Wind` so bundlers cannot drift.                        | `Configuration/Source/Build/Define.rs`                                                      |
| **Purity**              | No `gRPC` server, network transport implementation or Tauri application logic; `tauri` is used only for its error conversion. | `Cargo.toml`, `Configuration/Source/Error.rs`                                               |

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
            Action["Effect::Action::Struct<br/>reusable async operation value"]:::common
            Runtime["Effect::RunTime::Trait<br/>executes actions via environment"]:::common
            Env["Environment::{Trait,Has,Requires}<br/>capability-based DI"]:::common
            Action -. requires capability .-> Env
            Runtime --> Action
        end
        subgraph DATA["Data Contracts"]
            Services["24 service domains<br/>traits + effect constructors"]:::common
            DTOs["DTO + per-domain DTOs<br/>serde-compatible"]:::common
            Errors["Error::Common::Enum<br/>universal error enum"]:::common
        end
        subgraph INFRA["Infrastructure"]
            Transport["Transport::Strategy::Trait<br/>CircuitBreaker \ Retry \ Selector \ Registry"]:::transport
            Telemetry["Telemetry - OTLP"]:::common
            Build["Build::Define::Table<br/>shared bundler defines"]:::common
            TS["TypeScript companions<br/>Container \ EffectSmol \ PubSub \ Ref \ Result"]:::common
        end
    end

    subgraph MOUNTAIN["Mountain ⛰️ - Primary Consumer"]
        MEnv["Environment providers"]:::mountain
        MRun["RunTime implementation"]:::mountain
        MEnv -.implements.-> Services
        MRun -.executes.-> Action
        MRun -.uses.-> DTOs
    end

    subgraph GROVE["Grove 🌳 - Transport + Telemetry"]
        GTrans["TransportStrategy implementations<br/>gRPC \ IPC \ WASM \ Mist"]:::consumer
        GTrans -.implements.-> Transport
    end

    Air["Air 🪁 daemon"]:::consumer
    Air -.uses.-> Transport
    Air -.uses.-> Telemetry

    Tests["tests/ + Test/Assembly.rs"]:::consumer
    Tests -.mocks / assembly.-> Services
```

**Connection paths:**

| Path                                         | Relationship                                 | Use Case                                         |
| -------------------------------------------- | -------------------------------------------- | ------------------------------------------------ |
| `Mountain` ⛰️ → `Common` 🧩                  | Implements traits, consumes effects and DTOs | Primary consumer of all service definitions      |
| `Grove` 🌳 → `Common` 🧩 transport layer     | Implements `Transport::Strategy::Trait`      | `gRPC`, `IPC`, `WASM` and `Mist` transports      |
| `Air` 🪁 → `Common` 🧩 transport + telemetry | Uses `Transport` and `Telemetry` modules     | Background daemon communication                  |
| Sidecars → `Common` 🧩 telemetry             | Consumes the `OTLP` emit surface             | Shared telemetry across all `Rust` sidecars      |
| `Wind` 🍃 / `Cocoon` 🦋 → `Common` 🧩        | Mirrors build defines and DTO contract       | Bundler define parity and IPC data compatibility |
| `tests/` → `Common` 🧩                       | Runtime contract and assembly tests          | Fast, isolated unit and declaration tests        |

---

## Key Components 🧩

| Component               | Path                                                                                         | Description                                                                                                                                                                         |
| ----------------------- | -------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Root            | `Configuration/Source/Library.rs`                                                            | Crate root and module index.                                                                                                                                                        |
| Home                    | `Configuration/Source/Home.rs`                                                               | Compile-time `Element/Common` and `Configuration/Source` paths.                                                                                                                     |
| Assembly                | `Configuration/Source/Assembly.rs`                                                           | `Composite::Element_Assembly!` declaration (materials, requires, provides).                                                                                                         |
| Surface                 | `Configuration/Source/Surface.rs` + `Surface/`                                               | Surface id grammar (`Identity`) and tree path scheme (`Path`).                                                                                                                      |
| Template Lexeme         | `Configuration/Source/Template.rs`                                                           | Local `C!` lexeme for metadata parsing and `InvalidArgument` refusals.                                                                                                              |
| Build Defines           | `Configuration/Source/Build.rs`, `Build/Define.rs`                                           | Shared bundler define table mirrored to Wind.                                                                                                                                       |
| Effect                  | `Configuration/Source/Effect.rs` + `Effect/`                                                 | `Action::Struct`, `Action::Once`, `RunTime::Trait`, `Execute::Fn`.                                                                                                                  |
| Environment             | `Configuration/Source/Environment.rs` + `Environment/`                                       | `Trait`, `Has::Trait`, `Requires::Trait` capability DI.                                                                                                                             |
| Error                   | `Configuration/Source/Error.rs`                                                              | `Error::Common::Enum` universal structured error enum.                                                                                                                              |
| DTO                     | `Configuration/Source/DTO.rs`                                                                | Workspace edit DTO; per-domain DTOs live in each service module.                                                                                                                    |
| Utility                 | `Configuration/Source/Utility.rs`                                                            | `URLSerializationHelper` for `url::Url` serde support.                                                                                                                              |
| Command                 | `Configuration/Source/Command.rs` + `Command/`                                               | `Executor` trait and `Execute`, `GetAll`, `Register`, `Unregister` constructors.                                                                                                    |
| Configuration           | `Configuration/Source/Configuration.rs` + dir                                                | `Provider` and `Inspector` traits, DTOs, `Get`, `Inspect`, `Update`.                                                                                                                |
| CustomEditor            | `Configuration/Source/CustomEditor.rs`                                                       | Custom editor provider service contract.                                                                                                                                            |
| Debug                   | `Configuration/Source/Debug.rs`                                                              | Debug session, breakpoint and DAP message contract.                                                                                                                                 |
| Diagnostic              | `Configuration/Source/Diagnostic.rs` + `Diagnostic/`                                         | `Manager` trait and `Clear`, `GetAll`, `Set` constructors.                                                                                                                          |
| Document                | `Configuration/Source/Document.rs` + `Document/`                                             | `Provider` trait and `Apply`, `Open`, `Save`, `SaveAll`, `SaveAs` constructors.                                                                                                     |
| ExtensionManagement     | `Configuration/Source/ExtensionManagement.rs`                                                | Extension install, uninstall and query contract.                                                                                                                                    |
| FileSystem              | `Configuration/Source/FileSystem.rs` + `FileSystem/`                                         | `Reader`, `Writer`, `Watcher` traits and `Copy`, `CreateDirectory`, `CreateFile`, `Delete`, `ReadDirectory`, `ReadFile`, `Rename`, `StatFile`, `WriteFileBytes`, `WriteFileString`. |
| IPC                     | `Configuration/Source/IPC.rs` + `IPC/`                                                       | `Channel`, `Provider`, `Request`, `Proxy`, `Notify`, `SkyEvent`, `EstablishHostConnection`.                                                                                         |
| Keybinding              | `Configuration/Source/Keybinding.rs`                                                         | Keybinding provider contract.                                                                                                                                                       |
| LanguageFeature         | `Configuration/Source/LanguageFeature.rs` + dir                                              | Provider registry, register/unregister constructors, 20 provider methods and DTOs.                                                                                                  |
| Output                  | `Configuration/Source/Output.rs` + `Output/`                                                 | `OutputChannelManager` and append, clear, register, reveal, dispose constructors.                                                                                                   |
| Search                  | `Configuration/Source/Search.rs`                                                             | Search provider contract.                                                                                                                                                           |
| Secret                  | `Configuration/Source/Secret.rs` + `Secret/`                                                 | `SecretProvider` and `DeleteSecret`, `GetSecret`, `StoreSecret`.                                                                                                                    |
| SourceControlManagement | `Configuration/Source/SourceControlManagement.rs` + dir                                      | SCM provider trait and DTOs.                                                                                                                                                        |
| StatusBar               | `Configuration/Source/StatusBar.rs` + `StatusBar/`                                           | Status bar provider and entry DTO.                                                                                                                                                  |
| Storage                 | `Configuration/Source/Storage.rs` + `Storage/`                                               | `StorageProvider`, `GetStorageItem`, `SetStorageItem`.                                                                                                                              |
| Synchronization         | `Configuration/Source/Synchronization.rs`                                                    | Workspace synchronization provider contract.                                                                                                                                        |
| Telemetry               | `Configuration/Source/Telemetry.rs` + `Telemetry/`                                           | `Capture`, `Client`, `Configuration`, `EmitOTLPSpan`, `Initialize`, `Allowed`, `Tier`, `Traceparent`.                                                                               |
| Terminal                | `Configuration/Source/Terminal.rs` + `Terminal/`                                             | `TerminalProvider` and `CreateTerminal`.                                                                                                                                            |
| Testing                 | `Configuration/Source/Testing.rs`                                                            | Test controller contract.                                                                                                                                                           |
| Transport               | `Configuration/Source/Transport.rs` + `Transport/`                                           | `Strategy::Trait`, request/response/error/config/context/selector/registry, circuit breaker, retry, correlation, timestamp, type detection.                                         |
| TreeView                | `Configuration/Source/TreeView.rs` + `TreeView/`                                             | Tree view provider and item/options DTOs.                                                                                                                                           |
| UserInterface           | `Configuration/Source/UserInterface.rs` + dir                                                | Dialog, message, input box, quick pick and file filter contracts and DTOs.                                                                                                          |
| Webview                 | `Configuration/Source/Webview.rs` + `Webview/`                                               | Webview provider and content options DTO.                                                                                                                                           |
| Workspace               | `Configuration/Source/Workspace.rs` + `Workspace/`                                           | `WorkspaceProvider`, `EditApplier`, `ApplyEdit`, `FindFiles`, `FolderInfo`, `FoldersInfo`, `Name`, `OpenFile`, `RequestTrust`, `Trusted`, `ConfigurationPath`.                      |
| TypeScript Runtime      | `Configuration/Source/{Container,EffectSmol,Errors,PubSub,Ref,Result}.ts`                    | Dependency-free runtime companions for the TypeScript side.                                                                                                                         |
| Workers Crypto API      | `TypeScript/Function/`, `TypeScript/Interface/`                                              | `Access`, `Decrypt`, `Encrypt`, `Get`, `Put`, `Redirect`, `Response`, `Uint8ArrayFromObject`.                                                                                       |
| Element Card            | `Source/Template.rs`                                                                         | Index-card renderer for the Element (`🧑🏻‍🏭`).                                                                                                                                         |
| Tests                   | `tests/`, `Test/Assembly.rs`, `Test/Boundary.rs`, `Test/IPCVocabulary.rs`, `Test/Surface.rs` | Vitest contract tests and the Rust assembly, boundary, IPC vocabulary and surface tests.                                                                                            |

---

## Project Structure 🗺️

```text
Element/Common/
├── Configuration/
│   └── Source/
│       ├── Library.rs                 # Crate root and module index
│       ├── Home.rs                    # Crate and source paths
│       ├── Assembly.rs                # Composite assembly declaration
│       ├── Surface.rs                 # Surface id grammar and path owner
│       │   ├── Identity.rs            # Surface id grammar and validation
│       │   └── Path.rs                # Tree roots, builders and extractors
│       ├── Template.rs                # Local C! lexeme
│       ├── Build.rs                   # Build define module
│       │   └── Define.rs              # Shared bundler define table
│       ├── Effect.rs                  # Effect namespace
│       │   ├── Action.rs              # Action::Struct + Action::Once
│       │   ├── RunTime.rs             # Effect::RunTime::Trait
│       │   └── Execute.rs             # Execute::Fn helper
│       ├── Environment.rs             # Environment namespace
│       │   ├── Has.rs                 # Has::Trait
│       │   └── Requires.rs            # Requires::Trait
│       ├── Error.rs                   # Error::Common::Enum
│       ├── DTO.rs                     # Workspace edit DTO
│       ├── Utility.rs                 # URLSerializationHelper
│       ├── Command.rs + Command/      # Command contract + 5 effect modules
│       ├── Configuration.rs + Configuration/  # Provider, Inspector, DTO/, Get, Inspect, Update
│       ├── Diagnostic.rs + Diagnostic/
│       ├── Document.rs + Document/
│       ├── FileSystem.rs + FileSystem/        # Reader, Writer, Watcher, DTO, 10 effects
│       ├── IPC.rs + IPC/                      # Channel, Provider, Request, Proxy, Notify, SkyEvent
│       ├── LanguageFeature.rs + LanguageFeature/  # Registry, providers, DTO/
│       ├── Output.rs + Output/
│       ├── Secret.rs + Secret/
│       ├── SourceControlManagement.rs + SourceControlManagement/
│       ├── StatusBar.rs + StatusBar/
│       ├── Storage.rs + Storage/
│       ├── Telemetry.rs + Telemetry/          # Capture, Client, Configuration, EmitOTLPSpan, ...
│       ├── Terminal.rs + Terminal/
│       ├── Transport.rs + Transport/          # Strategy, CircuitBreaker, Retry, Selector, Registry
│       ├── TreeView.rs + TreeView/
│       ├── UserInterface.rs + UserInterface/
│       ├── Webview.rs + Webview/
│       ├── Workspace.rs + Workspace/
│       ├── CustomEditor.rs            # Single-file service contracts
│       ├── Debug.rs
│       ├── ExtensionManagement.rs
│       ├── Keybinding.rs
│       ├── Search.rs
│       ├── Synchronization.rs
│       ├── Testing.rs
│       ├── Container.ts               # Service token / DI container
│       ├── EffectSmol.ts              # Async result runtime
│       ├── Errors.ts                  # Tagged TypeScript errors
│       ├── PubSub.ts                  # Fan-out event bus
│       ├── Ref.ts                     # Reactive state cell
│       └── Result.ts                  # Ok / Err helpers
├── TypeScript/
│   ├── Function/                      # Access, Decrypt, Encrypt, Get, Put, Redirect, Response, Uint8ArrayFromObject
│   └── Interface/                     # Matching interfaces + Data, Object
├── tests/                             # Vitest: AsyncAbort, Container, EffectSmol, Uint8ArrayFromObject
├── Test/
│   ├── Assembly.rs                    # Element assembly declaration test
│   ├── Boundary.rs                    # Product-plane boundary gate tests
│   ├── IPCVocabulary.rs               # Dispatch vocabulary vs the channel registry
│   └── Surface.rs                     # Surface id and path round-trip tests
├── Source/
│   └── Template.rs                    # Element index card
├── Documentation/GitHub/
│   ├── Architecture.md
│   └── DeepDive.md
├── Cargo.toml
├── package.json
├── vitest.config.ts
├── tsconfig.json
├── CHANGELOG.md
├── LICENSE
└── README.md
```

---

## In the Land Project 🔌

`Common` is the foundational contract layer upon which the entire native backend
is built. It has no knowledge of its consumers, but they are entirely dependent
on it.

### Integration 🔗

| Consumer        | How Common is Used                                                                                     |
| --------------- | ------------------------------------------------------------------------------------------------------ |
| **Mountain** ⛰️ | Primary consumer - implements the traits with concrete providers and executes `Effect::Action` values. |
| **Grove** 🌳    | Implements `Transport::Strategy::Trait` for `gRPC`, `IPC`, `WASM` and `Mist`; uses shared telemetry.   |
| **Cocoon** 🦋   | Shares the DTO data contract vocabulary over IPC.                                                      |
| **Wind** 🍃     | Mirrors `Build/Define.rs` into `Defines.ts` and consumes the shared service vocabulary.                |
| **Air** 🪁      | Uses the `Transport` and `Telemetry` modules for daemon communication.                                 |
| **Echo** 📣     | Consumes the shared `OTLP` telemetry pipe.                                                             |
| **Sidecars**    | All `Rust` sidecars consume the shared telemetry pipe.                                                 |
| **Tests**       | Mock trait providers and the `tests/` runtime contracts enable isolated unit testing.                  |

---

## Getting Started 🚀

### Prerequisites 📦

- **`Rust`** 1.85 or later (edition 2024; the workspace pins a nightly toolchain
  with `rustfmt`, `clippy` and `rust-src`)
- **Node.js** and **pnpm** for the TypeScript runtime companions and the
  `vitest` suite

### Build 📦

`Common` is intended to be used as a local workspace dependency within the
`Land` workspace:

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

### Test 🧪

```bash
# Rust tests
cargo test -p Common

# TypeScript contract tests (vitest)
pnpm test
```

`pnpm test` runs `vitest run` over `tests/AsyncAbort.test.ts`,
`tests/Container.test.ts`, `tests/EffectSmol.test.ts` and
`tests/Uint8ArrayFromObject.test.ts`. `cargo test -p Common` runs the
`Assembly`, `Boundary`, `IPCVocabulary` and `Surface` tests from `Test/`.

### Usage 🚀

1. **Implement a Trait:** In the consuming Element, provide the concrete
   implementation for a `Common` trait.

```rust
// In the consuming Element

use Common::Environment;
use Common::Error::Common as CommonError;
use Common::FileSystem;

#[async_trait]
impl FileSystem::Reader::Trait for MountainEnvironment {
    async fn ReadFile(&self, Path: &PathBuf) -> Result<Vec<u8>, CommonError::Enum> {
        // ... actual tokio::fs call ...
    }
    // ... StatFile, ReadDirectory ...
}
```

2. **Create and Execute an Effect:** In business logic, create an
   `Effect::Action::Struct` and run it through an `Effect::RunTime::Trait`.

```rust
// In a Mountain service or command

use std::path::PathBuf;
use std::sync::Arc;

use Common::Effect::{Execute, RunTime};
use Common::Error::Common as CommonError;
use Common::FileSystem;

async fn SomeLogic(RunTime: Arc<impl RunTime::Trait>) -> Result<Vec<u8>, CommonError::Enum> {
    let ReadEffect = FileSystem::ReadFile::Fn(PathBuf::from("/my/file.txt"));

    Execute::Fn(RunTime, ReadEffect).await
}
```

### Key Dependencies 🧩

| Crate                                                                              | Purpose                                                                                 |
| ---------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| `serde`, `serde_json`                                                              | Serialization for all DTOs and error payloads                                           |
| `tokio`                                                                            | Async runtime for trait definitions and tests                                           |
| `async-trait`                                                                      | Enables `async fn` in trait definitions                                                 |
| `thiserror`                                                                        | Derive macro for `Error::Common::Enum`                                                  |
| `url`, `uuid`, `futures`, `anyhow`, `log`, `rand`                                  | Supporting types for URLs, IDs, streams, errors and logging                             |
| `tauri`                                                                            | Supplies `tauri::Error` for the `Error::Common::Enum` conversion                        |
| `Lexeme`, `Connective`, `Compositional`, `Composite`, `Console`, `Hosted`, `Store` | Workspace substrates for lexemes, assembly, composition, telemetry, hosting and storage |
| `bbtree` (dev)                                                                     | Ordered map used by tests                                                               |

---

## Security 🔒

Common enforces security at the architectural level:

| Layer              | Mechanism                                                                                                              |
| ------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| **Architecture**   | No concrete service implementations - consumers cannot bypass trait boundaries                                         |
| **Type system**    | All capabilities are abstract `async trait`s with explicit type signatures                                             |
| **Error types**    | Single `Error::Common::Enum` prevents information leakage through ad-hoc error types                                   |
| **Dependencies**   | No `gRPC` server or network transport implementation; `tauri` is used only for its error conversion                    |
| **Telemetry**      | Capture functions are no-ops in release builds (`cfg!(debug_assertions)`) and honor `Capture=false` and per-pipe gates |
| **Data contracts** | `serde`-compatible DTOs with explicit schemas prevent deserialization attacks                                          |
| **Testing**        | Mock implementations and runtime contract tests allow security-critical paths to be tested in isolation                |

---

## Compatibility 🔌

Common is designed to be compatible with:

| Target          | Integration                                                                                  |
| --------------- | -------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️ | Primary consumer - implements traits, executes effects, consumes DTOs                        |
| **Grove** 🌳    | Implements `Transport::Strategy::Trait` for `gRPC`, `IPC`, `WASM` and `Mist`; uses telemetry |
| **Cocoon** 🦋   | Shares the DTO data contract vocabulary over IPC                                             |
| **Wind** 🍃     | Mirrors `Build/Define.rs` into `Defines.ts` and shares service vocabulary                    |
| **Air** 🪁      | Consumes `Transport` and `Telemetry` modules for daemon communication                        |
| **Echo** 📣     | Consumes the shared `OTLP` telemetry pipe                                                    |
| **Sidecars**    | All `Rust` sidecars consume the shared telemetry pipe                                        |
| **Tests**       | Mock implementations and `vitest` / assembly tests enable isolated verification              |

---

## API Reference 📖

- [Architecture](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md) -
  abstract core traits, DTO layout and transport contract
- [Deep Dive](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/DeepDive.md) -
  the effect system, trait-based dependency injection, and guide for adding new
  services
- **[Rust API Documentation](https://rust.documentation.common.editor.land/)** 📖
- [Library Root](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Library.rs) -
  module index and re-exports
- [Effect System](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Effect/) -
  `Action`, `RunTime` and `Execute`
- [Transport Contract](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Transport/Strategy.rs) -
  `Transport::Strategy::Trait`
- [Telemetry](https://github.com/CodeEditorLand/Common/tree/Current/Configuration/Source/Telemetry.rs) -
  shared `OTLP` surface

---

## Related Documentation 📖

- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Common/tree/Current/CHANGELOG.md) -
  version history
- [Architecture Overview](https://Editor.Land/Doc/architecture) - internal
  module structure
- **Mountain** ⛰️ - primary consumer implementing Common traits -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Grove** 🌳 - `Rust`/`WASM` extension host and transport implementations -
  [GitHub](https://github.com/CodeEditorLand/Grove)
- **Cocoon** 🦋 - vanilla `VS Code` extension host, single-process -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- **Wind** 🍃 - service layer and shared build defines -
  [GitHub](https://github.com/CodeEditorLand/Wind)
- **Echo** 📣 - work-stealing scheduler -
  [GitHub](https://github.com/CodeEditorLand/Echo)
- **Air** 🪁 - background daemon -
  [GitHub](https://github.com/CodeEditorLand/Air)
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

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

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

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Common) |
[Report an Issue](https://github.com/CodeEditorLand/Common/issues) |
[Security Policy](https://github.com/CodeEditorLand/Common/security/policy)
