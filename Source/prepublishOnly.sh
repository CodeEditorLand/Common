#!/usr/bin/env sh
set -e

# Common is compiled by Rest: the OXC compiler.
#
# `RestBinary` (absolute, profile-ordered) is exported by `Maintain Build`;
# otherwise the pnpm-linked `Rest` shim on PATH is used, then the workspace
# target builds. No script hardcodes `../../Target/debug/Rest`.
RestBinary="${RestBinary:-}"

if [ -z "$RestBinary" ]; then
	Candidate="$(command -v Rest 2>/dev/null || true)"

	if [ -n "$Candidate" ] && [ -f "$Candidate" ]; then
		RestBinary="Rest"
	elif [ -x ../../Target/debug/Rest ]; then
		RestBinary="../../Target/debug/Rest"
	elif [ -x ../../Target/debug/Rest.exe ]; then
		RestBinary="../../Target/debug/Rest.exe"
	elif [ -x ../../Target/release/Rest ]; then
		RestBinary="../../Target/release/Rest"
	elif [ -x ../../Target/release/Rest.exe ]; then
		RestBinary="../../Target/release/Rest.exe"
	fi
fi

if [ -z "$RestBinary" ] || ! command -v "$RestBinary" >/dev/null 2>&1; then
	printf 'no Rest executable found (cargo build -p Rest, or set RestBinary)\n' >&2

	exit 1
fi

"$RestBinary" Compile \
	--Input Configuration/Source \
	--Output Target \
	--Module esmodule \
	--Target esnext \
	--Exclude "node_modules,.d.ts,/test/"
