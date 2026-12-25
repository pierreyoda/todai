/*
 * Tells how some files break the rules of the design system: those whose path contains one of the arguments, or all.
 *
 *   node tests/design-system/check.ts domains/tags
 *
 * With `--update`, takes the files that no longer break any out of the ones left to migrate.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { checkedFiles } from "./files.ts";
import { describeViolation, violationsOf } from "./rules.ts";

const args = process.argv.slice(2);
const parts = args.filter((arg) => !arg.startsWith("--"));
const broken = checkedFiles()
  .filter(({ path }) => !parts.length || parts.some((p) => path.includes(p)))
  .map((file) => ({ path: file.path, violations: violationsOf(file) }))
  .filter(({ violations }) => violations.length > 0);

if (args.includes("--update")) {
  const list = new URL("./unmigrated.json", import.meta.url);
  const former: string[] = JSON.parse(readFileSync(list, "utf8"));
  const left = args.includes("--all")
    ? broken.map(({ path }) => path)
    : former.filter((path) => broken.some((file) => file.path === path));
  writeFileSync(list, `${JSON.stringify(left, null, 2)}\n`);
  console.log(`${left.length} files left to migrate`);
} else {
  const violations = broken.flatMap((file) => file.violations);
  for (const violation of violations) console.log(describeViolation(violation));
  console.log(`${violations.length} violations in ${broken.length} files`);
}
