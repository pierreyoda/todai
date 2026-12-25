<script lang="ts">
import type { Snippet } from "svelte";
import Heading from "../atoms/Heading.svelte";
import Text from "../atoms/Text.svelte";
import type { Content } from "../props";
import Card, { type CardProps } from "./Card.svelte";

/** A group of settings, in a card. The native attributes go to the card, e.g. an `id` that a link leads to. */
type SettingsGroupProps = Pick<
  CardProps,
  "tone" | "footer" | "gap" | "class" | "ref" | "id" | "children"
> & {
  title: Content;
  /** What they do, under the title. */
  hint?: Content;
  /** Before the title, e.g. a logo in an `IconTile`. */
  leading?: Snippet;
  /** On the right of the title: e.g. a button, or a state. */
  actions?: Snippet;
  /** Of its title in the outline of the page. */
  level?: 2 | 3 | 4;
};
let {
  children,
  title,
  hint,
  leading,
  actions,
  level = 2,
  gap = "lg",
  ref = $bindable(),
  ...rest
}: SettingsGroupProps = $props();

const id = $props.id();
</script>

<!-- As high as its content: the page scrolls, not the group -->
<div class="settings-group">
  <Card bind:ref as="section" {gap} aria-labelledby="{id}-title" {...rest}>
    <div class="header">
      {@render leading?.()}
      <div class="words">
        <Heading id="{id}-title" {level} size="control">
          {#if typeof title === "string"}{title}{:else}{@render title()}{/if}
        </Heading>
        {#if typeof hint === "string"}
          <Text level="muted">{hint}</Text>
        {:else}
          {@render hint?.()}
        {/if}
      </div>
      {#if actions}
        <div class="actions">{@render actions()}</div>
      {/if}
    </div>
    {@render children?.()}
  </Card>
</div>

<style lang="postcss">
  @reference "../theme.css";

  .settings-group {
    @apply min-w-0 shrink-0;
  }

  .header {
    @apply flex flex-wrap items-center gap-3;
  }

  .words {
    @apply min-w-0 flex-1 basis-48;
  }

  .actions {
    @apply flex shrink-0 flex-wrap items-center gap-2;
  }
</style>
