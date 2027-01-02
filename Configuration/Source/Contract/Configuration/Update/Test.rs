//! # Configuration::Update::Test: numeric target decoding and option forwarding

/// Records the arguments the update effect forwarded to the provider.
#[derive(Default)]
struct RecordingProvider {
	Last: Mutex<
		Option<(
			String,
			Value,
			Target::Enum,
			Overrides::DTOOverrides,
			Option<bool>,
		)>,
	>,
}

impl Environment::RuntimeEnvironment for RecordingProvider {}

#[async_trait]
impl Provider::ConfigurationProvider for RecordingProvider {
	async fn GetConfigurationValue(
		&self,

		_Section: Option<String>,

		_Overrides: Overrides::DTOOverrides,
	) -> Result<Value, Common::ErrorCommon> {
		Store::Foundation::State::Discard::Acks::Ack_With::Fn::<Common::ErrorCommon>(
			Store::Foundation::State::Discard::Acks::Reason::DiscardReasonRow::New(
				"Test:RecordingProvider:GetConfigurationValue",
			),
		)
	}

	async fn UpdateConfigurationValue(
		&self,

		Key: String,

		ValueToSet: Value,

		Target: Target::Enum,

		Overrides: Overrides::DTOOverrides,

		ScopeToLanguage: Option<bool>,
	) -> Result<(), Common::ErrorCommon> {
		*self.Last.lock().expect("lock") =
			Some((Key, ValueToSet, Target, Overrides, ScopeToLanguage));

		Ok(())
	}
}

/// Every declared `Target::Enum` discriminant decodes from its numeric wire
/// value, and the key, value, overrides and language flag are forwarded.
#[tokio::test]
async fn NumericTargetsDecodeToTheirDeclaredVariants() {
	for (Wire, Expected) in [
		(1u32, Target::Enum::UserLocal),
		(2, Target::Enum::User),
		(3, Target::Enum::Workspace),
		(4, Target::Enum::WorkspaceFolder),
		(5, Target::Enum::Default),
		(6, Target::Enum::Memory),
		(7, Target::Enum::Policy),
	] {
		let Provider = Arc::new(RecordingProvider::default());

		let Capability: Arc<dyn Provider::ConfigurationProvider> =
			Provider.clone();

		Update(
			"editor.tabSize".to_string(),
			json!(8),
			Wire,
			json!({ "overrideIdentifier": "rust" }),
			Some(true),
		)
		.Apply(Capability)
		.await
		.expect("update should succeed");

		let Recorded =
			Provider.Last.lock().expect("lock").clone().expect("recorded");

		assert_eq!(Recorded.0, "editor.tabSize");

		assert_eq!(Recorded.1, json!(8));

		assert_eq!(Recorded.2, Expected);

		assert_eq!(Recorded.3.OverrideIdentifier.as_deref(), Some("rust"));

		assert_eq!(Recorded.4, Some(true));
	}
}

/// A numeric target outside the declared discriminants is refused before the
/// provider is invoked.
#[tokio::test]
async fn UnknownNumericTargetIsRefusedBeforeTheProviderRuns() {
	for Wire in [0u32, 8, u32::MAX] {
		let Provider = Arc::new(RecordingProvider::default());

		let Capability: Arc<dyn Provider::ConfigurationProvider> =
			Provider.clone();

		match Update(
			"editor.tabSize".to_string(),
			json!(8),
			Wire,
			json!({}),
			None,
		)
		.Apply(Capability)
		.await
		.expect_err("unknown target must be refused")
		{
			Common::ErrorCommon::InvalidArgument { ArgumentName, Reason } => {
				assert_eq!(ArgumentName, "Target");

				assert!(Reason.contains(&Wire.to_string()), "{Reason}");
			},

			Other => panic!("expected InvalidArgument, got {Other:?}"),
		}

		assert!(Provider.Last.lock().expect("lock").is_none());
	}
}

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{Value, json};

use crate::{
	Configuration::{
		DTO::{Overrides, Target},
		Provider,
	},
	Environment,
	Error::Common,
};
use super::Fn as Update;
