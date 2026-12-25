<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import IconCheck from "#shared/ui/icons/IconCheck.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import IconRing from "#shared/ui/icons/IconRing.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import type { IconComponent } from "#shared/ui/props.ts";
import { statusColor } from "../model/colors";
import type { LinkStatus, LinkTone } from "../model/statuses";

type LinkStatusWordProps = {
  status: LinkStatus;
  /**
   * How it's shown, colored by its tone:
   * - `chip`: after a chip's label, with a glyph telling its tone;
   * - `pill`: on its own, e.g. in a link's details;
   * - `word`: within a sentence.
   */
  look: "chip" | "pill" | "word";
};
const { status, look }: LinkStatusWordProps = $props();

const GLYPHS = { check: IconCheck, ring: IconRing } as const;
const TONE_GLYPHS: Partial<Record<LinkTone, IconComponent>> = {
  good: IconCheck,
  bad: IconXMark,
  pending: IconRing,
  warn: IconExclamationTriangle,
};

/** The glyph shown on a chip: the status' own, else its tone's. */
const glyph = $derived.by(() => {
  if (look !== "chip" || status.glyph === "dot") return undefined;
  return status.glyph ? GLYPHS[status.glyph] : TONE_GLYPHS[status.tone];
});
</script>

<!-- No whitespace around the word: within a sentence, it would show -->
<Badge
  {...statusColor(status)}
  variant={look === "pill" ? "tinted" : "plain"}
  dot={look === "chip" && status.glyph === "dot"}
  icon={glyph}>{status.word}</Badge
>
