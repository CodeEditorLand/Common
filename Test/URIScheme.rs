//! # Common::Test::URIScheme: the URI-scheme registry, authority/path and origin policy
//!
//! ## Contract
//!
//! - The authored table MUST pass validation and expose exact, `vscode-*`
//!   prefix and `Custom` fallback rows.
//! - External-open (`Capability::ExternalOpen` editor route and
//!   `Capability::OpenExternal` OS-open admission), webview-navigation,
//!   custom-protocol and ingress-origin policy MUST derive from the table.
//! - Resolution MUST refuse an invalid URI and enforce authority/path rules.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[test]
fn Authored_Table_Is_Valid_And_Resolves_Exact_Prefix_And_Fallback_Rows() {

	assert_eq!(Validate::Table(Table::Rows), Ok(()));

	assert_eq!(Table::Rows.len(), 42);

	assert_eq!(Find::Fn("FILE").Symbol, "File");

	assert_eq!(Find::Fn("vscode-userdata").Symbol, "VSCodeUserData");

	assert_eq!(Find::Fn("vscode-chat-code-block").Symbol, "VSCodeFamily");

	assert_eq!(Find::Fn("my-extension").Symbol, "Custom");

	assert_eq!(
		Find::Fn("untitled").Authority,

		Common::URI::Scheme::Row::Authority::Forbidden
	);
}

#[test]
fn External_Open_Schemes_Match_The_Former_Local_List() {

	for Scheme in [
		"http",

		"https",

		"mailto",

		"ftp",

		"ftps",

		"tel",

		"callto",

		"sms",

		"ssh",

		"slack",

		"teams",

		"zoommtg",

		"x-github-client",

		"github-windows",

		"vsls",
	] {
		assert!(Capability::ExternalOpen(Scheme), "{Scheme}");
	}

	for Scheme in [
		"file",

		"untitled",

		"vscode",

		"vscode-userdata",

		"sky",

		"cocoon",

		"my-extension",
	] {
		assert!(!Capability::ExternalOpen(Scheme), "{Scheme}");
	}
}

#[test]
fn Open_External_Admission_Admits_External_DeepLink_And_Custom_Schemes() {

	for Scheme in [
		"http",

		"https",

		"mailto",

		"ftp",

		"tel",

		"ssh",

		"slack",

		"vscode",

		"fcd",

		"land",

		"fiddee",

		"git",

		"inmemory",

		"my-extension",

		"HTTP",
	] {
		assert!(Capability::OpenExternal(Scheme), "{Scheme}");
	}

	for Scheme in [
		"",

		"file",

		"untitled",

		"sky",

		"cocoon",

		"vscode-userdata",

		"vscode-settings",

		"vscode-remote",

		"vscode-webview",

		"vscode-chat-code-block",

		"tauri",

		"data",

		"ipc",

		"1bad",
	] {
		assert!(!Capability::OpenExternal(Scheme), "{Scheme}");
	}
}

#[test]
fn Authority_And_Path_Rules_Are_Enforced() {

	let File = Find::Fn("file");

	assert_eq!(Validate::AuthorityPath(File, "server", "/share/x"), Ok(()));

	assert_eq!(Validate::AuthorityPath(File, "", "C:/a.ts"), Ok(()));

	assert_eq!(
		Validate::AuthorityPath(File, "", "relative/a.ts"),

		Err(Error::PathNotAllowed("file".to_string()))
	);

	let Untitled = Find::Fn("untitled");

	assert_eq!(Validate::AuthorityPath(Untitled, "", "Untitled-1"), Ok(()));

	assert_eq!(
		Validate::AuthorityPath(Untitled, "", "/absolute"),

		Err(Error::PathNotAllowed("untitled".to_string()))
	);

	assert_eq!(
		Validate::AuthorityPath(Untitled, "host", "Untitled-1"),

		Err(Error::AuthorityNotAllowed("untitled".to_string()))
	);

	let Remote = Find::Fn("vscode-remote");

	assert_eq!(
		Validate::AuthorityPath(Remote, "", "/a"),

		Err(Error::AuthorityRequired("vscode-remote".to_string()))
	);

	assert_eq!(
		Validate::AuthorityPath(Remote, "ssh-remote+host", "/a"),

		Ok(())
	);

	let Webview = Find::Fn("vscode-webview");

	assert_eq!(
		Validate::AuthorityPath(Webview, "", "/index.html"),

		Err(Error::AuthorityRequired("vscode-webview".to_string()))
	);

	assert_eq!(
		Validate::AuthorityPath(Webview, "webview-id", "/index.html"),

		Ok(())
	);
}

