/*
 * Prints what to run for the changed files, one per line in the standard input. With `--all`, it's everything.
 *
 *   git diff --name-only --no-renames origin/main | node tests/a11y/selection/select.ts
 */
import { readFileSync } from "node:fs";
import { EVERYTHING, selectionOf } from "./selection.ts";

const selection = process.argv.includes("--all")
  ? EVERYTHING
  : selectionOf(readFileSync(0, "utf8").split("\n").filter(Boolean));
console.log(JSON.stringify(selection));
