//! # Probe::ExtensionScan::Deny::TestOnlyExtensions: Extensions that only serve the upstream VS Code test harness

/// Extensions that only serve the upstream VS Code test harness: the three
/// test-harness directories (`vscode-api-tests`, `vscode-colorize-tests`,
/// `vscode-colorize-perf-tests`) and the `test` remote-authority resolver
/// (`vscode-test-resolver`), which upstream's `build/lib/extensions.ts`
/// `excludedExtensions` also withholds from packaged products. The list names
/// pinned upstream `extensions/` directories only; every entry is withheld
/// from the product inventory unless the `Test` switch admits it. The Rest
/// `BuiltIn` exclusion family keeps the three test-harness directories out of
/// the product tree entirely (an opt-in `TestStage` build stages
/// `vscode-api-tests`), while `vscode-test-resolver` is staged but withheld by
/// this policy.
pub const Const:&[&str] = &[
	"vscode-api-tests",

	"vscode-test-resolver",

	"vscode-colorize-tests",

	"vscode-colorize-perf-tests",
];
