<script lang="ts">
import Dot from "#shared/ui/atoms/Dot.svelte";
import { notionHue } from "../colors";
import type { NotionColor } from "../types";

/** A small disc in one of Notion's colors, e.g. before a tag's name. */
type NotionColorDotProps = {
  color: NotionColor;
};
const { color }: NotionColorDotProps = $props();
</script>

<Dot hue={notionHue(color)} />
