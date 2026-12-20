//! # Transport::Registry: the registered transports
//!
//! ## Contract
//!
//! - `Register(Name, Transport) -> Result<(), Error::Struct>`: refuses an empty
//!   or whitespace-only `Name` with `InvalidRequest`, then stores the instance;
//!   re-registering the same `Arc` under the same name is idempotent; a
//!   different instance under a taken name is refused with `InvalidRequest`
//!   (mechanism: `Arc::ptr_eq` + `Result`).
//! - `Unregister(Name) -> Result<(), Error::Struct>`: removes a transport;
//!   refuses an unknown name with `NotFound` (mechanism: `match`); removing the
//!   active transport clears `Active`.
//! - `Select(Name) -> Result<(), Error::Struct>`: sets the active name; refuses
//!   an unknown name with `NotFound` (mechanism: `C!` guard).
//! - `AutoSelect(Context) -> Result<String, Error::Struct>`: resolves the
//!   selector's kind to a registered name, preferring an exact name match and
//!   otherwise the lexicographically first instance whose `TransportKind`
//!   matches; refuses with `NotFound` when no instance matches.
//! - `WaitForReady(Name, Timeout) -> Result<(), Error::Struct>`: polls
//!   `IsConnected` every 50 ms; refuses an unknown name with `NotFound` and an
//!   elapsed timeout with `Timeout`.
//! - `MUST NOT` keep a removed transport selected: `Unregister` clears `Active`
//!   when it names the removed transport.
//!
//! ## Limits
//!
//! - `Register` refuses only an empty/whitespace name and exact collisions;
//!   distinct spellings of the same transport are not normalised.
//! - `Unregister` does not disconnect the transport; it drops the registry's
//!   `Arc`.
//! - `List`/`GetAllMetrics`/`GetHealthStatus` order is `HashMap` order.

use std::{collections::HashMap, sync::Arc, time::Duration};

use super::{
	Config,
	Context,
	Environment::{
		BrowserCapabilities,
		Constraints,
		Info,
		PerformanceLevel,
		Platform,
		ReliabilityLevel,
		Requirement,
	},
	Error,
	Selector,
	Strategy::{Metrics, Trait as StrategyTrait},
	Type,
};

/// Name-keyed transport registry with an active selection and a selector.
pub struct Struct {

	/// Registered transports (name -> Arc\<dyn StrategyTrait\>)
	Transports:HashMap<String, Arc<dyn StrategyTrait>>,

	/// Currently active transport name
	Active:Option<String>,

	/// Transport selector for auto-selection
	Selector:Selector::Struct,
}

impl Struct {

	/// Creates a new, empty transport registry.
	pub fn New() -> Self {
		Self {
			Active:None,

			Selector:Selector::Struct::New(),

			Transports:HashMap::new(),
		}
	}

	/// Creates a new registry with a custom selector.
	pub fn WithSelector(Selector:Selector::Struct) -> Self {
		Self { Active:None, Selector, Transports:HashMap::new() }
	}

	/// Registers a new transport with the registry.
	///
	/// Registering the same instance under the same name again is idempotent: a
	/// repeated module-level registration must not fail. A different instance
	/// under a name that is already taken is a conflict, not a silent
	/// replacement of a transport that may still own a connection.
	pub fn Register(
		&mut self,

		Name:String,

		Transport:Arc<dyn StrategyTrait>,
	) -> Result<(), Error::Struct> {
		if Name.trim().is_empty() {
			return Err(Error::Struct::InvalidRequest(
				"Transport name must not be empty".to_string(),
			));
		}

		match self.Transports.get(&Name) {
			Some(Existing) => {
				if Arc::ptr_eq(Existing, &Transport) {
					return Ok(());
				}

				return Err(Error::Struct::InvalidRequest(format!(
					"Transport '{}' is already registered with a different \
					 instance",
					Name
				)));
			},

			None => {},
		}

		log::info!("Registering transport: {}", Name);

		self.Transports.insert(Name, Transport);

		Ok(())
	}

