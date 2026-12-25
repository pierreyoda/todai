/** Up to two letters standing for `name`, in its avatar. */
export const initials = (name: string): string => {
  const words = name.split(/[\s_-]+/).filter((word) => word !== "");
  const first = [...(words[0] ?? "?")][0] ?? "?";
  const last = words.length > 1 ? ([...(words.at(-1) ?? "")][0] ?? "") : "";
  return `${first}${last}`.toUpperCase();
};
