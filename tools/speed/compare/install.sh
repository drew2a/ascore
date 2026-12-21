#!/bin/bash
# Installs the tools that compare.py times, each pinned, each in its own folder.
#
# Usage: install.sh <folder>
#
# Nothing is installed globally and nothing needs sudo. These must already be
# on the machine: git, gh (logged in), Node 22 with npm, uv, cargo, and
# Homebrew's openssl@3 and hyperfine. The versions are the ones the
# measurements were made with. To measure a newer version, change it here and
# in tools.toml.
set -euo pipefail

# Release asset names depend on the platform. Change them here for Linux.
SENTRUX_ASSET=sentrux-darwin-arm64
SMACKDEBT_ASSET=smackdebt-aarch64-apple-darwin.tar.xz
DESLOP_ASSET=deslop-please-aarch64-apple-darwin-v0.3.0.tar.gz

dir=$(mkdir -p "${1:?usage: install.sh <folder>}" && cd "$1" && pwd)
cd "$dir"

# Newer npm refuses install scripts; the tools that need them are built below.
npm_tool() { npm install --prefix "$dir/$1" "${@:2}"; }

npm_tool dependency-cruiser dependency-cruiser@18.9.1 typescript@5.9.3  # without typescript it reads only .js files
npm_tool madge madge@8.0.0
npm_tool skott skott@0.35.12
npm_tool knip knip@6.57.0
npm_tool fallow fallow@3.59.1
npm_tool unknot unknot@0.2.1
npm_tool codeint codeint@0.14.0

# The npm package named trellis is another project. The real one is built from source and needs Bun.
npm_tool bun bun@1.5.0
(cd bun/node_modules/bun && node install.js)
git clone -q https://github.com/jayminwest/trellis trellis
git -C trellis checkout -q 96472022117d687468ff90037620df565d6b9829
(cd trellis && "$dir/bun/node_modules/.bin/bun" install)

# The npm package is old, so architect is built from its release tag, with its native modules.
git clone -q --depth 1 --branch v10.0.0 https://github.com/camilooscargbaptista/architect architect
(cd architect \
  && npm ci \
  && npm run build \
  && if [ "$(npm --version | cut -d. -f1)" -ge 12 ]; then
       # npm 12 runs no install scripts until they are approved. Older ones ran them in npm ci.
       npm install-scripts approve tree-sitter tree-sitter-java tree-sitter-go tree-sitter-typescript tree-sitter-python tree-sitter-javascript tree-sitter-rust better-sqlite3 \
         && npm rebuild
     fi)

uv venv -q archy && uv pip install -q --python archy/bin/python archy==0.67.1
uv venv -q pyscn && uv pip install -q --python pyscn/bin/python pyscn==1.34.0

mkdir smackdebt && gh release download v0.4.1 -R bosun-ai/smackdebt -p "$SMACKDEBT_ASSET" -D smackdebt
tar xf "smackdebt/$SMACKDEBT_ASSET" -C smackdebt

mkdir deslop-please && gh release download v0.3.0 -R deterministic-machines/deslop-please -p "$DESLOP_ASSET" -D deslop-please
tar xzf "deslop-please/$DESLOP_ASSET" -C deslop-please

# Version 0.28.0 needs a newer Rust compiler than the one the notes were made with.
cargo install --root cargo-modules --locked cargo-modules@0.27.0

# sentrux gets its own HOME, so its plugins and its analytics switch stay out of the real one.
mkdir -p sentrux/bin sentrux/home sentrux/tiny
gh release download v0.5.7 -R sentrux/sentrux -p "$SENTRUX_ASSET" -D sentrux/bin
mv "sentrux/bin/$SENTRUX_ASSET" sentrux/bin/sentrux && chmod +x sentrux/bin/sentrux
export HOME="$dir/sentrux/home"
sentrux/bin/sentrux analytics off
# The first run downloads the grammar plugins, which must not count in any timing.
git -C sentrux/tiny init -q
printf 'def f():\n    return 1\n' > sentrux/tiny/a.py
git -C sentrux/tiny add a.py
sentrux/bin/sentrux gate --save sentrux/tiny
