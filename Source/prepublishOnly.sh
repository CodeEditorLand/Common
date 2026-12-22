#!/usr/bin/env sh
set -e

# Common is compiled by Rest: the OXC compiler.
ScriptDir="$(CDPATH= cd -- "$(dirname "$0")" && pwd)"

. "$ScriptDir/RestBinary.sh"

RestBinary="$(Resolve_Rest "$ScriptDir")"

"$RestBinary" Compile \
	--Input Configuration/Source \
	--Output Target \
	--Module esmodule \
	--Target esnext \
	--Exclude "node_modules,.d.ts,/test/"