#[test]
fn Webview_Navigation_And_Custom_Protocol_Policy_Derive_From_Rows() {

	assert!(Webview::IsValidCustomProtocol("fcd"));

	assert!(!Webview::IsValidCustomProtocol("http"));

	assert!(!Webview::IsValidCustomProtocol("file"));

	assert!(!Webview::IsValidCustomProtocol("FCD"));

	assert!(!Webview::IsValidCustomProtocol(&"a".repeat(33)));

	let Empty: Vec<String> = Vec::new();

	let WebviewCustom = vec!["vscode-webview".to_string()];

	assert!(Origin::NavigationAllowed("tauri", None, &Empty));

	assert!(Origin::NavigationAllowed("http", Some("localhost"), &Empty));

	assert!(Origin::NavigationAllowed("http", Some("127.0.0.1"), &Empty));

	assert!(!Origin::NavigationAllowed("http", Some("example.com"), &Empty));

	assert!(!Origin::NavigationAllowed("vscode-webview", None, &Empty));

	assert!(Origin::NavigationAllowed("vscode-webview", None, &WebviewCustom));

	assert!(!Origin::NavigationAllowed("my-extension", None, &Empty));

	let ExtensionCustom = vec!["my-extension".to_string()];

	assert!(Origin::NavigationAllowed("my-extension", None, &ExtensionCustom));
}

#[test]
fn Resolve_Reports_Origin_And_Refuses_Invalid_URIs() {

	let File = Resolve::Fn("file:///D:/a.ts", "wind").expect("file");

	assert_eq!(File.Scheme, "file");

	assert_eq!(File.Authority, "");

	assert_eq!(File.Path, "/D:/a.ts");

	assert_eq!(File.Row.Symbol, "File");

	assert!(File.OriginAllowed);

	let Untitled =
		Resolve::Fn("untitled:Untitled-1", "extHost").expect("untitled");

	assert_eq!(Untitled.Scheme, "untitled");

	assert_eq!(Untitled.Authority, "");

	assert_eq!(Untitled.Path, "Untitled-1");

	assert!(Untitled.OriginAllowed);

	let Remote = Resolve::Fn("vscode-remote://ssh-remote+host/a", "wind")
		.expect("remote");

	assert_eq!(Remote.Authority, "ssh-remote+host");

	assert_eq!(Remote.Path, "/a");

	assert_eq!(
		Resolve::Fn("vscode-remote:/a", "wind"),

		Err(Error::AuthorityRequired("vscode-remote".to_string()))
	);

	assert_eq!(
		Resolve::Fn("D:\\Developer\\a.ts", "wind"),

		Err(Error::InvalidURI("D:\\Developer\\a.ts".to_string()))
	);

	assert!(!Origin::MayUse("fcd", "wind"));

	assert!(Origin::MayUse("fcd", "native"));

	assert!(!Origin::MayUse("vscode-userdata", "extHost"));

	assert!(Origin::MayUse("my-extension", "extHost"));

	assert!(Validate::SchemeSyntax("a"));

	assert!(Validate::SchemeSyntax("file+x.y"));

	assert!(!Validate::SchemeSyntax("1bad"));

	assert!(!Validate::SchemeSyntax(""));
}

use Common::URI::Scheme::{
	Capability,
	Error::SchemeErrorEnum as Error,
	Find,
	Origin,
	Resolve,
	Table,
	Validate,
	Webview,
};
