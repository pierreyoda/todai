<script lang="ts">
import Divider from "#shared/ui/atoms/Divider.svelte";
import Skeleton from "#shared/ui/atoms/Skeleton.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import type { PopoverTriggerAttributes } from "#shared/ui/organisms/Popover.svelte";
import { openLink } from "../api/openLink";
import { describeLink } from "../model/links";
import type { LinkStatus } from "../model/statuses";
import type { ItemState, ParsedLink } from "../model/types";
import LinkKindIcon from "./LinkKindIcon.svelte";
import LinkStatusWord from "./LinkStatusWord.svelte";

type LinkChipProps = {
  /** A ticket's link, one about to be added, or one mentioned by a pull request or issue. */
  link: ParsedLink;
  /** Where its item stands, once known (e.g. a merged pull request): picks and colors its icon. */
  state?: ItemState;
  /** A Notion link's, once known: a whole database rather than a page. */
  iconVariant?: "database";
  /** Its status word, after its label: `"loading"` while fetched for the first time. */
  status?: LinkStatus | "loading" | null;
  /** Makes it open its details, instead of opening the link in the browser: given by their popover. */
  detailsTrigger?: PopoverTriggerAttributes;
};
const { link, state, iconVariant, status, detailsTrigger }: LinkChipProps =
  $props();

const word = $derived(typeof status === "object" ? status : null);
const title = $derived(
  [
    describeLink(link),
    word ? ` · ${word.word}` : "",
    detailsTrigger ? "" : ": opens in your browser",
  ].join(""),
);
/** A link rather than a button, so that it reads as one; opened in the browser rather than in the app. */
const linkAttributes = $derived({
  href: link.url,
  onclick: (event: MouseEvent) => {
    event.preventDefault();
    openLink(link.url);
  },
});
</script>

{#snippet leading()}
  <LinkKindIcon kind={link.kind} {state} variant={iconVariant} />
{/snippet}

{#snippet trailing()}
  <Divider orientation="vertical" class="h-3 self-center" aria-hidden="true" />
  {#if word}
    <LinkStatusWord status={word} look="chip" />
  {:else}
    <Skeleton class="w-13" />
    <VisuallyHidden>Loading its status</VisuallyHidden>
  {/if}
{/snippet}

<!-- Never squeezed by the ones next to it, nor wider than its container: its label is then cut, before its status -->
<Chip
  size="sm"
  label={link.label}
  {leading}
  trailing={status ? trailing : undefined}
  muted={word?.tone === "warn"}
  selected={!!detailsTrigger?.["aria-expanded"]}
  {title}
  class="max-w-[min(18rem,100%)] shrink-0"
  {...detailsTrigger ?? linkAttributes}
/>
