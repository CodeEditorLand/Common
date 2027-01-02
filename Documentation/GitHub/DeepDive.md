# [`Common`][Common] 🧑🏻‍🏭 Deep Dive

[`Common`][Common] 🧑🏻‍🏭 is the shared contract and primitive Element for
[`Land`][Land] 🏞️. This document goes beyond [Architecture.md][CommonArch] into
the effect pipeline, capability resolution, DTO and error contracts, transport
and telemetry gates, assembly and boundary checks, build defines, policy tables
and the TypeScript companions.

The Rust crate root is `Configuration/Source/Library.rs`; the manifest is
`Cargo.toml`; the build script is `Configuration/Build.rs`.
[`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI;
[`Common`][Common] 🧑🏻‍🏭 keeps `Source/prepublishOnly.sh` and
`Source/RestBinary.source` as its helper scripts.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Canonical Type System](#canonical-type-system)
3. [Design Principles](#design-principles)
4. [Effect System](#effect-system)
5. [Environment and Capability Resolution](#environment-and-capability-resolution)
6. [Error Model](#error-model)
7. [Data Transfer Objects](#data-transfer-objects)
8. [Service Contracts](#service-contracts)
9. [Transport Layer](#transport-layer)
10. [Telemetry](#telemetry)
11. [Assembly, Export and Boundary](#assembly-export-and-boundary)
12. [Build and Bundler Defines](#build-and-bundler-defines)
13. [Domain Policy Tables](#domain-policy-tables)
14. [TypeScript Companions](#typescript-companions)
15. [Tests](#tests)
16. [Development Guidelines](#development-guidelines)
17. [Related Documentation](#related-documentation)

---

## Overview 📋

[`Common`][Common] 🧑🏻‍🏭 gives every Element one vocabulary for services, data,
errors, communication and telemetry. The crate is a library of contracts and
supporting primitives; concrete hosts such as [`Mountain`][Mountain] ⛰️
implement the contracts.

| Area                   | Owner                                                                                                                                                                                                                                          | What it provides                                                                                                                                                                                                                                                                                                                                                                               |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Service contracts      | `Configuration/Source/Contract/`, `Configuration/Source/Workbench/`, `Configuration/Source/Services/`                                                                                                                                          | Async trait contracts, DTO modules and one effect constructor per operation                                                                                                                                                                                                                                                                                                                    |
| Effect and DI          | `Configuration/Source/Runtime/Effect/`, `Configuration/Source/Runtime/Environment/`                                                                                                                                                            | `Effect::Action`, `Effect::RunTime`, `Environment::Requires`, `Environment::Has`, `Environment::Keys`, `Environment::Values`                                                                                                                                                                                                                                                                   |
| Error model            | `Configuration/Source/Runtime/Error.rs`                                                                                                                                                                                                        | `Error::Common::Enum` and its conversions                                                                                                                                                                                                                                                                                                                                                      |
| Transport contracts    | `Configuration/Source/Communication/Transport/`                                                                                                                                                                                                | Strategy, retry, circuit breaker, manifest, selector, correlation and timestamps                                                                                                                                                                                                                                                                                                               |
| Telemetry              | `Configuration/Source/Communication/Telemetry/`                                                                                                                                                                                                | OTLP emit surface and gates                                                                                                                                                                                                                                                                                                                                                                    |
| Shared policy tables   | `Configuration/Source/Domain/`                                                                                                                                                                                                                 | Agent, probe, profile, route-shell, lifecycle and Tauri-config policy                                                                                                                                                                                                                                                                                                                          |
| Build, assembly, gates | `Configuration/Source/Runtime/`                                                                                                                                                                                                                | Assembly, Export, Boundary, Build, Surface, Home, Utility and the top-level DTO                                                                                                                                                                                                                                                                                                                |
| TypeScript companions  | `Configuration/Source/*.ts`, `Configuration/Source/Container/`, `Configuration/Source/EffectSmol/`, `Configuration/Source/Errors/`, `Configuration/Source/PubSub/`, `Configuration/Source/Ref/`, `Configuration/Source/Result/`, `TypeScript/` | Dependency-free runtime helpers and Workers crypto/access helpers                                                                                                                                                                                                                                                                                                                              |
| Canonical type system  | `Configuration/Source/Notice.rs`, `Configuration/Source/NoticeSupport.rs`, `Configuration/Source/Surface.rs` + `Surface/`, `Substrate/Carrier/Source/Ontology.rs` + `Ontology/`                                                                | `Container<Subject: Kind>` = `Notice<Subject: Kind>` over `Substrate/Carrier`; `Row`/`Item`, `Link<R>`/`Edge<R>`, `Facet`/`Facets`, `Channel`, `Placeholder`, Container measurement types, `Define_Notice_Kind!`, Surface domain views and the Canonical Type Ontology layer (`TypeDescriptor`/`TypeRegistry`/`TypeGraph`/`TypeRelation`/`TypeFamily`/`TypeRole`/`Capability`/`UniversalType`) |

---

## Canonical Type System 📐

`Configuration/Source/Notice.rs` and `Configuration/Source/NoticeSupport.rs`
re-export the domain-neutral `Substrate/Carrier` crate (`pub use Carrier::*;`)
and add Common domain subjects and aliases. `Container<Subject: Kind>` is the
universal row with 18 typed slot generics (`NoticeID`, `Body`, `Status`,
`Authority`, `Rule`, `Origin`, `Measure`, `Context`, `Link`, `Ability`, `View`,
`Store`, `Layout`, `Wire`, `Shape`, `Channel`, `Facets`);
`Notice<Subject: Kind>` is its alias/Item role;
`Row<Subject> = Item<Subject> = Container<Subject>`; `Kind` binds the typed
slots and body validator. `Link<R>` = `Container<RelationSubject<R>>` with
`Edge<R> = Link<R>`, closed `RelationKind::Enum`/`Relation` markers and
`RelationRow::Struct`; `Facet` = `Container<FacetKind>` with typed `Facets`;
`Channel`/ `NoticeChannelRoute`/`NoticeChannelDelivery`;
`Placeholder<Container = ContainerRef, Notice = EntityID>` typed holes;
Container measurement types (`ContainerUnit`/`C`, `ContainerCount`,
`ContainerWeight`, `ContainerRatio`, `ContainerDimension::Enum`,
`ContainerQuantity<Dimension>`, `ContainerRange`, `ContainerDelta`,
`ContainerRate`, `ContainerScore`, `ContainerMeasure`,
`ContainerSample`/`Series`/`Histogram`/`Distribution`); and
`Define_Notice_Kind!` for Common domain subjects (`SurfaceKind`,
`TypeShapeKind`, `GapKind`, `ProcessKind`, `KnowledgeKind`, `EffectKind`, and
the other subjects).

`Surface` is a thin domain namespace over `Notice<SurfaceKind>`
(`Container<SurfaceKind>`), not a parallel root. Its domain views are `Kind`,
`Pattern`, `State`, `Validate` (with `Conform`), `Measurement`, `Descriptor`,
`TypeShape` (`TypeShape.rs` + `TypeShape/Description.rs` + `TypeShape/Fact.rs`,
`DescriptionCatalog`, `ShapeFactCatalog`, `TypeShape` alias =
`Common::Notice::TypeShape`), `Gap` (with `Gap/Graph.rs`), `Report`, `Project`,
`Operation`, `Process`, `Knowledge`, `Effect`, `Facet`, `Channel` and `Mapping`;
`Surface::Path`/`Identity` stay as the runtime surface identity grammar. The old
`Surface::Graph`/`Schema`/`Closure` and `SurfaceTaxonomy` copies,
`FacetDescriptor`, `NoticeCompat`/`NoticeEdge`/`NoticeNode`/`NoticeGap`, the
`Schema` trait/`Instance`/`Catalog`/`Knowledge`/`Buffer` duplicates and the
`Schema_Instance*`/`Role_Specialization*`/`Schema_Node*` macros are deleted.
`Common::Services::Surface` is the interface-facing service-contract module, not
the framework; the transport policy enum
`Common::Communication::Transport::Policy::Carrier` is renamed
`TransportCarrier`.

The Canonical Type Ontology metadata layer lives at
`Substrate/Carrier/Source/Ontology.rs` +
`Source/Ontology/{Identity, Classification,Capabilities,Descriptor,Relations,Instances,Registry, UniversalType,Validation}.rs`,
exposed as `Carrier::Ontology`, `Carrier::*` and
`Common::Ontology`/`Common::Notice::*`. Public names: `TypeID` (alias
`NoticeID`), `FamilyID`, `TypeName`, `TypeFamily::Enum`, `TypeCategory::Enum`,
`MetaType::Enum`, `TypeRole::Enum`, `Capability::SchemeCapabilityEnum` (closed
with `ALL`/`As_Str`/`From_Str`), `TypeDescriptor` =
`Container<TypeDescriptorKind>`, `TypeDescriptorKind`,
`TypeDescriptorRow::Struct`, `TypeField`/`SlotDescriptor`/`Slot::Enum`,
`TypeRelation` markers re-exported with `TypeRelation::Enum` =
`RelationKind::Enum`, `TypeLink<R>` = `Link<R>`, `RelationRow`,
`TypeRegistry`/`TypeRegistryKind`/`TypeRegistryRow`,
`TypeGraph`/`TypeGraphKind`/`TypeGraphRow`, `TypeSchema` = `Kind`,
`SchemaFields`, `TypeInstance`/`TypeID`,
`UniversalType`/`UniversalTypeKind`/`UniversalTypeRow`,
`CapabilityProfile::Struct`, and validation functions
`Validate_Descriptor_Body`, `Validate_Descriptor`, `Validate_Registry_Body`,
`Validate_Graph_Body`, `Validate_UniversalType_Body`, `Validate_Relation_Row`,
`Validate_Field`, `Validate_Slot`, `Validate_Classification`, `Is_Acyclic`, plus
`Container_Profile`/
`Notice_Profile`/`Container_Roles`/`Notice_Roles`/`Container_Capabilities`/
`Notice_Capabilities`. The migration owner lives at
`Substrate/Carrier/Source/Ontology/Migration.rs` + `Migration/**`
(`MigrationStatus::Enum`, `CompatibilityRequirement::Enum`; curated rows keyed
by stable `TypeID`, derived `Inventory::Snapshot` rows from
`Maintain.SourceInventory`). See [Container / Carrier Algebra][LandAlgebra].

---

## Design Principles 🏛️

| Principle                    | Description                                                                                                                   | Key Components                                                                                                               |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| **Pure Abstraction**         | Every capability is an abstract `async trait`; no concrete host implementation lives in the crate.                            | `Configuration/Source/Workbench/FileSystem/Contract/Reader.rs`, `Configuration/Source/Services/Surface/Terminal/Provider.rs` |
| **Declarative Effects**      | An operation is an `Effect::Action::EffectActionRow` value; description and execution are separate.                           | `Configuration/Source/Runtime/Effect/`                                                                                       |
| **Trait-Based DI**           | Capabilities are injected through `Environment::Requires::EnvironmentRequires`; a missing capability is a compile-time error. | `Configuration/Source/Runtime/Environment/`                                                                                  |
| **Universal Error Handling** | One `Error::Common::Enum` covers every service domain, with conversions from I/O, JSON, URL, UUID and Tauri errors.           | `Configuration/Source/Runtime/Error.rs`                                                                                      |
| **Contract-First Design**    | DTOs, traits and error variants are defined before implementations.                                                           | `Configuration/Source/Runtime/DTO.rs`, Maintain's typed `DeriveDTO::DTO::Manifest` family table                              |
| **No Element Dependencies**  | The manifest depends on Substrate crates and external crates only; no Element crate is a dependency.                          | `Cargo.toml`                                                                                                                 |
| **Single Define Table**      | Bundler defines live in one Rust table and are mirrored to [`Wind`][Wind] 🍃 so bundlers cannot drift.                        | `Configuration/Source/Runtime/Build/`                                                                                        |
| **Purity**                   | No gRPC server, network transport implementation or Tauri application logic; `tauri` supplies only the error conversion.      | `Cargo.toml`, `Configuration/Source/Runtime/Error.rs`                                                                        |
| **Boundary Gate**            | The product-plane boundary gate refuses forbidden tokens, forbidden dependencies, local ledgers and facades.                  | `Configuration/Source/Runtime/Boundary.rs`                                                                                   |
| **Canonical Row Algebra**    | Every concept is a typed Container/Notice row over the shared Carrier core; aliases and projections derive from one schema.   | `Configuration/Source/Notice.rs`, `Configuration/Source/NoticeSupport.rs`, `Substrate/Carrier/Source/Ontology.rs`            |

---

## Effect System ⚙️

### The `Action::EffectActionRow` Value 🧱

`Effect::Action::EffectActionRow<TCapability, TError, TOutput>` holds an
`Arc`-shared closure. The closure receives the capability and returns a pinned,
send-safe future:

```rust
pub struct Struct<TCapability, TError, TOutput> {
    pub Function: Arc<
        dyn Fn(
                TCapability,
            ) -> Pin<Box<dyn Future<Output = Result<TOutput, TError>> + Send>>
            + Send
            + Sync,
    >,
}
```

`New` wraps the closure; `Apply` runs it with a capability and requires
`TCapability: Clone`; `Map` wraps the successful output; `Clone` clones only the
`Arc` pointer. The surface has no separate `and_then`, `zip` or `fallback`
combinators.

### Replayable and One-Shot Actions 🔁

`Effect::Action::Once::ActionOnce` stores a boxed `FnOnce` in an `Option`. `New`
takes a `FnOnce`, `Execute` takes the function out and consumes `self`, and the
type is not `Clone`. A one-shot action therefore moves its captured arguments
instead of cloning them on every run, and cannot execute a second time. Neither
form makes an operation idempotent; replay safety belongs to
`Transport::Retry::Decision`.

### Effect Constructors 🏗️

Each operation has a constructor that builds the action. The read-file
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

A constructor that parses input before invoking the capability is
`Configuration::Get::Fn`:

```rust
pub fn Fn(
    Section: Option<String>,
    OverridesValue: Value,
) -> Action::EffectActionRow<Arc<dyn Provider::IPCProviderTrait>, Common::Enum, Value> {
    Action::EffectActionRow::New(Arc::new(move |Capability: Arc<dyn Provider::IPCProviderTrait>| {
        let SectionClone = Section.clone();
        let OverridesValueClone = OverridesValue.clone();
        Box::pin(async move {
            let Overrides: Overrides::DTOOverrides = serde_json::from_value(OverridesValueClone)
                .map_err(|Error| Common::Enum::InvalidArgument {
                    ArgumentName: "OverridesValue".to_string(),
                    Reason: format!("Failed to parse Overrides::DTOOverrides: {}", Error),
                })?;

            Capability.GetConfigurationValue(SectionClone, Overrides).await
        })
    }))
}
```

The overrides are parsed before the provider is called; an unparsable value
returns `InvalidArgument` without touching the capability.

### Execution Path ▶️

```mermaid
sequenceDiagram
    participant Caller
    participant Action as Effect::Action::EffectActionRow
    participant Runtime as Effect::RunTime::EffectRunTime
    participant Env as Environment::Requires
    participant Capability as Arc<dyn Capability>

    Caller->>Action: build effect (constructor)
    Caller->>Runtime: Effect::Execute::Fn(RunTime, Effect)
    Runtime->>Env: Require()
    Env-->>Runtime: Arc<Capability>
    Runtime->>Action: Apply(Capability)
    Action-->>Runtime: Result<TOutput, TError>
    Runtime-->>Caller: Result<TOutput, TError>
```

`Effect::Execute::Fn` delegates to `RunTime::EffectRunTime::Run` and requires
`TRunTime::EnvironmentType: Requires::EnvironmentRequires<TCapabilityProvider>`
and `TError: From<Common::Enum>`. [`Mountain`][Mountain] ⛰️'s
`ApplicationRunTime` implements the trait: off an [`Echo`][Echo] 📣 worker it
submits the effect at `Priority::Normal` and awaits a oneshot reply; when
`Echo::Scheduler::InWorker::Fn()` is true it applies the effect inline to avoid
stalling a bounded pool.

### Cost Model ⚖️

- `Clone` on an action clones one `Arc`.
- Each constructor call boxes one future with `Box::pin`.
- `Apply` awaits the stored closure; `Map` wraps the output in another action.
- `Once::ActionOnce` stores one boxed `FnOnce` and consumes it on `Execute`.
- The action itself has no retry, timeout or cancellation policy; those belong
  to the caller or to `Transport::Retry`.

No benchmark figures are asserted by this Element.

---

## Environment and Capability Resolution 🌐

The environment namespace is four small contracts:

```rust
// Marker: any application environment.
pub trait Trait: Send + Sync + 'static {}

// Access: a runtime holds an environment.
pub trait Trait {
    type EnvironmentType: Environment::RuntimeEnvironment;
    fn GetEnvironment(&self) -> Arc<Self::EnvironmentType>;
}

// Capability: an environment provides a shared capability.
pub trait Trait<Capability: ?Sized>: Environment::RuntimeEnvironment {
    fn Require(&self) -> Arc<Capability>;
    fn Require_FromArc(this: &Arc<Self>) -> Arc<Capability> {
        (**this).Require()
    }
}
```

- `Environment::RuntimeEnvironment` is an empty marker with a blanket
  implementation for `Arc<TEnvironment>`.
- `Environment::Has::EnvironmentHas` exposes the environment a runtime holds; a
  blanket implementation delegates for `Arc<T>`.
- `Environment::Requires::EnvironmentRequires<Capability>` returns
  `Arc<Capability>` and is infallible. `Require_FromArc` defaults to `Require`
  on the inner value; an environment always held as `Arc<Self>` overrides it to
  clone the handle.
- `Environment::Keys` owns the environment-key vocabulary: `Caller`, `Shell`,
  `Build` and `PlistSkip`, each a `&[&str]` const slice.
- `Environment::Values` is the `env` namespace contract: machine and session
  identity, app metadata, clipboard, shell, telemetry state, remote name, UI
  kind, log level and external URI operations. The `OnDidChange*` subscriptions
  default to `Common::Enum::NotImplemented`.

```mermaid
graph TB
    subgraph Resolution["Capability resolution"]
        EFFECT["Effect::Action::EffectActionRow<C, E, T>"]
        RUNTIME["Effect::RunTime::EffectRunTime"]
        ENV["Environment::Requires::EnvironmentRequires<C>"]
        CAP["Arc<C>"]
        APPLY["Action::EffectActionRow::Apply"]

        EFFECT --> RUNTIME
        RUNTIME --> ENV
        ENV --> CAP
        CAP --> APPLY
        APPLY --> RESULT["Result<T, E>"]
    end
```

[`Mountain`][Mountain] ⛰️ implements the contracts with concrete providers (for
example a `tokio`-backed `FileSystem::Reader::ContractReader`).
[`Common`][Common] 🧑🏻‍🏭 declares the contracts and the bounds; it does not resolve
a capability at run time.

---

## Error Model 🚨

`Error::Common::Enum` is the single shared error type. Its categories are:

| Category           | Variants                                                                                                                                        |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| Filesystem         | `FileSystemIO`, `FileSystemNotFound`, `FileSystemPermissionDenied`, `FileSystemFileExists`, `FileSystemNotADirectory`, `FileSystemIsADirectory` |
| Configuration      | `ConfigurationUpdate`, `ConfigurationLoad`                                                                                                      |
| General            | `InvalidArgument`, `NotImplemented`, `StateLockPoisoned`, `IPCError`, `AccessDenied`, `FeatureNotAvailable`                                     |
| Command            | `CommandExecution`, `CommandNotFound`                                                                                                           |
| Language providers | `ProviderRegistration`, `ProviderInvocation`                                                                                                    |
| Tests              | `TestRunNotFound`, `TestControllerNotFound`                                                                                                     |
| TreeView / Webview | `TreeViewProviderNotFound`, `WebviewNotFound`                                                                                                   |
| Other              | `ExternalServiceError`, `SecretsAccess`, `UserInterfaceInteraction`, `SerializationError`, `Unknown`                                            |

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
- Conversions keep only the formatted message (`to_string()`); they do not chain
  the underlying source error.

```mermaid
graph TB
    subgraph Errors["Error::Common::Enum"]
        IO["std::io::Error"] -->|"FromStandardIOError"| FS["Filesystem variants"]
        JSON["serde_json::Error"] -->|"From"| SER["SerializationError"]
        UTF8["FromUtf8Error"] -->|"From"| SER
        TAURI["tauri::Error"] -->|"From"| UI["UserInterfaceInteraction"]
        URL["url::ParseError"] -->|"From"| INV["InvalidArgument"]
        UUID["uuid::Error"] -->|"From"| INV
    end
```

The error type derives `Error`, `Debug`, `Clone`, `Serialize` and `Deserialize`.

---

## Data Transfer Objects 📦

DTOs are per-service modules of `Struct` and `Enum` rows. They use `serde` with
`rename_all = "camelCase"` on the wire. The top-level workspace-edit DTO is:

```rust
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
    /// `[ [uri_dto, [text_edit_dto, ...]], ... ]`
    pub Edits: Vec<(Value, Vec<Value>)>,
}
```

| DTO                                                                        | Shape                                                                                                 | Notes                                                                                                                                                           |
| -------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `FileSystem::DTO::Stat::DTOStat`                                           | `FileType: u8`, `CreationTime: u64`, `ModificationTime: u64`, `Size: u64`, `Permissions: Option<u32>` | `Stat::Mapping::Field` records each field's native counterpart, unit and `Loss`; `Mapping::Obligations` states consumer obligations as data, not runtime checks |
| `Workspace::DTO::Folder::WorkspaceFolder::FolderWorkspaceFolder`           | `URI: Url`, `Name: String`, `Index: usize`                                                            | `URI` uses `URLSerializationHelper`                                                                                                                             |
| `Configuration::DTO`                                                       | `Initialization`, `InspectResult`, `Overrides`, `ProviderScope`, `Scope`, `Target`, `Update`          | Configuration operations                                                                                                                                        |
| `Terminal::ShellIntegration::DTO::TerminalShellType::DTOTerminalShellType` | `Unknown`, `Bash`, `Fish`, `PowerShell`, `Zsh`                                                        | `#[repr(u8)]`                                                                                                                                                   |

Maintain's typed `DeriveDTO::DTO::Manifest` family table
(`Element/Maintain/DeriveDTO/Source/DTO/Manifest/Family.rs`) is the DTO family
inventory. Each family names its source module and its generated outputs for
[`Sky`][Sky] 🌌 and [`Mountain`][Mountain] ⛰️.

```mermaid
graph LR
    SRC["Contract / Workbench / Services DTO.rs"] --> INVENTORY["DeriveDTO::DTO::Manifest::Family"]
    INVENTORY --> SKY["Sky generated DTO .d.ts"]
    INVENTORY --> MOUNTAIN["Mountain generated DTO .rs"]
    INVENTORY --> CONSUMERS["Other Element consumers"]
```

`Configuration/Source/Runtime/Utility.rs` provides
`URLSerializationHelper::serialize` and `URLSerializationHelper::deserialize`
for DTO fields that carry a `url::Url`.

---

## Service Contracts 🔧

Each service module is a router that declares its children and re-exports them;
each child owns one trait, one DTO module or one effect constructor. For
example, `Configuration/Source/Workbench/FileSystem.rs` declares `Contract`,
`Read` and `Write`, and re-exports `Reader`, `Writer`, `Watcher`, `Provider`,
`DTO`, `ReadDirectory`, `ReadFile`, `StatFile`, `Copy`, `CreateDirectory`,
`CreateFile`, `Delete`, `Rename`, `WriteFileBytes` and `WriteFileString`.

The filesystem read and write contracts are separate so a read-only consumer
depends on read capability alone:

```rust
#[async_trait]
pub trait Trait: Environment::RuntimeEnvironment + Send + Sync {
    async fn ReadFile(&self, Path: &PathBuf) -> Result<Vec<u8>, Common::Enum>;
    async fn StatFile(&self, Path: &PathBuf) -> Result<Stat::DTOStat, Common::Enum>;
    async fn ReadDirectory(&self, Path: &PathBuf) -> Result<Vec<(String, Type::ContractDTOEnum)>, Common::Enum>;
}
```

Contract modules follow the same shape: a trait says what happens, DTOs carry
the wire shapes, and one effect constructor per operation builds the action. The
three namespaces are:

| Namespace   | Modules                                                                                                                                                                                                               |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Contract`  | `Authentication`, `Chat`, `Command`, `Comments`, `Configuration`, `CustomEditor`, `Debug`, `Decoration`, `Diagnostic`, `Document`, `ExtensionManagement`                                                              |
| `Workbench` | `FileSystem`, `IPC`, `Keybinding`, `LanguageFeature`, `LanguageModel`, `Localization`, `Notebook`, `Output`, `Progress`, `Search`, `Secret`                                                                           |
| `Services`  | `Project` (`SourceControlManagement`, `Storage`, `Synchronization`, `Tasks`, `Workspace`), `Quality` (`Testing`), `Surface` (`StatusBar`, `Terminal`, `TreeView`, `URIHandler`, `UserInterface`, `Webview`, `Window`) |

`Configuration/Source/Contract.rs` splits its modules into the `Service` and
`Editor` category routers; `Configuration/Source/Services.rs` splits its modules
into `Project`, `Quality` and `Surface`. Both keep the original
`Contract::<Child>` and `Services::<Child>` paths valid through re-exports.

---

## Transport Layer 🔗

`Configuration/Source/Communication/Transport` is contract-only.
`Transport::Strategy::ContractStrategy` requires `Connect`, `Disconnect`,
`SendRequest`, `SendNotification`, `StreamEvents`, `IsConnected`,
`LatencyMilliseconds`, `TransportKind`, `Configuration`, `SupportsStreaming`,
`Capabilities` and `Metrics`. Every fallible operation returns
`Error::MessageErrorRow` rather than a fabricated empty result.

| Contract                       | Behaviour                                                                                                                                                                                                                                                                                                                                                                              |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Transport::Retry::Decision`   | `DoNotRetry` when the failure is not retryable; otherwise `ReadOnly` retries, `Mutating` retries only when `Commit` is `NotStarted`, `Committed` returns `DoNotRetry`, `Unknown` returns `Unresolved`, and an unknown effect is `Unresolved`                                                                                                                                           |
| `Transport::CircuitBreaker`    | Circuit-breaker state and configuration                                                                                                                                                                                                                                                                                                                                                |
| `Transport::Manifest`          | Typed Container rows `EntryRow`/`ChannelRow` (Body `EntryBody`/`ChannelBody`, `NoticeID` + `Body.*`; `Entry`/`Channel` remain row aliases) for entries and channels; `Wire` names `gRPCNative`, `gRPCWeb`, `TauriIPC`, `TauriChannel`, `TauriEvents`, `WebSocket`, `ElectronIPC` and `None`; `Lookup::Catalog::New` validates rows and refuses duplicate ids or unresolved channel ids |
| `Transport::Selector`          | Admits each candidate through `Admission::Decide` before scoring; default priority order is `WASM`, then `gRPC` on `wasm32` or `IPC`, then `gRPC` elsewhere; refuses with `NotFound` when no candidate is eligible                                                                                                                                                                     |
| `Transport::Time::Timestamp`   | `Type = u64`, microseconds since the Unix epoch; `System::TimestampSystem::Now` returns `0` on a pre-epoch clock error                                                                                                                                                                                                                                                                 |
| `Transport::Time::Correlation` | UUID correlation ids                                                                                                                                                                                                                                                                                                                                                                   |

[`Maintain`][Maintain] 💪🏻 derives manifest rows from [`Rest`][Rest] ⛱️ facts,
[`Common`][Common] 🧑🏻‍🏭 IPC/SkyEvent registries and Domain Route tables, the
derived protocol rows in `Target/Knowledge.redb`, and Maintain's ReverseRoutes,
HandlerRegistry, EffectClaims and ChannelServer tables, and emits the tables;
the manifest module owns the schema and static checks only. Concrete gRPC, IPC
and WASM strategies live in [`Grove`][Grove] 🌳; the gRPC wire is the
[`Vine`][Vine] 🌿 protocol (loopback with a per-session token and optional TLS).

```mermaid
graph LR
    WIND["Wind TypeScript frontend"] --> DTO["Common DTOs"]
    DTO --> TRANSPORT["Transport contracts"]
    TRANSPORT --> gRPC["Vine gRPC"]
    TRANSPORT --> TAURI["Tauri command"]
    gRPC --> MOUNTAIN["Mountain contract implementations"]
    TAURI --> MOUNTAIN
    MOUNTAIN --> RESULT["Typed result or Error::Common::Enum"]
```

---

## Telemetry 📡

Telemetry is OTLP-only and development opt-in. `Allowed::OTLP::Fn()` returns
`true` only when `cfg!(debug_assertions)` is true and both `Capture` and `Emit`
are true; release builds emit nothing.

The authored schema in `Communication/Telemetry/Schema.rs` owns the closed event
table. Wire event ids, OTel names and 1DS names are frozen external identifiers
preserved verbatim (`lifecycle:config:initialize`, `mountain:exthost:request`);
generated Rust/TS variant names use canonical full words
(`LifecycleConfigurationInitialize`, `MountainExtensionHostRequest`).

```mermaid
graph LR
    ENV["Capture / Emit / Pipe"] --> CFG["Telemetry::Configuration"]
    CFG --> CACHED["Allowed::Cached<br/>OnceLock"]
    CACHED --> GATE["Allowed::OTLP<br/>debug_assertions && Capture && Emit"]
    GATE --> EVENT["Capture::Event / Error / Session"]
    EVENT --> SPAN["EmitOTLPSpan::Span"]
    SPAN --> CONSOLE["Console::Telemetry::Emit::Traces::Span_Gated"]
    CONSOLE --> OTLP["OTLP HTTP collector"]
```

| Module                        | Behaviour                                                                                                                                                                                                                                                                                                                    |
| ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Telemetry::Configuration`    | `Load::Fn` reads `Capture`, `Emit` and `Pipe`; unset values fall back to `Capture` = `false`, `Emit` = `false` and `Pipe` = `http://127.0.0.1:4318`                                                                                                                                                                          |
| `Telemetry::Allowed::Cached`  | Reads the configuration once per process with `OnceLock`; a later environment change is ignored                                                                                                                                                                                                                              |
| `Telemetry::Allowed::OTLP`    | `true` only in a debug build with `Capture && Emit`                                                                                                                                                                                                                                                                          |
| `Telemetry::Capture::Event`   | Emits a named span with string-valued attributes; a zero-duration span when start and end are read back-to-back; fire-and-forget                                                                                                                                                                                             |
| `Telemetry::Capture::Error`   | Emits `land:<tier>:error` with `error_tag` and `error_message`; falls back to tier `common`                                                                                                                                                                                                                                  |
| `Telemetry::Capture::Session` | Emits `land:<tier>:session:start` with `pid`, `os` and `arch`; `Initialize` calls it once per process                                                                                                                                                                                                                        |
| `Telemetry::EmitOTLPSpan`     | `Span::Fn` delegates to `Console::Telemetry::Emit::Traces::Span_Gated::Fn`; `Now::Fn` returns wall-clock Unix-epoch nanoseconds; the in-crate `Payload` builder uses `service.name` `land-editor-<Tier>`, `service.version` from `CARGO_PKG_VERSION` and `land.tier` (emission itself goes through Console's gated exporter) |
| `Telemetry::Traceparent`      | Builds and parses W3C `traceparent`; rejects uppercase or all-zero identifiers                                                                                                                                                                                                                                               |
| `Telemetry::Tier`             | [`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, [`Echo`][Echo] 📣, [`Rest`][Rest] ⛱️, [`Grove`][Grove] 🌳, [`Mist`][Mist] 🌫️, [`SideCar`][SideCar] 🚃, [`Common`][Common] 🧑🏻‍🏭; `AsStr` returns the lowercase wire string                                                                                                          |
| `Telemetry::Initialize`       | Stores the tier once and emits the session-start span; a second call warns and emits nothing                                                                                                                                                                                                                                 |

| Variable  | `.env.Land.Telemetry`   | Read by [`Common`][Common] 🧑🏻‍🏭              | Effect                                              |
| --------- | ----------------------- | ------------------------------------------ | --------------------------------------------------- |
| `Pipe`    | `http://127.0.0.1:4318` | `Telemetry::Configuration::Load`           | OTLP collector endpoint                             |
| `Emit`    | `false`                 | `Telemetry::Configuration::Load`           | OTLP exporter switch                                |
| `Capture` | `false`                 | `Telemetry::Configuration::Load`           | Master capture switch                               |
| `Trace`   | empty                   | Not read by [`Common`][Common] 🧑🏻‍🏭's loader | Span and element filter for the wider stack         |
| `Record`  | `0`                     | Not read by [`Common`][Common] 🧑🏻‍🏭's loader | Gates [`Mountain`][Mountain] ⛰️'s dev-log file sink |

A set but unrecognised boolean reads as `false`, never as the fallback. Span
timestamps are Unix-epoch nanoseconds; transport timestamps are Unix-epoch
microseconds. `Span::Fn` passes no error to the exporter, so the span status is
`Unset`.

---

## Assembly, Export and Boundary 🏗️

`Configuration/Source/Runtime/Assembly.rs` declares the [`Common`][Common] 🧑🏻‍🏭
assembly through `Compositional::Element_Assembly!`: twelve materials,
`Requires: ["clock"]` and `Provides: ["contracts"]`.

| Material              | Division                  | Operation | Input → Output     |
| --------------------- | ------------------------- | --------- | ------------------ |
| `Document`            | Notation                  | Encode    | document → text    |
| `Workspace`           | Archive                   | Index     | root → workspace   |
| `FileSystem`          | Archive                   | Store     | path → entry       |
| `Command`             | [`Exchange`][Exchange] 🔁 | Deliver   | request → response |
| `ExtensionManagement` | Formation                 | Bind      | parts → extension  |
| `Terminal`            | Motion                    | Invoke    | command → process  |
| `Webview`             | Interaction               | Render    | view → frame       |
| `IPC`                 | [`Exchange`][Exchange] 🔁 | Route     | message → channel  |
| `Diagnostic`          | Evidence                  | Explain   | source → report    |
| `Telemetry`           | Evidence                  | Measure   | sample → series    |
| `Keybinding`          | Formation                 | Bind      | key → command      |
| `Surface`             | Formation                 | Bind      | identity → path    |

`Configuration/Source/Runtime/Export.rs` declares [`Common`][Common] 🧑🏻‍🏭's custom
export dialect `common.contract@0.1|contract,dto` and the `contract` and `dto`
payload contracts. [`Exchange`][Exchange] 🔁 scans these constants from source;
they are declarations, not a runtime registry.

`Configuration/Source/Runtime/Boundary.rs` is the product-plane boundary gate
shared by every product Element:

- Forbidden tokens:

    ```text
    Keys.json
    Keys.rs
    Research/
    Policy.json
    Schema.json
    Dictionary.json
    Protocol.json
    Shortcuts.json
    ```

- Forbidden dependencies are [`Water`][Water] 💧 (the retired research archive
  excluded from the workspace) and `Schema`, `Policy`, `Extension`, `Harness`,
  `Oracle`, `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`, `Script`,
  `Compile`, `Keys`, `Research` and `Driver`; `Compile` is Maintain's build-time
  proc macro (`Element/Maintain/Compile`), which product Elements never depend
  on directly.
- `Report::Fn(Root)` scans `Configuration/Source` and `Configuration/Build.rs`
  for forbidden references, forbidden files, forbidden dependencies, local
  classification ledgers and `pub use` facades, and requires `README.md` to
  declare the Product plane.
- `Check::Fn(Root)` is the hard gate;
  `Check::Named::Fn(Root, Name, Silent_Scan)` refuses as
  `<Name>_boundary refused: <detail>`.
- `Scan::Scan_Text::Fn` strips line comments outside string and char literals;
  the gate scans text, not a Rust AST.
- The token exception allows [`Rest`][Rest] ⛱️'s schema writer to write the
  schema artifact; every other forbidden-token reference stays forbidden, and
  product gates read the [`Maintain`][Maintain] 💪🏻-owned generated tables.

`Configuration/Source/Runtime/Surface.rs` owns the surface identity grammar (the
`VSCodeAPI`, `ExtHostRPC`, `MainThreadRPC`, `Node`, `VSCode` and `Other` forms)
and the tree path roots and builders. `Configuration/Source/Runtime/Home.rs`
exposes `Root` and `Source` compile-time paths;
`Configuration/Source/Runtime/Utility.rs` provides `URLSerializationHelper`;
`Configuration/Source/Template.rs` defines the `C!` lexeme used for string-keyed
metadata maps and the `InvalidArgument` refusal.

---

## Build and Bundler Defines 📦

- `Configuration/Build.rs` calls `Identity::Emit::Standard::Fn()` to emit the
  package version and build identity directives.
- `Source/prepublishOnly.sh` resolves the [`Rest`][Rest] ⛱️ binary through
  `Source/RestBinary.source` and runs [`Rest`][Rest] ⛱️'s `Compile` verb over
  `Configuration/Source` into `Target`.
- [`Maintain`][Maintain] 💪🏻 owns the build, update and format CLI. Builds are
  single-Variant through `Maintain Build --Variant <name>` or
  `Maintain Build --Profile <name>`.
- `Configuration/Source/Runtime/Build/` owns the bundler define vocabulary:
  `Build::Define::Table` is the shared define table mirrored to
  [`Wind`][Wind] 🍃's configuration defines file; `Maintain Codegen Sync` writes
  the TypeScript mirror and its `ResolveDefines` function.
- `Build::Dev` is the Rust provider for the dev-only defines (`__DEV__`,
  `__TRACK_DISPOSABLES__`); `Build::Increment` provides `__INCREMENT__`.
- The shared define-table behavior tests assert the Rust table and the
  [`Wind`][Wind] 🍃 TypeScript mirror agree bidirectionally without pinning a
  row count.

---

## Domain Policy Tables 🗂️

`Configuration/Source/Domain/` owns policy decisions shared by several Elements.
Each module is a table or record shape; consumers read the table instead of
re-listing paths or names.

| Module                | Owner                                                                                         | Consumer                                                                         |
| --------------------- | --------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `Agent::Directory`    | Agent and prompt directories VS Code probes; rows are switchable with an environment variable | [`Mountain`][Mountain] ⛰️ `AppLifecycle` and `IPC::DevLog::IsBenignEnoent`       |
| `Probe::Noise`        | Benign probe substrings, default ignore patterns, OS info and scratch paths                   | [`Air`][Air] 🪁 watcher/scanner and [`Mountain`][Mountain] ⛰️ dev-log probes     |
| `Probe::Paths`        | Home-relative roots, bundle segments, tool state and tool install roots                       | [`Mountain`][Mountain] ⛰️ `NodeResolver` and path security                       |
| `Probe::Extensions`   | Extension scan policy, gallery and VSIX layout                                                | Extension scanner                                                                |
| `Probe::Environment`  | Debug-server, diagnostics and terminal environment policy                                     | Terminal handlers and debug server                                               |
| `Profile::Layout`     | User-data directories and default files under the app-data root                               | [`Mountain`][Mountain] ⛰️ `Binary::Main::AppLifecycle`                           |
| `RouteShell::Row`     | [`Sky`][Sky] 🌌 shell variants mapped onto [`Wind`][Wind] 🍃's route catalog                  | [`Rest`][Rest] ⛱️ `Fact::RouteShell` and the generated route-shell table         |
| `LifecyclePhase::Row` | VS Code lifecycle phases reflected as rows                                                    | [`Rest`][Rest] ⛱️ `Fact::LifecyclePhase` and the generated lifecycle-phase table |
| `TauriConfig::Row`    | [`Mountain`][Mountain] ⛰️'s Tauri configuration entries reflected as key rows                 | [`Rest`][Rest] ⛱️ `Fact::TauriConfig` and the generated Tauri-config table       |

---

## TypeScript Companions 🧩

The TypeScript entries beside the Rust source are dependency-free runtime
helpers. They are TypeScript modules, not Rust types, and `EffectSmol` is not
the Effect-TS library; neither [`Wind`][Wind] 🍃 nor [`Cocoon`][Cocoon] 🦋
depends on Effect-TS. `Configuration/Source/Container.ts` is the service-token
container helper (a distinct, service-locator concern); it is not the canonical
`Container<Subject: Kind>` row and follows the Container/Carrier conversion for
first-party TypeScript code.

| Entry                                | Contract                                                                                                                                                                                                                            | Limits                                                                                                                                                                              |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/EffectSmol.ts` | `Async<T, E> = Promise<AsyncOk<T> \| AsyncErr<E>>`; `succeed`, `fail`, `void`, `from`, `try`, `map`, `flatMap`, `catch`, `timeout`, `abortable`, `sleep`; failures are values, not exceptions                                       | `timeout` and `abortable` settle only the returned value and do not cancel work in flight; no fibers, scopes, schedules, retries or structured concurrency; no package dependencies |
| `Configuration/Source/Container.ts`  | `createToken` returns a process-global `Symbol.for("Land.Service.<name>")`; `createContainer`, `createMutableContainer`, `createLayer`, `createMockLayer`; synchronous resolution, memoised factories, cycle detection and `freeze` | No async factories, scopes or disposal; `freeze` does not stop resolution; mutable `register` overwrites without conflict detection                                                 |
| `Configuration/Source/PubSub.ts`     | `createPubSub<T>()` exposes `publish`, `subscribe` and `subscriberCount`; `publish` invokes every listener synchronously in insertion order; `subscribe` returns an idempotent unsubscribe                                          | No buffering, replay, back-pressure or async delivery; a throwing listener stops delivery to the rest                                                                               |
| `Configuration/Source/Ref.ts`        | `createRef<T>(initial)` exposes `get`, `set`, `update`, `subscribe` and `changes: AsyncIterable<T>`; `set` and `update` notify subscribers synchronously; `createSubscriptionRef` is an alias                                       | Does not emit the current value on subscribe; does not batch, deduplicate or compare values; `changes` never completes on its own                                                   |
| `Configuration/Source/Result.ts`     | `Ok`, `Err`, `isOk`, `isErr`, `unwrap`, `unwrapErr`; `unwrap` throws on an `Err` and `unwrapErr` throws on an `Ok`                                                                                                                  | Does not preserve a narrow error type in `unwrap`; does not wrap thrown errors as `AsyncErr`                                                                                        |
| `Configuration/Source/Errors.ts`     | `makeError<E, R>(type, extra?)` and `Errors.notFound`, `timeout`, `stateLockPoisoned`, `unhandled` return plain tagged objects; discriminate on `error.type`                                                                        | Does not validate `extra`, capture stacks, subclass `Error` or support `instanceof Error`; `Tagged` is structural                                                                   |

`TypeScript/Function/` holds the Workers crypto and access helpers: `Encrypt`
(AES-GCM with a random 12-byte IV), `Decrypt`, `Access` (read a stored
`{ Vector, Data }`, decrypt and return one view; returns `undefined` on any
failure), `Get` and `Put` (object ↔ `Map` conversion), `Redirect`, `Response`
(JSON response) and `Uint8ArrayFromObject` (lossless dense byte-index object to
`Uint8Array`; throws `RangeError` on sparse or non-byte input).

---

## Tests 🧪

Rust integration targets are declared in `Cargo.toml` and live under `Test/`:

| Test                        | Covers                                                                                                                                      |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `Test/Assembly.rs`          | `Compositional::Element_Assembly_Test!(Common, "Common")`: the assembly graph folds, validates and closes                                   |
| `Test/Boundary.rs`          | `Common::Boundary_Tests!(Common)` and the token exception for the product-owned writer                                                      |
| `Test/IPCVocabulary.rs`     | IPC channel vocabulary constants, aliases, normalisation and uniqueness                                                                     |
| `Test/Surface.rs`           | Surface identity classification/validation and path builder/extractor round trips                                                           |
| `Test/TypeSystem.rs`        | Container/Notice row aliases, Kind slot validation, NoticeStatus lifecycle, Facets, Channel and typed slot contracts (`Test/TypeSystem/**`) |
| `Test/TransportManifest.rs` | Transport manifest entry, channel, wire, validation and catalog lookups                                                                     |

TypeScript tests live under `tests/` and are discovered by `vitest.config.ts`
(`tests/**/*.test.ts`): `tests/AsyncAbort.test.ts`, `tests/Container.test.ts`,
`tests/EffectSmol.test.ts` and `tests/Uint8ArrayFromObject.test.ts`.

```bash
# Rust targets declared in Cargo.toml
cargo test -p Common

# TypeScript tests and type check
pnpm test
pnpm run type-check
```

`pnpm test` runs `vitest --run`; `pnpm run type-check` runs
`tsc --noEmit -p tsconfig.check.json`; `prepublishOnly` runs
`sh Source/prepublishOnly.sh`.

---

## Development Guidelines 📖

### Adding a Service Contract ➕

1. Add the contract module under the right namespace and export it through the
   module router (`Configuration/Source/Contract.rs`,
   `Configuration/Source/Workbench.rs` or `Configuration/Source/Services.rs`).
2. Declare the `async trait` bounded by
   `Environment::RuntimeEnvironment + Send + Sync`; return `Common::Enum` for
   failures.
3. Add the `DTO` module and keep its fields `camelCase` on the wire.
4. Add one effect constructor per operation that returns an
   `Effect::Action::EffectActionRow` and clones captured arguments on each
   `Apply`.
5. Update the matching test target and the DTO inventory when a family changes.

### Adding an Effect ⚡

- Use `Effect::Action::EffectActionRow::New` for a replayable operation and
  `Effect::Action::Once::ActionOnce::New` when the operation moves its captured
  arguments.
- Keep the capability in the type parameter: the runtime supplies it through
  `Environment::Requires::EnvironmentRequires`.
- Parse or validate input before calling the capability; return
  `Error::Common::Enum::InvalidArgument` with the argument name and reason.

### Keeping the Boundary Green 🛡️

- Do not reference forbidden tokens or depend on forbidden crates.
- Do not add a local classification ledger or a `pub use` facade outside the
  allowed structure; run `Test/Boundary.rs` after changing module wiring.
- `Report::Fn` scans `Configuration/Source` and `Configuration/Build.rs`; a
  comment is not a fact, and the scan strips line comments outside literals.

### Formatting and Verification ✅

- Run `cargo test -p Common`, `pnpm test` and `pnpm run type-check`.
- Format with the Land Prettier configuration and [`Maintain`][Maintain] 💪🏻's
  `Format` pass.
- Build with `Maintain Build --Variant <name>` or
  `Maintain Build --Profile <name>`.

---

## Related Documentation 📚

- [Architecture.md][CommonArch] - the architecture overview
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
[CommonArch]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[LandAlgebra]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContainerCarrierAlgebra.md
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
