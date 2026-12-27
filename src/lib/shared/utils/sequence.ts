/**
 * The only place for an `await` in a loop. Use these functions only if a call must not start before the previous call
 * ends, for example if its result can stop the loop. In all other cases, use `Promise.all`.
 */

/** Calls `step` again and again, one call at a time, until it resolves to `false`. */
export const repeatInSequence = async (
  step: () => Promise<boolean>,
): Promise<void> => {
  // biome-ignore lint/performance/noAwaitInLoops: the sequence is the purpose of this function
  while (await step());
};

/** Calls `test` on one item at a time, and stops at the first `false`: whether all of them resolved to `true`. */
export const everyInSequence = async <T>(
  items: readonly T[],
  test: (item: T) => Promise<boolean>,
): Promise<boolean> => {
  let index = 0;
  let passed = true;
  await repeatInSequence(async () => {
    if (index < items.length) passed = await test(items[index++]);
    return passed && index < items.length;
  });
  return passed;
};
