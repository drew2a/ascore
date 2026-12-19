#!/usr/bin/env bash
# Records docs/demo/demo-light.gif and docs/demo/demo-dark.gif with VHS.
# Needs git, vhs (https://github.com/charmbracelet/vhs) and ascore, either
# on PATH or named by the ASCORE environment variable.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)

# shelljs at the commit before the pull request that removed the import
# cycle between shell.js and src/common.js. Pinned, so the numbers stay put.
repo=https://github.com/shelljs/shelljs.git
commit=d43d91533ee0aea900b4c3527bd54e124b35032b

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

git init -q "$work/shelljs"
git -C "$work/shelljs" fetch -q --depth 1 "$repo" "$commit"
git -C "$work/shelljs" checkout -q FETCH_HEAD
# The untouched copy that the last step compares against.
cp -R "$work/shelljs" "$work/before"

mkdir "$work/bin"
# The recording runs in another directory, and vhs does not fail when a typed
# command is missing, so the link must hold an absolute path.
ascore=$(command -v "${ASCORE:-ascore}")
ln -s "$(cd "$(dirname "$ascore")" && pwd)/$(basename "$ascore")" "$work/bin/ascore"
export PATH="$work/bin:$PATH"

# VHS fixes the theme and the output when it reads them, so each version
# gets its own tape: a header, then the shared steps.
record() {
    local name=$1 theme=$2
    { printf 'Output "%s/demo-%s.gif"\nSet Theme "%s"\n' "$here" "$name" "$theme"
      cat "$here/steps.tape"; } > "$work/$name.tape"
    # The steps edit the clone, so each version starts from a fresh one.
    rm -rf "$work/run" && cp -R "$work/shelljs" "$work/run"
    (cd "$work/run" && vhs "$work/$name.tape")
}

record light "Github"
record dark "GitHub Dark"
