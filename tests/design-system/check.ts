/*
 * Tells how some files break the rules of the design system: those whose path contains one of the arguments, or all.
 *
 *   node tests/design-system/check.ts domains/tags
 */
import { checkedFiles } from "./files.ts";
import { describeViolation, violationsOf } from "./rules.ts";

const parts = process.argv.slice(2);
const broken = checkedFiles()
  .filter(({ path }) => !parts.length || parts.some((p) => path.includes(p)))
  .map(violationsOf)
  .filter((violations) => violations.length > 0);

const violations = broken.flat();
for (const violation of violations) console.log(describeViolation(violation));
console.log(`${violations.length} violations in ${broken.length} files`);
