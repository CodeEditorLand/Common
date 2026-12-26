//! # Transport::Error::FullMessage: Struct method

impl Struct {

	/// Returns the full error message with all context included.
	pub fn FullMessage(&self) -> String {
		let mut MessageText = Hosted::Text::Builder::Struct::New();

		MessageText.Text(&self.Message);

		match &self.Method {
			Some(Method) => {
				MessageText.Text(&format!(" (method: {})", Method));
			},

			None => {},
		}

		match &self.CorrelationIdentifier {
			Some(CorrelationIdentifier) => {
				MessageText.Text(&format!(
					" (correlation_id: {})",

					CorrelationIdentifier
				));
			},

			None => {},
		}

		if !self.TransportKind.is_empty() {
			MessageText.Text(&format!(" (transport: {})", self.TransportKind));
		}

		if self.RetryAttempt > 0 {
			MessageText.Text(&format!(" (retry: {})", self.RetryAttempt));
		}

		if !self.Context.is_empty() {
			let mut Entries:Vec<(&String, &String)> =
				self.Context.iter().collect();

			Entries.sort_by(|Left, Right| Left.0.cmp(Right.0));

			MessageText.Text(&format!(
				" (context: {{{}}})",

				Entries
					.iter()
					.map(|(Key, Value)| format!("{}={}", Key, Value))
					.collect::<Vec<_>>()
					.join(", ")
			));
		}

		match &self.Source {
			Some(SourceError) => {
				MessageText.Text(&format!(" (cause: {})", SourceError));
			},

			None => {},
		}

		MessageText.Finish()
	}
}

use std::fmt;

use crate::Transport::Strategy::Code;

use super::super::Struct;
