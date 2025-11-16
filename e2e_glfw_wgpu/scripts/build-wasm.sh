#!/usr/bin/env bash
set -euo pipefail

# build-wasm.sh
# Compiles JS scripts in src/ into WebAssembly using `jco componentize`.
# Usage:
#   ./build-wasm.sh            # compiles all .js files in src/
#   ./build-wasm.sh foo.js     # compiles src/foo.js (or ./foo.js if path provided)
#   ./build-wasm.sh foo        # compiles src/foo.js
#
# The script prefers a system `jco` binary, falls back to local node_modules/.bin/jco,
# and finally to `npx jco`.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC_DIR="$SCRIPT_DIR/src"
DIST_DIR="$SCRIPT_DIR/dist"
WIT="$SCRIPT_DIR/../../wit/world.wit"
WORLD_NAME="game-script"

usage() {
  cat <<EOF
Usage: $(basename "$0") [file]

If [file] is provided it may be:
  - an absolute/relative path to a .js file
  - a filename located in the project's src/ directory (with or without .js extension)

Without arguments the script compiles all .js files in src/ into dist/*.wasm
EOF
}

# Determine jco command (as an array for safe exec)
detect_jco() {
  if command -v jco >/dev/null 2>&1; then
    JCO_CMD=(jco)
  elif [ -x "$SCRIPT_DIR/node_modules/.bin/jco" ]; then
    JCO_CMD=("$SCRIPT_DIR/node_modules/.bin/jco")
  else
    # use npx as a last resort; it's split into two args for exec
    JCO_CMD=(npx jco)
  fi
}

compile_file() {
  local srcfile="$1"
  if [ ! -f "$srcfile" ]; then
    echo "ERROR: source file not found: $srcfile" >&2
    return 1
  fi

  local base="$(basename "$srcfile" .js)"
  local out="$DIST_DIR/${base}.wasm"

  echo "Compiling: $srcfile -> $out"
  "${JCO_CMD[@]}" componentize --wit "$WIT" --world-name "$WORLD_NAME" --out "$out" --disable=all "$srcfile"
}

main() {
  if [ "${1:-}" = "-h" ] || [ "${1:-}" = "--help" ]; then
    usage
    exit 0
  fi

  detect_jco

  # Ensure dist exists
  mkdir -p "$DIST_DIR"

  # Check WIT file exists but do not fail hard if missing; jco will error later if so.
  if [ ! -f "$WIT" ]; then
    echo "Warning: WIT file not found at $WIT" >&2
  fi

  if [ "$#" -ge 1 ]; then
    # Resolve the single-file argument to an existing file
    input="$1"
    # If input is an existing path, use it
    if [ -f "$input" ]; then
      file="$input"
    elif [ -f "$SRC_DIR/$input" ]; then
      file="$SRC_DIR/$input"
    elif [[ "$input" != *.js ]] && [ -f "$SRC_DIR/$input.js" ]; then
      file="$SRC_DIR/$input.js"
    else
      echo "ERROR: Unable to locate input file: $input" >&2
      echo "Tried: $input, $SRC_DIR/$input, $SRC_DIR/$input.js" >&2
      exit 2
    fi

    compile_file "$file"
  else
    # Compile all .js files in src/
    shopt -s nullglob
    files=("$SRC_DIR"/*.js)
    if [ ${#files[@]} -eq 0 ]; then
      echo "No .js files found in $SRC_DIR"
      exit 0
    fi

    for f in "${files[@]}"; do
      compile_file "$f"
    done
  fi
}

# Run main with all passed args
main "$@"

