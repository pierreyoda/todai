import { notionHue } from "#core/integrations";
import type { Hue, Tone } from "#shared/ui/props.ts";
import type { LinkStatus, LinkTone } from "./statuses";
import type { ItemState } from "./types";

const STATE_HUES: Record<ItemState, Hue> = {
  open: "green",
  draft: "gray",
  merged: "purple",
  closed: "red",
  completed: "purple",
  not_planned: "gray",
  duplicate: "gray",
};

/** The hue that stands for where a pull request or issue is, as GitHub colors it. */
export const stateHue = (state: ItemState): Hue => STATE_HUES[state];

/** Where an item is has GitHub's colors, and what its checks or its review tell has a meaning. */
const STATUS_COLORS: Record<LinkTone, { tone: Tone } | { hue: Hue }> = {
  open: { hue: "green" },
  merged: { hue: "purple" },
  neutral: { hue: "gray" },
  good: { tone: "success" },
  bad: { tone: "danger" },
  pending: { tone: "warning" },
  warn: { tone: "warning" },
};

/** What colors a status word: the props of the component that shows it. */
export const statusColor = ({
  tone,
  color,
}: Pick<LinkStatus, "tone" | "color">): { tone: Tone } | { hue: Hue } =>
  color ? { hue: notionHue(color) } : STATUS_COLORS[tone];
