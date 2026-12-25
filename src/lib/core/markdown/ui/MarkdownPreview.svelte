<script lang="ts">
import Heading from "#shared/ui/atoms/Heading.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import MarkdownContent from "./MarkdownContent.svelte";

type MarkdownPreviewProps = {
  /** The Markdown, as being written. */
  content: string;
  /**
   * Checks or unchecks the task shown `index`-th, `checked` before, with `text` as its text. Returns whether it did:
   * not if its line can't be found in `content`.
   */
  onToggleTask: (task: {
    index: number;
    checked: boolean;
    text: string;
  }) => boolean;
  /** Shown while `content` is blank, e.g. "A blank page for today". */
  emptyTitle: string;
  /** Under `emptyTitle`, e.g. where to write. */
  emptyHint: string;
  /** Without its "Preview" title, which screen readers are still told, e.g. while tabs name it. */
  hideTitle?: boolean;
};
const {
  content,
  onToggleTask,
  emptyTitle,
  emptyHint,
  hideTitle = false,
}: MarkdownPreviewProps = $props();

let scroller = $state<HTMLDivElement>();

/** Scrolls to `ratio` of its content, from 0 (its top shown) to 1 (its bottom shown). */
export const scrollToRatio = (ratio: number) => {
  if (!scroller) return;
  scroller.scrollTop = ratio * (scroller.scrollHeight - scroller.clientHeight);
};
</script>

<div class="flex min-h-0 min-w-0 flex-1 flex-col gap-1.5">
  {#if !hideTitle}
    <!-- As the editor's label -->
    <Heading level={2} size="control">
      <Text as="span" size="control" level="strong" weight="medium">Preview</Text>
    </Heading>
  {/if}
  <Surface class="flex min-h-0 flex-1 flex-col overflow-hidden">
    <ScrollArea
      bind:ref={scroller}
      label="Preview"
      padding="lg"
      class="flex flex-1 flex-col"
    >
      {#if content.trim() === ""}
        <EmptyState
          role="status"
          icon={IconPencilSquare}
          title={emptyTitle}
          hint={emptyHint}
          level={3}
        />
      {:else}
        <MarkdownContent {content} {onToggleTask} {scroller} />
      {/if}
    </ScrollArea>
  </Surface>
</div>