	/// Unregisters a transport from the registry.
	///
	/// Removing the active transport clears the active name: a removed instance
	/// must not stay selected by name.
	pub async fn Unregister(&mut self, Name:&str) -> Result<(), Error::Struct> {
		let TransportOption = self.Transports.remove(Name);

		match TransportOption {
			Some(_Transport) => {
				// Arc<dyn StrategyTrait> does not expose mutable
				// disconnect here; callers should disconnect before
				// unregistering if needed.
				if self.Active.as_deref() == Some(Name) {
					self.Active = None;
				}

				log::info!("Unregistered transport: {}", Name);

				Ok(())
			},

			None => {
				Err(Error::Struct::NotFound(format!(
					"Transport '{}' not found",

					Name
				)))
			},
		}
	}

	/// Selects a transport by name as the active transport.
	pub async fn Select(&mut self, Name:&str) -> Result<(), Error::Struct> {
		C!(Guard(
			self.Transports.contains_key(Name),

			Error::Struct::NotFound(format!("Transport '{}' not found", Name))
		));

		log::info!("Selecting transport: {}", Name);

		self.Active = Some(Name.to_string());

		Ok(())
	}

	/// Automatically selects the best transport based on the provided context.
	///
	/// The selector returns a transport *kind* (`"IPC"`, `"gRPC"`). A registry
	/// may hold instances under arbitrary names, so the kind is resolved to an
	/// actual registered instance: the name itself when it matches, otherwise
	/// the lexicographically first instance whose `TransportKind` matches. The
	/// order is stable, so equal candidates always select the same instance.
	pub async fn AutoSelect(
		&mut self,

		Context:&Context::Struct,
	) -> Result<String, Error::Struct> {
		let SelectedKind = self.Selector.SelectBest(Context)?;

		let SelectedName = match self.Transports.contains_key(&SelectedKind) {
			true => SelectedKind,

			false => {
				let mut Candidates:Vec<&String> = self
					.Transports
					.iter()
					.filter(|(_, Transport)| {
						Transport.TransportKind().AsString() == SelectedKind
					})
					.map(|(Name, _)| Name)
					.collect();

				Candidates.sort();

				match Candidates.first() {
					Some(Name) => (*Name).clone(),

					None => {
						return Err(Error::Struct::NotFound(format!(
							"No registered transport of kind '{}'",

							SelectedKind
						)));
					},
				}
			},
		};

		self.Select(&SelectedName).await?;

		Ok(SelectedName)
	}

	/// Gets the currently active transport, if any.
	pub fn GetActive(&self) -> Option<Arc<dyn StrategyTrait>> {
		self.Active.as_ref().and_then(|Name| self.Transports.get(Name)).cloned()
	}

	/// Gets a specific transport by name.
	pub fn Get(&self, Name:&str) -> Option<Arc<dyn StrategyTrait>> {
		self.Transports.get(Name).cloned()
	}

	/// Lists all registered transport names.
	pub fn List(&self) -> Vec<String> {
		self.Transports.keys().cloned().collect()
	}

	/// Checks if a transport with the given name is registered.
	pub fn Has(&self, Name:&str) -> bool { self.Transports.contains_key(Name) }

	/// Gets metrics for all registered transports.
	pub fn GetAllMetrics(&self) -> HashMap<String, Metrics::Struct> {
		let mut Metrics = HashMap::new();

		for (Name, Transport) in &self.Transports {
			Metrics.insert(Name.clone(), Transport.Metrics());
		}

		Metrics
	}

	/// Gets health status (connected/not connected) for all transports.
	pub fn GetHealthStatus(&self) -> HashMap<String, bool> {
		let mut Status = HashMap::new();

		for (Name, Transport) in &self.Transports {
			Status.insert(Name.clone(), Transport.IsConnected());
		}

		Status
	}

	/// Gets the name of the currently active transport.
	pub fn ActiveName(&self) -> Option<&str> { self.Active.as_deref() }

	/// Sets the selector to use for auto-selection.
	pub fn SetSelector(&mut self, Selector:Selector::Struct) {
		self.Selector = Selector;
	}

	/// Waits for a transport to be ready (connected) with timeout.
	pub async fn WaitForReady(
		&self,

		Name:&str,

		Timeout:Duration,
	) -> Result<(), Error::Struct> {
		use tokio::time::Instant;

		let Start = Instant::now();

		let Transport = self.Get(Name).ok_or_else(|| {
			Error::Struct::NotFound(format!("Transport '{}' not found", Name))
		})?;

		loop {
			if Transport.IsConnected() {
				return Ok(());
			}

			if Start.elapsed() >= Timeout {
				return Err(Error::Struct::Timeout(
					"Transport did not become ready within timeout",
				));
			}

			tokio::time::sleep(Duration::from_millis(50)).await;
		}
	}
}

