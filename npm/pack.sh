#!/usr/bin/env bash
# Packs ascore for npm: the main package, which holds only the launcher, and
# one package for each binary given. npm installs the main package and, of
# its optional dependencies, the one whose `os` and `cpu` fit the machine.
#
#   npm/pack.sh <version> <output directory> [<os>-<cpu>=<binary>]...
#
# <os> and <cpu> are Node's names: linux or darwin, x64 or arm64.
set -euo pipefail

version=$1 out=$2
shift 2
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cp -R "$here/ascore" "$work/ascore"
# Every package of a release has the same version, and the main one asks for
# exactly that version of the binaries.
sed -i.bak "s/\"0\.0\.0\"/\"$version\"/" "$work/ascore/package.json"
rm "$work/ascore/package.json.bak"
(cd "$out" && npm pack --silent "$work/ascore")

for pair in "$@"; do
    platform=${pair%%=*} binary=${pair#*=}
    package=$work/ascore-$platform
    mkdir -p "$package/bin"
    cp "$binary" "$package/bin/ascore"
    chmod 755 "$package/bin/ascore"
    cat > "$package/package.json" <<JSON
{
  "name": "ascore-$platform",
  "version": "$version",
  "description": "The ascore program for ${platform%-*} on ${platform#*-}. Install the package ascore-cli, not this one.",
  "license": "MIT",
  "repository": { "type": "git", "url": "git+https://github.com/drew2a/ascore.git" },
  "os": ["${platform%-*}"],
  "cpu": ["${platform#*-}"],
  "files": ["bin"]
}
JSON
    (cd "$out" && npm pack --silent "$package")
done
