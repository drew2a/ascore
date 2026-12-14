# Security

## Reporting a vulnerability

Please report a vulnerability privately, not in a public issue: open the
repository's **Security** tab and choose **Report a vulnerability**. You
will get an answer within a week.

## What ascore does on your machine

ascore reads the files of the directory it is given and prints a number. It
does not execute the code it scans, does not write files, and never opens a
network connection. The risk worth reporting is therefore in parsing
untrusted input: a source file, `tsconfig.json`, `package.json` or
`ascore.toml` that makes ascore crash, hang, use unbounded memory or read
outside the scanned directory.

## Verifying a download

Every release carries a `SHA256SUMS` file. The binaries are built by the
`release` workflow of this repository from the tagged commit; the workflow
run is linked from the release's tag.