impl Default for Struct {

	fn default() -> Self { Self::New() }
}

#[cfg(test)]
mod Test {
	//! # Transport::Registry::Test: registration, selection and auto-select
	//!
	//! ## Contract
	//!
	//! - Proves registration/unregistration, idempotent same-instance register,
	//!   conflict refusal, active clearing, kind-to-instance resolution and the
	//!   error when no instance matches.
	//!
	//! ## Limits
	//!
	//! - Test-only; it uses mock transports, not real connections.

	use async_trait::async_trait;

	use super::{
		super::{
			Config,
			Error,
			Request,
			Response,
			Strategy::{Capabilities, Metrics},
		},
		*,
	};

	/// A new selector has a non-empty priority order.
	#[test]
	fn TestTransportSelectorCreation() {
		let Selector = Selector::Struct::New();

		assert!(!Selector.PriorityOrder.is_empty());
	}

	/// The default detector marks gRPC available in a context.
	#[test]
	fn TestTransportContextCreation() {
		let Environment =
			Info::Struct::New(Platform::Enum::Linux, false, true, None);

		let Requirement = Requirement::Struct::default();

		let Constraints = Constraints::Struct::default();

		let Context =
			Context::Struct::New(Environment, Requirement, Constraints);

		// Without real detector injection, available transports come from
		// Type::Default::Struct
		assert!(Context.TransportAvailable(Type::Enum::gRPC));
	}

	/// A new registry is empty and has no active transport.
	#[test]
	fn TestTransportRegistryCreation() {
		let Registry = Struct::New();

		assert!(Registry.List().is_empty());

		assert!(Registry.ActiveName().is_none());
	}

	/// `Register` adds a transport and `Unregister` removes it.
	#[tokio::test]
	async fn TestRegistryRegisterUnregister() {
		let mut Registry = Struct::New();

		let MockTransportInstance = Arc::new(MockTransport::New());

		Registry
			.Register("mock".to_string(), MockTransportInstance)
			.expect("register");

		assert!(Registry.Has("mock"));

		assert_eq!(Registry.List().len(), 1);

		Registry.Unregister("mock").await.unwrap();

		assert!(!Registry.Has("mock"));
	}

	/// A repeated registration of the same instance is idempotent; a different
	/// instance under a taken name is refused rather than silently replacing a
	/// transport that may still own a connection.
	#[tokio::test]
	async fn DuplicateRegistrationIsRefused() {
		let mut Registry = Struct::New();

		let Instance = Arc::new(MockTransport::New());

		Registry
			.Register("mock".to_string(), Instance.clone())
			.expect("first register");

		Registry
			.Register("mock".to_string(), Instance)
			.expect("identical register is idempotent");

		assert!(
			Registry
				.Register("mock".to_string(), Arc::new(MockTransport::New()))
				.is_err()
		);
	}

	/// Removing the active transport must clear the active name: a removed
	/// instance cannot stay selected.
	#[tokio::test]
	async fn UnregisteringTheActiveTransportClearsIt() {
		let mut Registry = Struct::New();

		Registry
			.Register("mock".to_string(), Arc::new(MockTransport::New()))
			.expect("register");

		Registry.Select("mock").await.expect("select");

		assert_eq!(Registry.ActiveName(), Some("mock"));

		Registry.Unregister("mock").await.expect("unregister");

		assert_eq!(Registry.ActiveName(), None);

		assert!(Registry.GetActive().is_none());
	}

	/// The selector names a kind; the registry holds instances under arbitrary
	/// names. The kind resolves to a real instance, deterministically.
	#[tokio::test]
	async fn AutoSelectResolvesAKindToAnInstanceName() {
		let mut Registry = Struct::New();

		Registry
			.Register("zeta".to_string(), Arc::new(MockIPC::New()))
			.expect("register zeta");

		Registry
			.Register("alpha".to_string(), Arc::new(MockIPC::New()))
			.expect("register alpha");

		let Context = Context::Struct::New(
			Info::Struct::New(Platform::Enum::Linux, false, true, None),

			Requirement::Struct::default(),

			Constraints::Struct::default(),
		)
		.WithAvailableTransports(vec![Type::Enum::IPC]);

		let Selected =
			Registry.AutoSelect(&Context).await.expect("auto select");

		assert_eq!(Selected, "alpha");

		assert_eq!(Registry.ActiveName(), Some("alpha"));
	}

