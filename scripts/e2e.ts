#!/usr/bin/env bun
/**
 * E2E regression test for pisac
 * Generates HTML output and compares against baseline expected files
 * Run `just e2e-update` to update expected files after intentional changes
 */

import { $ } from "bun";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync } from "fs";
import { join } from "path";

const TEMP_DIR = "target/e2e-test";
const EXPECTED_DIR = "examples/expected";
const INPUT_DIR = "examples/input";

const green = (s: string) => `\x1b[32m${s}\x1b[0m`;
const red = (s: string) => `\x1b[31m${s}\x1b[0m`;
const yellow = (s: string) => `\x1b[33m${s}\x1b[0m`;
const cyan = (s: string) => `\x1b[36m${s}\x1b[0m`;

// Clean up temp directory
if (existsSync(TEMP_DIR)) {
  rmSync(TEMP_DIR, { recursive: true, force: true });
}
mkdirSync(TEMP_DIR, { recursive: true });

console.log(cyan("Running pisac..."));

// Run pisac
const result = await $`cargo run --release -- -i ${INPUT_DIR} -o ${TEMP_DIR}`
  .quiet()
  .nothrow();

if (result.exitCode !== 0) {
  console.log(red("FAIL: pisac failed to run"));
  process.exit(1);
}

// Get expected files
const expectedFiles = existsSync(EXPECTED_DIR)
  ? readdirSync(EXPECTED_DIR).filter((f) => f.endsWith(".html"))
  : [];

if (expectedFiles.length === 0) {
  console.log(yellow("No expected files found in examples/expected/"));
  console.log(yellow("Run 'just e2e-update' to create baseline files"));
  rmSync(TEMP_DIR, { recursive: true, force: true });
  process.exit(0);
}

let passed = 0;
let failed = 0;

for (const name of expectedFiles) {
  const expectedPath = join(EXPECTED_DIR, name);
  const generatedPath = join(TEMP_DIR, name);

  if (!existsSync(generatedPath)) {
    console.log(red(`FAIL: ${name} not generated`));
    failed++;
    continue;
  }

  const expectedContent = readFileSync(expectedPath, "utf-8");
  const generatedContent = readFileSync(generatedPath, "utf-8");

  if (expectedContent !== generatedContent) {
    console.log(red(`FAIL: ${name} differs from expected`));
    failed++;
  } else {
    console.log(green(`PASS: ${name}`));
    passed++;
  }
}

// Cleanup
rmSync(TEMP_DIR, { recursive: true, force: true });

console.log();
const summary = `Results: ${passed} passed, ${failed} failed`;
console.log(failed === 0 ? green(summary) : red(summary));

if (failed > 0) {
  process.exit(1);
}
