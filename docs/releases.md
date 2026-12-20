# Releases

A release is cut by a pull request that changes `version` in `Cargo.toml`.
When it is merged into `main`, the release workflow builds the binaries,
creates the tag and publishes them, and it pushes the Docker image
`ghcr.io/drew2a/ascore`. The same program goes to
[PyPI](https://pypi.org/project/ascore/) as a Python wheel, and to
[npm](https://www.npmjs.com/package/ascore-cli) as the package `ascore-cli` and one
package with the binary for each platform. A merge that leaves the version alone releases
nothing.

Neither PyPI nor npm holds a token of ours: both trust the release workflow.
npm gives that trust only to a package that exists. So a package for a new
platform is published once by hand, and then gets this repository, the
workflow `release.yml` and the environment `npm` as its trusted publisher in
its settings on npmjs.com.

The tag sits on a commit that the workflow adds on top of the merged one. It
changes one file, `action.lock`, which names the release and the SHA-256 of
its binaries for the GitHub Action. That commit is not on `main`. There
`action.lock` keeps naming an earlier release, and this repository's own
check runs that one, until a pull request copies the new sums in.

What ascore promises its users is the number, the command line, the exit
codes and the shape of the `--json` report. The version says which of them
changed:

| Change | Before 1.0 | From 1.0 |
| --- | --- | --- |
| `score_version` goes up, or an option, an exit code or a report field is removed or changes its meaning | minor (0.2.0 → 0.3.0) | major |
| A new option, language or report field; existing trees keep their numbers | patch | minor |
| A fix or a speed-up that changes no number and no interface | patch | patch |
