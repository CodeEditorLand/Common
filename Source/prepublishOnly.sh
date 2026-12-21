#!/usr/bin/env sh
set -e

# Common is compiled by Rest: the OXC compiler, not esbuild.
RestBinary="${RestBinary:-../../Target/debug/Rest}"

if [ ! -x "$RestBinary" ]; then
	printf 'no executable at %s (cargo build -p Rest)\n' "$RestBinary" >&2

	exit 1
fi

"$RestBinary" Compile \
	--Input Configuration/Source \
	--Output Target \
	--Module esmodule \
	--Target esnext \
	--Exclude "node_modules,.d.ts,/test/"
