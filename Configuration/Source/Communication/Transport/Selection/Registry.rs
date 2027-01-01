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
//! - Registered transports live in an ordered `BBTreeMap`, so `List` and
//!   `AutoSelect` see names in ascending order.
//!   `GetAllMetrics`/`GetHealthStatus` return `BBTreeMap`s whose iteration
//!   order is ascending by key.

/// Name-keyed transport registry with an active selection and a selector.
pub struct SelectionRegistry {
	/// Registered transports (name -> Arc\<dyn StrategyTrait\>)
	Transports: BBTreeMap<String, Arc<dyn StrategyTrait>>,

	/// Currently active transport name
	Active: Option<String>,

	/// Transport selector for auto-selection
	Selector: Selector::SelectionSelectorRow,
}

mod Support;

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

	/// A new selector has a non-empty priority order.
	#[test]
	fn TestTransportSelectorCreation() {
		assert!(
			!Selector::SelectionSelectorRow::New().PriorityOrder.is_empty()
		);
	}

	/// The default detector marks gRPC available in a context.
	#[test]
	fn TestTransportContextCreation() {
		// Without real detector injection, available transports come from
		// Type::Default::TypeDefault
		assert!(
			Context::MessageContextRow::New(
				Info::EnvironmentInfo::New(
					Platform::EnvironmentPlatformEnum::Linux,
					false,
					true,
					None
				),
				Requirement::EnvironmentRequirement::default(),
				Constraints::EnvironmentConstraints::default()
			)
			.TransportAvailable(Type::TransportMessageEnum::gRPC)
		);
	}

	/// A new registry is empty and has no active transport.
	#[test]
	fn TestTransportRegistryCreation() {
		let Registry = SelectionRegistry::New();

		assert!(Registry.List().is_empty());

		assert!(Registry.ActiveName().is_none());
	}

	/// `Register` adds a transport and `Unregister` removes it.
	#[tokio::test]
	async fn TestRegistryRegisterUnregister() {
		let mut Registry = SelectionRegistry::New();

		Registry
			.Register("mock".to_string(), Arc::new(MockTransport::New()))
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
		let mut Registry = SelectionRegistry::New();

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

	/// The registry lists names in sorted order and reports metrics and health
	/// for every registered transport.
	#[tokio::test]
	async fn ListAndMetricsCoverEveryRegisteredTransport() {
		let mut Registry = SelectionRegistry::New();

		Registry
			.Register("zeta".to_string(), Arc::new(MockTransport::New()))
			.expect("register zeta");

		Registry
			.Register("alpha".to_string(), Arc::new(MockIPC::New()))
			.expect("register alpha");

		assert_eq!(
			Registry.List(),
			vec!["alpha".to_string(), "zeta".to_string()]
		);

		let Health = Registry.GetHealthStatus();

		assert_eq!(Health.len(), 2);

		assert_eq!(Health.get("alpha"), Some(&true));

		assert_eq!(Health.get("zeta"), Some(&true));

		assert_eq!(Registry.GetAllMetrics().len(), 2);

		Registry.Unregister("alpha").await.expect("unregister alpha");

		assert_eq!(Registry.List(), vec!["zeta".to_string()]);

		assert!(!Registry.GetHealthStatus().contains_key("alpha"));
	}

	/// `WithAvailableTransports` replaces the detected available set.
	#[test]
	fn WithAvailableTransportsReplacesTheAvailableSet() {
		let Context = Context::MessageContextRow::New(
			Info::EnvironmentInfo::New(
				Platform::EnvironmentPlatformEnum::Linux,
				false,
				true,
				None,
			),
			Requirement::EnvironmentRequirement::default(),
			Constraints::EnvironmentConstraints::default(),
		)
		.WithAvailableTransports(vec![Type::TransportMessageEnum::IPC]);

		assert!(Context.TransportAvailable(Type::TransportMessageEnum::IPC));

		assert!(!Context.TransportAvailable(Type::TransportMessageEnum::gRPC));
	}

	/// Removing the active transport must clear the active name: a removed
	/// instance cannot stay selected.
	#[tokio::test]
	async fn UnregisteringTheActiveTransportClearsIt() {
		let mut Registry = SelectionRegistry::New();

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
		let mut Registry = SelectionRegistry::New();

		Registry
			.Register("zeta".to_string(), Arc::new(MockIPC::New()))
			.expect("register zeta");

		Registry
			.Register("alpha".to_string(), Arc::new(MockIPC::New()))
			.expect("register alpha");

		assert_eq!(
			Registry
				.AutoSelect(
					&Context::MessageContextRow::New(
						Info::EnvironmentInfo::New(
							Platform::EnvironmentPlatformEnum::Linux,
							false,
							true,
							None
						),
						Requirement::EnvironmentRequirement::default(),
						Constraints::EnvironmentConstraints::default(),
					)
					.WithAvailableTransports(vec![
						Type::TransportMessageEnum::IPC
					])
				)
				.await
				.expect("auto select"),
			"alpha"
		);

		assert_eq!(Registry.ActiveName(), Some("alpha"));
	}

	/// A selected kind with no registered instance is an error, not a silent
	/// fallback to an unrelated transport.
	#[tokio::test]
	async fn AutoSelectWithoutAnInstanceIsAnError() {
		let mut Registry = SelectionRegistry::New();

		assert!(
			Registry
				.AutoSelect(
					&Context::MessageContextRow::New(
						Info::EnvironmentInfo::New(
							Platform::EnvironmentPlatformEnum::Linux,
							false,
							true,
							None
						),
						Requirement::EnvironmentRequirement::default(),
						Constraints::EnvironmentConstraints::default(),
					)
					.WithAvailableTransports(vec![
						Type::TransportMessageEnum::IPC
					])
				)
				.await
				.is_err()
		);
	}

	/// An IPC-kind mock, used to prove kind-to-instance resolution.
	#[derive(Debug, Clone)]
	struct MockIPC;

	impl MockIPC {
		fn New() -> Self { Self }
	}

	#[async_trait]
	impl StrategyTrait for MockIPC {
		async fn Connect(&mut self) -> Result<(), Error::MessageErrorRow> {
			Ok(())
		}

		async fn Disconnect(&mut self) -> Result<(), Error::MessageErrorRow> {
			Ok(())
		}

		async fn SendRequest(
			&mut self,

			Request: Request::MessageRequestRow,
		) -> Result<Response::MessageResponseRow, Error::MessageErrorRow>
		{
			Ok(Response::MessageResponseRow::Success(
				C!(Request.CorrelationID.clone() |> Default),
				Vec::new(),
			))
		}

		async fn SendNotification(
			&mut self,

			_Notification: Request::MessageRequestRow,
		) -> Result<(), Error::MessageErrorRow> {
			Ok(())
		}

		fn StreamEvents(
			&self,
		) -> std::result::Result<
			futures::stream::BoxStream<'static, Response::MessageResponseRow>,
			Error::MessageErrorRow,
		> {
			Err(Error::MessageErrorRow::NotSupported("Streaming not supported"))
		}

		fn IsConnected(&self) -> bool { true }

		fn LatencyMilliseconds(&self) -> u64 { 1 }

		fn TransportKind(&self) -> Type::TransportMessageEnum {
			Type::TransportMessageEnum::IPC
		}

		fn Configuration(&self) -> &Config::MessageConfiguration {
			static Cached: std::sync::OnceLock<Config::MessageConfiguration> =
				std::sync::OnceLock::new();

			Cached.get_or_init(Config::MessageConfiguration::default)
		}

		fn Capabilities(&self) -> Capabilities::StrategyCapabilities {
			Capabilities::StrategyCapabilities::default()
		}

		fn Metrics(&self) -> Metrics::StrategyMetricsRow {
			Metrics::StrategyMetricsRow::New()
		}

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
		async fn Connect(&mut self) -> Result<(), Error::MessageErrorRow> {
			Ok(())
		}

		async fn Disconnect(&mut self) -> Result<(), Error::MessageErrorRow> {
			Ok(())
		}

		async fn SendRequest(
			&mut self,

			Request: Request::MessageRequestRow,
		) -> Result<Response::MessageResponseRow, Error::MessageErrorRow>
		{
			Ok(Response::MessageResponseRow::Success(
				C!(Request.CorrelationID.clone() |> Default),
				Vec::new(),
			))
		}

		async fn SendNotification(
			&mut self,

			_Notification: Request::MessageRequestRow,
		) -> Result<(), Error::MessageErrorRow> {
			Ok(())
		}

		fn StreamEvents(
			&self,
		) -> std::result::Result<
			futures::stream::BoxStream<'static, Response::MessageResponseRow>,
			Error::MessageErrorRow,
		> {
			Err(Error::MessageErrorRow::NotSupported("Streaming not supported"))
		}

		fn IsConnected(&self) -> bool { true }

		fn LatencyMilliseconds(&self) -> u64 { 0 }

		fn TransportKind(&self) -> Type::TransportMessageEnum {
			Type::TransportMessageEnum::gRPC
		}

		fn Configuration(&self) -> &Config::MessageConfiguration {
			static Cached: std::sync::OnceLock<Config::MessageConfiguration> =
				std::sync::OnceLock::new();

			Cached.get_or_init(Config::MessageConfiguration::default)
		}

		fn Capabilities(&self) -> Capabilities::StrategyCapabilities {
			Capabilities::StrategyCapabilities::default()
		}

		fn Metrics(&self) -> Metrics::StrategyMetricsRow {
			Metrics::StrategyMetricsRow::New()
		}

		fn SupportsStreaming(&self) -> bool { false }
	}

	use async_trait::async_trait;

	use crate::Transport::{
		Config,
		Error,
		Request,
		Response,
		Strategy::{Capabilities, Metrics},
	};
	use super::*;
}

use std::{sync::Arc, time::Duration};

use bbtree::unsync::BBTreeMap;

use crate::Transport::{
	Config,
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Error,
	Request,
	Response,
	Selector,
	Strategy::{Capabilities, ContractStrategy as StrategyTrait, Metrics},
	Type,
};
