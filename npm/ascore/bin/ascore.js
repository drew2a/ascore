#!/usr/bin/env node
// ascore is a native program. npm installs it from the one optional
// dependency whose `os` and `cpu` fit this machine, and this file runs it.
const { spawnSync } = require("node:child_process");

const platformPackage = `ascore-${process.platform}-${process.arch}`;
let program;
try {
  program = require.resolve(`${platformPackage}/bin/ascore`);
} catch {
  console.error(
    `ascore: the package ${platformPackage} is not installed. Either ascore has no ` +
      `program for ${process.platform} on ${process.arch}, or npm was told to leave ` +
      `optional dependencies out.`,
  );
  process.exit(2);
}

const result = spawnSync(program, process.argv.slice(2), { stdio: "inherit" });
// 2 is ascore's own code for an error. 1 would say that `compare` found the
// pull request worse.
if (result.error) {
  console.error(`ascore: cannot run ${program}: ${result.error.message}`);
  process.exit(2);
}
// `ascore compare` fails a pull request by its exit code, so the caller must
// get the same code, and the same signal when ascore was killed by one.
if (result.signal) process.kill(process.pid, result.signal);
process.exit(result.status ?? 2);
