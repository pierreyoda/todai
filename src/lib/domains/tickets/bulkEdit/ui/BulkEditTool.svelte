<script lang="ts">
import { hasOverlayOpen } from "#shared/ui/behaviors/overlays.ts";
import type { createBulkEditing } from "../state/bulkEditing.svelte";
import BulkEditBar from "./BulkEditBar.svelte";
import BulkEditReview from "./BulkEditReview.svelte";
import BulkEditSettingsModal from "./BulkEditSettingsModal.svelte";

/** Acts on the selected tickets of a list, over which it floats: the bar, then its windows. */
type BulkEditToolProps = {
  editing: ReturnType<typeof createBulkEditing>;
  /** The list's, in pixels. */
  width: number;
  /** Called once the user cleared the selection from the bar, which goes away with the focus. */
  onCleared: () => void;
};
const { editing, width, onCleared }: BulkEditToolProps = $props();

let configuring = $state(false);
const count = $derived(editing.selection.ids.length);

/** Escape is left to what's over the list (a window, a menu), and to the field being edited. */
const onkeydown = (event: KeyboardEvent) => {
  if (event.key !== "Escape" || count === 0 || event.isComposing) return;
  if (hasOverlayOpen()) return;
  const { target } = event;
  if (
    target instanceof HTMLElement &&
    target.matches(
      "input:not([type=checkbox]), textarea, select, [contenteditable]",
    )
  )
    return;
  editing.selection.clear();
};
</script>

<!-- Before a menu closes on it, which would then look like there was none -->
<svelte:window onkeydowncapture={onkeydown} />

{#if editing.edit && count > 0}
  <BulkEditBar
    {count}
    edit={editing.edit}
    sprints={editing.sprints}
    {width}
    problem={editing.problem}
    onReview={editing.review}
    onConfigure={() => (configuring = true)}
    onClear={() => {
      editing.selection.clear();
      onCleared();
    }}
  />
{/if}
{#if editing.run}
  <BulkEditReview
    run={editing.run}
    sprints={editing.allSprints}
    me={editing.me}
    onWritten={editing.refresh}
    onClose={editing.close}
  />
{/if}
{#if configuring}
  <BulkEditSettingsModal bind:show={configuring} />
{/if}
