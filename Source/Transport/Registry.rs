//! # Transport::Registry: the registered transports
//!
//! Exports: `Struct`.

use std::{
	collections::HashMap,
	sync::Arc,
	time::Duration,
};

use super::{
	Config, Context, Environment::{BrowserCapabilities, Constraints, Info, PerformanceLevel, Platform, ReliabilityLevel, Requirements},
	Error,
	Selector,
	Strategy::{
		Metrics,
		Trait as StrategyTrait,
	},
	Type,
};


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
			Transports:HashMap::new(),

			Active:None,

			Selector:Selector::Struct::New(),
		}
	}

	/// Creates a new registry with a custom selector.
	pub fn WithSelector(Selector:Selector::Struct) -> Self {
		Self { Transports:HashMap::new(), Active:None, Selector }
	}

	/// Registers a new transport with the registry.
	pub fn Register(
		&mut self,

		Name:String,

		Transport:Arc<dyn StrategyTrait>,
	) {
		log::info!("Registering transport: {}", Name);

		self.Transports.insert(Name, Transport);
	}

	/// Unregisters a transport from the registry.
	pub async fn Unregister(
		&mut self,

		Name:&str,
	) -> Result<(), Error::Struct> {
		let TransportOption = self.Transports.remove(Name);

		if let Some(_Transport) = TransportOption {
			// Arc<dyn StrategyTrait> does not expose mutable
			// disconnect here; callers should disconnect before
			// unregistering if needed.
			log::info!("Unregistered transport: {}", Name);

			Ok(())
		} else {
			Err(Error::Struct::NotFound(format!(
				"Transport '{}' not found",
				Name
			)))
		}
	}

	/// Selects a transport by name as the active transport.
	pub async fn Select(&mut self, Name:&str) -> Result<(), Error::Struct> {
		if !self.Transports.contains_key(Name) {
			return Err(Error::Struct::NotFound(format!(
				"Transport '{}' not found",
				Name
			)));
		}

		log::info!("Selecting transport: {}", Name);

		self.Active = Some(Name.to_string());

		Ok(())
	}

	/// Automatically selects the best transport based on the provided context.
	pub async fn AutoSelect(
		&mut self,

		Context:&Context::Struct,
	) -> Result<String, Error::Struct> {
		let SelectedName = self.Selector.SelectBest(Context)?;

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
mod tests {

	use async_trait::async_trait;

	use super::{
		super::{
			Config,
			Error,
			Strategy::{Capabilities::Struct, Metrics::Struct},
			Request,
			Response,
		},
		*,
	};

	#[test]
	fn TestTransportSelectorCreation() {
		let Selector = Selector::Struct::New();

		assert!(!Selector.PriorityOrder.is_empty());
	}

	#[test]
	fn TestTransportContextCreation() {
		let Environment =
			Info::Struct::New(Platform::Linux, false, true, None);

		let Requirements = Requirements::Struct::default();

		let Constraints = Constraints::Struct::default();

		let Context =
			Context::Struct::New(Environment, Requirements, Constraints);

		// Without real detector injection, available transports come from
		// Type::Default::Struct
		assert!(Context.TransportAvailable(Type::Enum::gRPC));
	}

	#[test]
	fn TestTransportRegistryCreation() {
		let Registry = Struct::New();

		assert!(Registry.List().is_empty());

		assert!(Registry.ActiveName().is_none());
	}

	#[tokio::test]
	async fn TestRegistryRegisterUnregister() {
		let mut Registry = Struct::New();

		let MockTransportInstance = Arc::new(MockTransport::New());

		Registry.Register("mock".to_string(), MockTransportInstance);

		assert!(Registry.Has("mock"));

		assert_eq!(Registry.List().len(), 1);

		Registry.Unregister("mock").await.unwrap();

		assert!(!Registry.Has("mock"));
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
				Request.CorrelationIdentifier.clone().unwrap_or_default(),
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
			Error,
		> {
			Err(Error::Struct::NotSupported("Streaming not supported"))
		}

		fn IsConnected(&self) -> bool { true }

		fn LatencyMilliseconds(&self) -> u64 { 0 }

		fn TransportKind(&self) -> Type::Enum { Type::Enum::gRPC }

		fn Configuration(&self) -> &Config::Struct {
			static CONFIG:std::sync::OnceLock<Config::Struct> =
				std::sync::OnceLock::new();

			CONFIG.get_or_init(Config::Struct::default)
		}

		fn Capabilities(&self) -> Strategy::Capabilities::Struct {
			Strategy::Capabilities::Struct::default()
		}

		fn Metrics(&self) -> Metrics::Struct { Metrics::Struct::New() }

		fn SupportsStreaming(&self) -> bool { false }
	}
}

