# [`Common`][Common] 🧑🏻‍🏭 Architecture

[`Common`][Common] 🧑🏻‍🏭 is the shared contract and primitive Element for
[`Land`][Land] 🏞️. It is an abstract library: every application capability is
declared as an async trait, operations are described as values, and the shared
data, error, transport and telemetry vocabulary lives here. No concrete backend
implementation lives in the crate.

The Rust crate root is `Configuration/Source/Library.rs`; the TypeScript
companions sit beside it at `Configuration/Source/EffectSmol.ts`,
`Configuration/Source/Container.ts`, `Configuration/Source/Errors.ts`,
`Configuration/Source/PubSub.ts`, `Configuration/Source/Ref.ts` and
`Configuration/Source/Result.ts`. The manifest is `Cargo.toml`; the build script
is `Configuration/Build.rs`. [`Maintain`][Maintain] 💪🏻 owns the build, update
and format CLI; [`Common`][Common] 🧑🏻‍🏭 keeps its helper scripts at
`Source/prepublishOnly.sh` and `Source/RestBinary.source`.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Canonical Type System](#canonical-type-system)
3. [Architecture Principles](#architecture-principles)
4. [Trait Architecture](#trait-architecture)
5. [Effect System](#effect-system)
6. [Environment and Dependency Injection](#environment-and-dependency-injection)
7. [Data Transfer Objects](#data-transfer-objects)
8. [Error Model](#error-model)
9. [Transport Layer](#transport-layer)
10. [Telemetry](#telemetry)
11. [Service Domain Map](#service-domain-map)
12. [Related Documentation](#related-documentation)

---

```mermaid
graph TB
    subgraph Common["Common shared contracts"]
        TRAITS["Async trait contracts<br/>Contract / Workbench / Services"]
        EFFECT["Effect::Action / Effect::RunTime<br/>description and execution"]
        ENV["Environment::Requires<br/>capability DI"]
        DTO["DTO modules<br/>serde camelCase shapes"]
        ERR["Error::Common::Enum<br/>one shared error type"]
        TRANSPORT["Transport contracts<br/>Strategy / Retry / Manifest / Selector"]
        TELEMETRY["Telemetry<br/>OTLP only, dev opt-in"]
        TS["TypeScript companions<br/>EffectSmol / Container / PubSub / Ref / Result / Errors"]

        TRAITS --> EFFECT
        EFFECT --> ENV
        ENV -->|"Require()"| TRAITS
        DTO --> TRAITS
        ERR --> TRAITS
        ERR --> EFFECT
        TRANSPORT --> ENV
        TELEMETRY -.->|"land:<tier>:* spans"| TRAITS
    end

    EFFECT -->|"Run via"| RUNTIME["Effect::RunTime::EffectRunTime<br/>Mountain ApplicationRunTime<br/>Echo-backed"]
```

## Overview 📋

[`Common`][Common] 🧑🏻‍🏭 defines the architectural language of the native
ecosystem:

- Every service interface, data contract, transport contract and telemetry emit
  path originates here.
- [`Mountain`][Mountain] ⛰️ implements the contracts; [`Air`][Air] 🪁,
  [`Cache`][Cache] 📦, [`Echo`][Echo] 📣, [`Grove`][Grove] 🌳,
  [`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Rest`][Rest] ⛱️,
  [`SideCar`][SideCar] 🚃 and [`Vine`][Vine] 🌿 consume the shared vocabulary.
- The crate carries no gRPC server, transport implementation or Tauri
  application logic. The `tauri` crate supplies only the `From<tauri::Error>`
  conversion.

| Attribute              | Value                                                                                                                                                                                                                |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language               | `Rust` (edition 2024) with `TypeScript` companions                                                                                                                                                                   |
| Crate type             | Library (`rlib`); no binary                                                                                                                                                                                          |
| Crate root             | `Configuration/Source/Library.rs`                                                                                                                                                                                    |
| Workspace dependencies | Substrate crates `Carrier`, `Composite`, `Compositional`, `Connective`, `Console`, `Hosted`, `Lexeme`, `Store`                                                                                                       |
| External dependencies  | `anyhow`, `async-trait`, `futures`, `log`, `rand`, `serde`, `serde_json`, `tauri`, `thiserror`, `tokio`, `url`, `uuid`                                                                                               |
| Consumers              | [`Air`][Air] 🪁, [`Cache`][Cache] 📦, [`Echo`][Echo] 📣, [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️, [`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Vine`][Vine] 🌿 |
| Build                  | `Maintain Build --Variant <name>` or `Maintain Build --Profile <name>`; [`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI                                                                              |
| Helper scripts         | `Source/prepublishOnly.sh` (compiles `Configuration/Source` with [`Rest`][Rest] ⛱️), `Source/RestBinary.source` (resolves the [`Rest`][Rest] binary)                                                                 |

---

## Canonical Type System 📐

`Common::Notice` is the Common owner of the canonical Container / Carrier
Algebra. It does `pub use Carrier::*;` from the domain-neutral
`Substrate/Carrier` crate and adds Common domain subjects and aliases:
`Container<Subject: Kind>` = `Notice<Subject: Kind>`, `Row`/`Item`,
`Link<R>`/`Edge<R>` with closed `RelationKind::Enum`/`Relation` markers,
`Facet`/`Facets`, `Channel`/`NoticeChannelRoute`/`NoticeChannelDelivery`,
`Placeholder<Container = ContainerRef, Notice = EntityID>`, Container
measurement types and `Define_Notice_Kind!`.

`Surface` is a thin domain namespace over `Notice<SurfaceKind>`
(`Container<SurfaceKind>`): `Kind`, `Pattern`, `State`, `Validate` (with
`Conform`), `Measurement`, `Descriptor`, `TypeShape` (`DescriptionCatalog`,
`ShapeFactCatalog`), `Gap` (with `Graph`), `Report`, `Project`, `Operation`,
`Process`, `Knowledge`, `Effect`, `Facet`, `Channel` and `Mapping`. The old
`Surface::Graph`/`Schema`/`Closure` and `SurfaceTaxonomy` copies are deleted and
folded into the one schema; `Common::Services::Surface` is the interface-facing
service-contract module, not the framework.

The Canonical Type Ontology metadata layer (`TypeDescriptor` = Container row
with `TypeID = NoticeID`/`EntityID`, `TypeRegistry`, `TypeGraph`, `TypeSchema`,
`TypeInstance`, `TypeRelation`, `TypeFamily`, `TypeCategory`, `MetaType`,
`TypeRole`, `Capability`, `UniversalType`) lives at
`Substrate/Carrier/Source/Ontology.rs` + `Source/Ontology/**`, re-exported at
the `Carrier` root and through `Common::Notice`; its migration owner lives at
`Substrate/Carrier/Source/Ontology/Migration.rs` + `Migration/**` (curated
metadata rows keyed by stable `TypeID`; derived file/module/declaration
inventory from `Maintain.SourceInventory`).
Behavior contracts for the row/alias/link/facet/channel/measurement model live
in `Element/Common/Test/TypeSystem.rs` + `Test/TypeSystem/**`; Surface behavior
contracts live in `Configuration/Source/Surface/Test.rs`. See [Container /
Carrier Algebra][LandAlgebra].

---

## Architecture Principles 📐

| Principle                    | Description                                                                                                                                                               | Key Components                                                                                                                               |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| **Pure Abstraction**         | Every capability is an async trait contract; no concrete host lives in the crate.                                                                                         | `Configuration/Source/Contract/`, `Configuration/Source/Workbench/`, `Configuration/Source/Services/`                                        |
| **Declarative Effects**      | Operations are `Effect::Action::EffectActionRow` values; `Effect::RunTime::EffectRunTime` executes them.                                                                  | `Configuration/Source/Runtime/Effect/`                                                                                                       |
| **Trait-Based DI**           | Capabilities are injected at compile time through `Environment::RuntimeEnvironment`, `Environment::Has::EnvironmentHas` and `Environment::Requires::EnvironmentRequires`. | `Configuration/Source/Runtime/Environment/`                                                                                                  |
| **Universal Error Handling** | One `Error::Common::Enum` covers every service domain.                                                                                                                    | `Configuration/Source/Runtime/Error.rs`                                                                                                      |
| **Contract-First Design**    | DTOs, traits and error variants are declared before any implementation.                                                                                                   | `Configuration/Source/Contract/`, `Configuration/Source/Workbench/`, `Configuration/Source/Services/`, `Configuration/Source/Runtime/DTO.rs` |
| **No Element Dependencies**  | The crate depends on Substrate crates and the external crates in `Cargo.toml`; no Element crate is a dependency.                                                          | `Cargo.toml`                                                                                                                                 |
| **Shared Policy Tables**     | Probe, profile, agent, route-shell, lifecycle and Tauri-config policy live in one owner.                                                                                  | `Configuration/Source/Domain/`                                                                                                               |
| **Bundler Parity**           | One define table is mirrored to [`Wind`][Wind] 🍃 so bundlers cannot drift.                                                                                               | `Configuration/Source/Runtime/Build/`                                                                                                        |
| **Canonical Row Algebra**    | Every concept is a typed Container/Notice row over the shared Carrier core; aliases and projections derive from the one schema.                                           | `Configuration/Source/Notice.rs`, `Configuration/Source/NoticeSupport.rs`, `Substrate/Carrier/Source/Ontology.rs`                            |

---

## Trait Architecture 📋

Every application capability is declared as an `async trait` bounded by
`Environment::RuntimeEnvironment + Send + Sync`. Contracts return
`Error::Common::Enum` (`Common::Enum` inside the crate) and never name a
concrete host. The filesystem contract is split so read-only consumers depend on
read capability alone.

```rust
#[async_trait]
pub trait Trait: Environment::RuntimeEnvironment + Send + Sync {
    async fn ReadFile(&self, Path: &PathBuf) -> Result<Vec<u8>, Common::Enum>;
    async fn StatFile(&self, Path: &PathBuf) -> Result<Stat::DTOStat, Common::Enum>;
    async fn ReadDirectory(&self, Path: &PathBuf) -> Result<Vec<(String, Type::ContractDTOEnum)>, Common::Enum>;
}
```

### Defined Service Contracts 📋

| Namespace   | Module                             | Contract traits                                                                                                                                                   | Domain                             |
| ----------- | ---------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------- |
| `Contract`  | `Authentication`                   | `Authentication::ContractAuthentication`                                                                                                                          | Authentication providers/sessions  |
| `Contract`  | `Chat`                             | `Chat::Trait`                                                                                                                                                     | Chat participants and sessions     |
| `Contract`  | `Command`                          | `Command::Executor::CommandExecutor`                                                                                                                              | Command registration/execution     |
| `Contract`  | `Comments`                         | `Comments::ContractComments`                                                                                                                                      | Comment controllers and threads    |
| `Contract`  | `Configuration`                    | `Configuration::Provider::ConfigurationProvider`, `Configuration::Inspector::ConfigurationInspector`                                                              | Settings                           |
| `Contract`  | `CustomEditor`                     | `CustomEditor::ContractCustomEditor`                                                                                                                              | Custom editors                     |
| `Contract`  | `Debug`                            | `Debug::ContractDebug`                                                                                                                                            | Debug sessions                     |
| `Contract`  | `Decoration`                       | `Decoration::ContractDecoration`                                                                                                                                  | Decorations                        |
| `Contract`  | `Diagnostic`                       | `Diagnostic::Manager::DiagnosticManager`                                                                                                                          | Diagnostics                        |
| `Contract`  | `Document`                         | `Document::Provider::DocumentProviderTrait`                                                                                                                       | Text documents                     |
| `Contract`  | `ExtensionManagement`              | `ExtensionManagement::ContractExtensionManagement`                                                                                                                | Extension discovery/management     |
| `Workbench` | `FileSystem`                       | `FileSystem::Reader::ContractReader`, `FileSystem::Writer::ContractWriter`, `FileSystem::Watcher::ContractWatcher`, `FileSystem::Provider::ContractProviderTrait` | File I/O and watching              |
| `Workbench` | `IPC`                              | `IPC::Provider::IPCProviderTrait`                                                                                                                                 | Sidecar communication              |
| `Workbench` | `Keybinding`                       | `Keybinding::WorkbenchKeybinding`                                                                                                                                 | Keybinding resolution              |
| `Workbench` | `LanguageFeature`                  | `LanguageFeature::Registry::ContractRegistryTrait`                                                                                                                | Language intelligence              |
| `Workbench` | `LanguageModel`                    | `LanguageModel::Trait`                                                                                                                                            | Language models, tools and MCP     |
| `Workbench` | `Localization`                     | `Localization::WorkbenchLocalization`                                                                                                                             | Localization bundles               |
| `Workbench` | `Notebook`                         | `Notebook::WorkbenchNotebook`                                                                                                                                     | Notebook documents                 |
| `Workbench` | `Output`                           | `Output::Manager::OutputManagerTrait`                                                                                                                             | Output channels                    |
| `Workbench` | `Progress`                         | `Progress::WorkbenchProgress`                                                                                                                                     | Progress reporting                 |
| `Workbench` | `Search`                           | `Search::WorkbenchSearch`                                                                                                                                         | Workspace text search              |
| `Workbench` | `Secret`                           | `Secret::Provider::SecretProviderTrait`                                                                                                                           | Secret storage                     |
| `Services`  | `Project::SourceControlManagement` | `SourceControlManagement::Provider::SourceControlManagementProviderTrait`                                                                                         | Source control                     |
| `Services`  | `Project::Storage`                 | `Storage::Provider::StorageProviderTrait`                                                                                                                         | Key-value storage                  |
| `Services`  | `Project::Synchronization`         | `Synchronization::ProjectSynchronization`                                                                                                                         | Workspace synchronization          |
| `Services`  | `Project::Tasks`                   | `Tasks::ProjectTasks`                                                                                                                                             | Task execution                     |
| `Services`  | `Project::Workspace`               | `Workspace::Provider::WorkspaceProviderTrait`, `Workspace::EditApplier::WorkspaceEditApplier`                                                                     | Workspace folders, edits and trust |
| `Services`  | `Quality::Testing`                 | `Testing::QualityTesting`                                                                                                                                         | Test controllers                   |
| `Services`  | `Surface::StatusBar`               | `StatusBar::Provider::StatusBarProviderTrait`                                                                                                                     | Status bar items                   |
| `Services`  | `Surface::Terminal`                | `Terminal::Provider::TerminalProviderTrait`, `Terminal::ShellIntegration::TerminalShellIntegrationTrait`                                                          | Terminals                          |
| `Services`  | `Surface::TreeView`                | `TreeView::Provider::TreeViewProviderTrait`                                                                                                                       | Tree views                         |
| `Services`  | `Surface::URIHandler`              | `URIHandler::SurfaceURIHandler`                                                                                                                                   | External URI handling              |
| `Services`  | `Surface::UserInterface`           | `UserInterface::Provider::UserInterfaceProviderTrait`                                                                                                             | Dialogs, messages and prompts      |
| `Services`  | `Surface::Webview`                 | `Webview::Provider::WebviewProviderTrait`                                                                                                                         | Webview panels                     |
| `Services`  | `Surface::Window`                  | `Window::SurfaceWindow`                                                                                                                                           | Window and editor surface          |

---

## Effect System ⚡

The Rust effect system treats an operation as a value.
`Effect::Action::EffectActionRow` stores a closure that needs a capability and
returns a future; nothing runs until `Effect::RunTime::EffectRunTime` supplies
the capability.

### Type Signature 📝

```rust
pub struct Struct<TCapability, TError, TOutput> {
    pub Function: Arc<
        dyn Fn(TCapability) -> Pin<Box<dyn Future<Output = Result<TOutput, TError>> + Send>>
            + Send
            + Sync,
    >,
}
```

- **`TCapability`**: the capability required to execute the operation.
- **`TError`**: the error type the operation may return.
- **`TOutput`**: the successful result type.

### Action Surface 🔄

| Operation | Signature                                                 | Behaviour                                                            |
| --------- | --------------------------------------------------------- | -------------------------------------------------------------------- |
| `New`     | `New(Function) -> Self`                                   | Wraps a reusable closure.                                            |
| `Apply`   | `Apply(&self, Capability) -> Result<TOutput, TError>`     | Runs the closure with the capability; requires `TCapability: Clone`. |
| `Map`     | `Map(self, F) -> Struct<TCapability, TError, TNewOutput>` | Transforms the successful output.                                    |
| `Clone`   | `Clone::clone`                                            | Clones the `Arc` pointer only.                                       |

`Effect::Action::Once::ActionOnce` is the one-shot sibling: `New` takes a
`FnOnce`, `Execute` consumes `self`, and the type is not `Clone`, so a one-shot
action cannot run twice. The surface has no separate `and_then`, `zip` or
`fallback` helpers; composition is done by nesting effect constructors and
`Map`.

### Effect Constructors 🏗️

Each operation has a constructor that builds the effect. The filesystem read
constructor is:

```rust
pub fn Fn(
    Path: PathBuf,
) -> Action::EffectActionRow<Arc<dyn Reader::ContractReader>, Common::Enum, Vec<u8>> {
    Action::EffectActionRow::New(Arc::new(move |Reader: Arc<dyn Reader::ContractReader>| {
        let PathClone = Path.clone();
        Box::pin(async move { Reader.ReadFile(&PathClone).await })
    }))
}
```

### Execution ▶️

`Effect::Execute::Fn` is the generic run helper. It delegates to
`RunTime::EffectRunTime::Run` and requires the runtime environment to provide
the capability:

```rust
pub async fn Fn<TRunTime, TCapabilityProvider, TError, TOutput>(
    RunTime: Arc<TRunTime>,
    Effect: Action::EffectActionRow<Arc<TCapabilityProvider>, TError, TOutput>,
) -> Result<TOutput, TError>
where
    TRunTime: RunTime::EffectRunTime,
    TRunTime::EnvironmentType: Requires::EnvironmentRequires<TCapabilityProvider>,
    TError: From<Common::Enum> + Send + Sync + 'static,
    TOutput: Send + Sync + 'static,
{
    RunTime.Run(Effect).await
}
```

[`Mountain`][Mountain] ⛰️'s `ApplicationRunTime` is the Echo-backed
implementation of `Effect::RunTime::EffectRunTime`.

---

## Environment and Dependency Injection 🧩

[`Common`][Common] 🧑🏻‍🏭 implements compile-time dependency injection through the
`Environment` namespace:

```rust
// Marker for an application environment.
pub trait Trait: Send + Sync + 'static {}

// Access to the environment held by a runtime.
pub trait Trait {
    type EnvironmentType: Environment::RuntimeEnvironment;
    fn GetEnvironment(&self) -> Arc<Self::EnvironmentType>;
}

// A capability an environment provides.
pub trait Trait<Capability: ?Sized>: Environment::RuntimeEnvironment {
    fn Require(&self) -> Arc<Capability>;
    fn Require_FromArc(this: &Arc<Self>) -> Arc<Capability> { ... }
}
```

- `Environment::RuntimeEnvironment` is an empty marker with a blanket
  implementation for `Arc<TEnvironment>`.
- `Environment::Has::EnvironmentHas` exposes the environment held by a runtime.
- `Environment::Requires::EnvironmentRequires<Capability>` returns a shared
  capability. It is infallible: the trait bound enforces that the environment
  provides the capability at compile time.
- `Environment::Keys` owns the shared environment-key vocabulary (`Caller`,
  `Shell`, `Build`, `PlistSkip`).
- `Environment::Values` is the `env` namespace contract: machine and session
  identity, app metadata, clipboard, shell, telemetry state, remote name, UI
  kind, log level and external URI operations.

### Capability Resolution Flow 🗺️

```text
Effect::Action::EffectActionRow<C, E, T>
    |
    v
Effect::RunTime::EffectRunTime::Run(Effect)
    |
    v
Environment::Requires::EnvironmentRequires<C>::Require()
    |
    v
Arc<C> (for example Arc<dyn FileSystem::Reader::ContractReader>)
    |
    v
Effect::Action::EffectActionRow::Apply(Capability)
```

[`Mountain`][Mountain] ⛰️ supplies the concrete capability implementations (for
example the `tokio`-backed filesystem reader). [`Common`][Common] 🧑🏻‍🏭 declares
the contract only.

---

## Data Transfer Objects 📦

DTOs are per-service `DTO` modules made of `Struct` and `Enum` rows serialized
with `serde` in `camelCase`. The top-level workspace-edit DTO is
`Configuration/Source/Runtime/DTO.rs`; the family inventory is Maintain's typed
`DeriveDTO::DTO::Manifest` family table
(`Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs`), which names each
family's source and its generated [`Sky`][Sky] 🌌 and [`Mountain`][Mountain] ⛰️
outputs.

| DTO                                                                        | Module                                                                                     | Shape                                                                                                 | Used by                  |
| -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------- | ------------------------ |
| `FileSystem::DTO::Stat::DTOStat`                                           | `Configuration/Source/Workbench/FileSystem/Contract/DTO/Stat.rs`                           | `FileType: u8`, `CreationTime: u64`, `ModificationTime: u64`, `Size: u64`, `Permissions: Option<u32>` | File stat operations     |
| `Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder`           | `Configuration/Source/Services/Project/Workspace/DTO/Folder/WorkspaceFolder.rs`            | `URI: Url` (serialized as a string), `Name: String`, `Index: usize`                                   | Workspace folder lists   |
| `Configuration::DTO`                                                       | `Configuration/Source/Contract/Configuration/DTO.rs`                                       | `Initialization`, `InspectResult`, `Overrides`, `ProviderScope`, `Scope`, `Target`, `Update`          | Configuration operations |
| `Terminal::ShellIntegration::DTO::TerminalShellType::DTOTerminalShellType` | `Configuration/Source/Services/Surface/Terminal/ShellIntegration/DTO/TerminalShellType.rs` | `Unknown`, `Bash`, `Fish`, `PowerShell`, `Zsh`                                                        | Shell integration        |
| `DTO::RuntimeDTO`                                                          | `Configuration/Source/Runtime/DTO.rs`                                                      | `Edits: Vec<(Value, Vec<Value>)>` with wire name `edits`                                              | Workspace edit batches   |

`Configuration/Source/Runtime/Utility.rs` provides `URLSerializationHelper` for
DTO fields that carry a `url::Url` as a string.

---

## Error Model ⚠️

`Error::Common::Enum` is the single error type for every contract. Variants
cover filesystem, configuration, command, language-provider, test,
TreeView/Webview, secret, serialization and catch-all failures.

```rust
pub enum Enum {
    FileSystemIO { Path: PathBuf, Description: String },
    FileSystemNotFound(PathBuf),
    FileSystemPermissionDenied { Path: PathBuf, Reason: String },
    FileSystemFileExists(PathBuf),
    FileSystemNotADirectory(PathBuf),
    FileSystemIsADirectory(PathBuf),
    ConfigurationUpdate { Key: String, Description: String },
    ConfigurationLoad { Description: String },
    InvalidArgument { ArgumentName: String, Reason: String },
    NotImplemented { FeatureName: String },
    StateLockPoisoned { Context: String },
    IPCError { Description: String },
    AccessDenied { Reason: String },
    CommandExecution { CommandIdentifier: String, Reason: String },
    CommandNotFound { Identifier: String },
    FeatureNotAvailable { FeatureName: String },
    ProviderRegistration { ProviderType: String, Reason: String },
    ProviderInvocation { ProviderIdentifier: String, Reason: String },
    TestRunNotFound { RunIdentifier: String },
    TestControllerNotFound { ControllerIdentifier: String },
    TreeViewProviderNotFound { ViewIdentifier: String },
    WebviewNotFound { Handle: String },
    ExternalServiceError { ServiceName: String, Description: String },
    SecretsAccess { Key: String, Reason: String },
    UserInterfaceInteraction { Reason: String },
    SerializationError { Description: String },
    Unknown { Description: String },
}
```

- `FromStandardIOError(IOError, Path, OperationContext)` maps `NotFound`,
  `PermissionDenied` and `AlreadyExists` to their dedicated filesystem variants
  and every other `ErrorKind` to `FileSystemIO`.
- `From<serde_json::Error>` and `From<std::string::FromUtf8Error>` produce
  `SerializationError`; `From<tauri::Error>` produces
  `UserInterfaceInteraction`; `From<url::ParseError>` and `From<uuid::Error>`
  produce `InvalidArgument`.
- `IsNotImplemented()` reports whether the value is the `NotImplemented`
  refusal. That variant names the missing feature and the lane-owned Element
  that must provide the behaviour; [`Common`][Common] 🧑🏻‍🏭 only reports the
  refusal.
- Conversions keep only the formatted message; they do not chain the underlying
  source error.

---

## Transport Layer 🔗

`Configuration/Source/Communication/Transport` declares the transport contract
without a concrete transport implementation. Concrete gRPC, IPC and WASM
strategies live in [`Grove`][Grove] 🌳; the gRPC wire is the [`Vine`][Vine] 🌿
protocol (loopback with a per-session token and optional TLS).

```mermaid
sequenceDiagram
    participant Frontend as Wind TypeScript frontend
    participant DTO as Common DTOs
    participant Transport as Common transport contracts
    participant Backend as Mountain trait implementation

    Frontend->>DTO: typed request object
    DTO->>Transport: serialize over Vine gRPC or Tauri command
    Transport->>Backend: dispatch to the service contract
    Backend-->>Transport: typed result or Error::Common::Enum
    Transport-->>Frontend: deserialized result
```

### Transport Contract 📜

`Transport::Strategy::ContractStrategy` requires:

```rust
#[async_trait]
pub trait Trait: Send + Sync {
    async fn Connect(&mut self) -> Result<(), Error::MessageErrorRow>;
    async fn Disconnect(&mut self) -> Result<(), Error::MessageErrorRow>;
    async fn SendRequest(&mut self, Request: Request::Struct) -> Result<Response::MessageResponseRow, Error::MessageErrorRow>;
    async fn SendNotification(&mut self, Notification: Request::Struct) -> Result<(), Error::MessageErrorRow>;
    fn StreamEvents(&self) -> Result<BoxStream<'static, Response::MessageResponseRow>, Error::MessageErrorRow>;
    fn IsConnected(&self) -> bool;
    fn LatencyMilliseconds(&self) -> u64;
    fn TransportKind(&self) -> Type::TransportMessageEnum;
    fn Configuration(&self) -> &Config::MessageConfiguration;
    fn SupportsStreaming(&self) -> bool;
    fn Capabilities(&self) -> Capabilities::StrategyCapabilities;
    fn Metrics(&self) -> Metrics::StrategyMetricsRow;
}
```

| Module                                | Role                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| ------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Transport::Message`                  | `Request`, `Response`, `Error`, `Config`, `Context` and `Type` values                                                                                                                                                                                                                                                                                                                                                                                                       |
| `Transport::Contract::Retry`          | `Decision::Decide` decides whether a failure may be replayed from the effect kind (`ReadOnly`, `Mutating`, `Unknown`) and commit state (`NotStarted`, `Committed`, `Unknown`); an uncertain mutation is `Unresolved`                                                                                                                                                                                                                                                        |
| `Transport::Contract::CircuitBreaker` | Circuit-breaker state and configuration                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `Transport::Contract::Manifest`       | Typed manifest Container rows (`EntryRow = Container<EntryKind>`, `ChannelRow = Container<ChannelRowKind>`, `Wire`; `Entry`/`Channel` remain row aliases), validation and lookup; [`Maintain`][Maintain] 💪🏻 derives manifest rows from [`Rest`][Rest] ⛱️ facts, [`Common`][Common] 🧑🏻‍🏭 IPC/SkyEvent registries and Domain Route tables, the derived protocol rows in `Target/Knowledge.redb`, and Maintain's ReverseRoutes/HandlerRegistry/EffectClaims/ChannelServer tables |
| `Transport::Selection`                | `Selector`, `Environment` and `Registry`; selection admits candidates before ranking, with a default priority order of `WASM`, then `gRPC` on `wasm32` or `IPC`, then `gRPC` elsewhere                                                                                                                                                                                                                                                                                      |
| `Transport::Time`                     | `Correlation` (UUID correlation ids) and `Timestamp` (`u64` microseconds since the Unix epoch)                                                                                                                                                                                                                                                                                                                                                                              |

`Transport::Manifest` owns the schema and its static checks only; it does not
dispatch, emit, encode or select a transport at run time. The `Wire` vocabulary
is `gRPCNative`, `gRPCWeb`, `TauriIPC`, `TauriChannel`, `TauriEvents`,
`WebSocket`, `ElectronIPC` and `None`, mapped onto `Transport::Type::Enum`.

---

## Telemetry 📡

`Common::Communication::Telemetry` is the shared OTLP emit surface for the Rust
Elements. Emission is development-only and opt-in: `Allowed::OTLP::Fn()` returns
`true` only when the build has `debug_assertions` and both `Capture` and `Emit`
are true. Release builds emit nothing.

| Module                       | Role                                                                                                                                                                                                 |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Telemetry::Configuration`   | Reads `Capture`, `Emit` and `Pipe` from the environment; unset values fall back to `Capture` = `false`, `Emit` = `false` and `Pipe` = `http://127.0.0.1:4318`                                        |
| `Telemetry::Allowed::Cached` | Reads the configuration once per process with `OnceLock`                                                                                                                                             |
| `Telemetry::Allowed::OTLP`   | The OTLP gate: debug build plus `Capture` and `Emit`                                                                                                                                                 |
| `Telemetry::Capture`         | `Event` emits a named span; `Error` emits `land:<tier>:error`; `Session` emits `land:<tier>:session:start` with `pid`, `os` and `arch`                                                               |
| `Telemetry::EmitOTLPSpan`    | Raw OTLP span emission; `Span::Fn` delegates to `Console::Telemetry::Emit::Traces::Span_Gated::Fn`; `Now::Fn` returns wall-clock Unix-epoch nanoseconds                                              |
| `Telemetry::Traceparent`     | W3C `traceparent` build and parse                                                                                                                                                                    |
| `Telemetry::Tier`            | Calling Element identifier: [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, [`Echo`][Echo] 📣, [`Rest`][Rest] ⛱️, [`Grove`][Grove] 🌳, [`Mist`][Mist] 🌫️, [`SideCar`][SideCar] 🚃, [`Common`][Common] 🧑🏻‍🏭 |
| `Telemetry::Initialize`      | Stores the tier once and emits the session-start span; a second call warns and emits nothing                                                                                                         |

| Variable  | `.env.Land.Telemetry`   | Read by [`Common`][Common] 🧑🏻‍🏭              | Effect                                              |
| --------- | ----------------------- | ------------------------------------------ | --------------------------------------------------- |
| `Pipe`    | `http://127.0.0.1:4318` | `Telemetry::Configuration::Load`           | OTLP collector endpoint                             |
| `Emit`    | `false`                 | `Telemetry::Configuration::Load`           | OTLP exporter switch                                |
| `Capture` | `false`                 | `Telemetry::Configuration::Load`           | Master capture switch                               |
| `Trace`   | empty                   | Not read by [`Common`][Common] 🧑🏻‍🏭's loader | Span and element filter for the wider stack         |
| `Record`  | `0`                     | Not read by [`Common`][Common] 🧑🏻‍🏭's loader | Gates [`Mountain`][Mountain] ⛰️'s dev-log file sink |

A set but unrecognised boolean reads as `false`, never as the fallback. Span
timestamps are Unix-epoch nanoseconds; transport timestamps are Unix-epoch
microseconds. The Land overlay `.env.Land.Telemetry` is a development sample;
copy it to a gitignored local file to override.

---

## Service Domain Map 🗺️

```text
Configuration/Source/
+-- Communication/      Telemetry, Transport contracts
+-- Container/          TypeScript service-token container
+-- Contract/           Authentication, Chat, Command, Comments, Configuration,
|                       CustomEditor, Debug, Decoration, Diagnostic, Document,
|                       ExtensionManagement
+-- Domain/             Agent, LifecyclePhase, Probe, Profile, RouteShell, TauriConfig
+-- EffectSmol/         TypeScript Async result primitives
+-- Errors/             TypeScript tagged error factories
+-- PubSub/             TypeScript event bus
+-- Ref/                TypeScript state cell
+-- Result/             TypeScript Ok/Err narrowing helpers
+-- Runtime/            Assembly, Boundary, Build, DTO, Effect, Environment,
|                       Error, Export, Home, Surface, Utility
+-- Services/           Project, Quality, Surface service contracts
+-- Workbench/          FileSystem, IPC, Keybinding, LanguageFeature,
|                       LanguageModel, Localization, Notebook, Output,
|                       Progress, Search, Secret
+-- Communication.rs    namespace router
+-- Container.ts        TypeScript entry
+-- Notice.rs           Container/Notice row aliases over Substrate/Carrier
+-- NoticeSupport.rs    Supporting views, traits, channel route/delivery
+-- Surface.rs + Surface/  Thin Notice<SurfaceKind> domain namespace
+-- Contract.rs         namespace router
+-- Domain.rs           namespace router
+-- EffectSmol.ts       TypeScript entry
+-- Errors.ts           TypeScript entry
+-- Library.rs          crate root
+-- PubSub.ts           TypeScript entry
+-- Ref.ts              TypeScript entry
+-- Result.ts           TypeScript entry
+-- Runtime.rs          namespace router
+-- Services.rs         namespace router
+-- Template.rs         Common's C! lexeme
+-- Workbench.rs        namespace router
```

---

## Related Documentation 📚

- [DeepDive.md][CommonDeep] - component-level details and implementation notes
- [README.md][CommonReadme] - Element index, current shape and source map
- [Mountain][MountainArch] ⛰️ - concrete contract implementations and the
  Echo-backed `ApplicationRunTime`
- [Echo][EchoArch] 📣 - work-stealing scheduler behind
  [`Mountain`][Mountain] ⛰️'s runtime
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
[LandAlgebra]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContainerCarrierAlgebra.md
[CommonDeep]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/DeepDive.md
[CommonReadme]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[MountainArch]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[EchoArch]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[LandRustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[LandBuilding]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