	/// A selected kind with no registered instance is an error, not a silent
	/// fallback to an unrelated transport.
	#[tokio::test]
	async fn AutoSelectWithoutAnInstanceIsAnError() {
		let mut Registry = Struct::New();

		let Context = Context::Struct::New(
			Info::Struct::New(Platform::Enum::Linux, false, true, None),

			Requirement::Struct::default(),

			Constraints::Struct::default(),
		)
		.WithAvailableTransports(vec![Type::Enum::IPC]);

		assert!(Registry.AutoSelect(&Context).await.is_err());
	}

	/// An IPC-kind mock, used to prove kind-to-instance resolution.
	#[derive(Debug, Clone)]
	struct MockIPC;

	impl MockIPC {
		fn New() -> Self { Self }
	}

	#[async_trait]
	impl StrategyTrait for MockIPC {
		async fn Connect(&mut self) -> Result<(), Error::Struct> { Ok(()) }

		async fn Disconnect(&mut self) -> Result<(), Error::Struct> { Ok(()) }

		async fn SendRequest(
			&mut self,

			Request:Request::Struct,
		) -> Result<Response::Struct, Error::Struct> {
			Ok(Response::Struct::Success(
				C!(Request.CorrelationIdentifier.clone() |> Default),

				Vec::new(),
			))
		}

		async fn SendNotification(
			&mut self,

			_Notification:Request::Struct,
		) -> Result<(), Error::Struct> {
			Ok(())
		}

		fn StreamEvents(
			&self,
		) -> std::result::Result<
			futures::stream::BoxStream<'static, Response::Struct>,

			Error::Struct,

		> {
			Err(Error::Struct::NotSupported("Streaming not supported"))
		}

		fn IsConnected(&self) -> bool { true }

		fn LatencyMilliseconds(&self) -> u64 { 1 }

		fn TransportKind(&self) -> Type::Enum { Type::Enum::IPC }

		fn Configuration(&self) -> &Config::Struct {
			static Cached:std::sync::OnceLock<Config::Struct> =
				std::sync::OnceLock::new();

			Cached.get_or_init(Config::Struct::default)
		}

		fn Capabilities(&self) -> Capabilities::Struct {
			Capabilities::Struct::default()
		}

		fn Metrics(&self) -> Metrics::Struct { Metrics::Struct::New() }

		fn SupportsStreaming(&self) -> bool { false }
	}

	/// Mock transport for testing
	#[derive(Debug, Clone)]
	struct MockTransport;

	impl MockTransport {
		fn New() -> Self { Self }
	}

	#[async_trait]
	impl StrategyTrait for MockTransport {
		async fn Connect(&mut self) -> Result<(), Error::Struct> { Ok(()) }

		async fn Disconnect(&mut self) -> Result<(), Error::Struct> { Ok(()) }

		async fn SendRequest(
			&mut self,

			Request:Request::Struct,
		) -> Result<Response::Struct, Error::Struct> {
			Ok(Response::Struct::Success(
				C!(Request.CorrelationIdentifier.clone() |> Default),

				Vec::new(),
			))
		}

		async fn SendNotification(
			&mut self,

			_Notification:Request::Struct,
		) -> Result<(), Error::Struct> {
			Ok(())
		}

		fn StreamEvents(
			&self,
		) -> std::result::Result<
			futures::stream::BoxStream<'static, Response::Struct>,

			Error::Struct,

		> {
			Err(Error::Struct::NotSupported("Streaming not supported"))
		}

		fn IsConnected(&self) -> bool { true }

		fn LatencyMilliseconds(&self) -> u64 { 0 }

		fn TransportKind(&self) -> Type::Enum { Type::Enum::gRPC }

		fn Configuration(&self) -> &Config::Struct {
			static Cached:std::sync::OnceLock<Config::Struct> =
				std::sync::OnceLock::new();

			Cached.get_or_init(Config::Struct::default)
		}

		fn Capabilities(&self) -> Capabilities::Struct {
			Capabilities::Struct::default()
		}

		fn Metrics(&self) -> Metrics::Struct { Metrics::Struct::New() }

		fn SupportsStreaming(&self) -> bool { false }
	}
}
