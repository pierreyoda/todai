<script lang="ts">
import { type Snippet, tick } from "svelte";
import type { ClassValue } from "svelte/elements";
import Tabs from "#shared/ui/organisms/Tabs.svelte";
import { tabId, tabPanelId } from "#shared/ui/organisms/tabIds.ts";
import SplitPane from "#shared/ui/wrappers/SplitPane.svelte";
import { toggleTask } from "../model/editing";
import MarkdownEditor from "./MarkdownEditor.svelte";
import MarkdownPreview from "./MarkdownPreview.svelte";

/**
 * Markdown written in an editor and shown rendered next to it, where its tasks can be checked. Too narrow for both
 * side by side, they're shown one at a time, through tabs.
 *
 * Takes its container's height: the container must be a flex column of bounded height.
 */
type MarkdownSplitEditorProps = {
  /** Bindable: the edited Markdown. */
  value: string;
  /** The editor's: what to write about, then a reminder of the syntax. */
  placeholder: string;
  /** The editor's, "Markdown" by default: what's written, e.g. "Description". */
  label?: string;
  /**
   * Above both panes, in place of their labels: e.g. the field's name, then what's about it. Given the tabs while
   * they're shown, to put among it.
   */
  heading?: Snippet<[tabs: Snippet | undefined]>;
  /** Whether to focus the editor once shown. */
  autofocus?: boolean;
  /** What the preview says while there's nothing to show, e.g. "A blank page for today". */
  emptyTitle: string;
  /**
   * What writing does, said after where to write, which depends on the layout: e.g. "it shows up here, rendered, and
   * saves as you type".
   */
  emptyHint: string;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  value = $bindable(),
  placeholder,
  label,
  heading,
  autofocus = false,
  emptyTitle,
  emptyHint,
  class: extraClass,
}: MarkdownSplitEditorProps = $props();

const id = $props.id();
/** Whether each pane would be too narrow to write in. */
let narrow = $state(false);

const TABS = [
  { value: "start", label: "Markdown" },
  { value: "end", label: "Preview" },
] as const;
type Pane = (typeof TABS)[number]["value"];
/** The pane shown while narrow. */
let shown = $state<Pane>("start");

let editor = $state<ReturnType<typeof MarkdownEditor>>();
let preview = $state<ReturnType<typeof MarkdownPreview>>();

// Through the editor, so that ⌘Z undoes it there
const onToggleTask = (task: Parameters<typeof toggleTask>[1]) => {
  const edit = toggleTask(value, task);
  if (!edit || !editor) return false;
  editor.applyExternalEdit(edit);
  return true;
};

/** The preview follows the editor, while both are shown: proportionally, as their contents' heights differ. */
const syncPreviewScroll = () => {
  if (narrow) return;
  if (editor) preview?.scrollToRatio(editor.scrollRatio());
};
// Also once the preview shows a change, as it may have grown
$effect(() => {
  void value;
  void tick().then(syncPreviewScroll);
});

const show = (pane: Pane) => {
  // Where the editor is, read while it's still shown
  const ratio = editor?.scrollRatio() ?? 0;
  shown = pane;
  if (pane === "end") void tick().then(() => preview?.scrollToRatio(ratio));
};

/** While narrow, each pane is the content of its tab. */
const panelAttributes = (pane: Pane) =>
  narrow
    ? ({
        id: tabPanelId(id, pane),
        role: "tabpanel",
        "aria-labelledby": tabId(id, pane),
      } as const)
    : {};
</script>

{#snippet tabs()}
  <Tabs
    {id}
    tabs={TABS}
    bind:value={() => shown, show}
    label="Markdown or its preview"
  />
{/snippet}

<div class={["flex min-h-0 min-w-0 flex-1 flex-col gap-1.5", extraClass]}>
  {#if heading}
    {@render heading(narrow ? tabs : undefined)}
  {:else if narrow}
    {@render tabs()}
  {/if}
  <SplitPane collapseBelow="sm" bind:collapsed={narrow} {shown}>
    {#snippet start()}
      <div class="flex min-h-0 min-w-0 flex-col" {...panelAttributes("start")}>
        <MarkdownEditor
          bind:this={editor}
          bind:value
          {placeholder}
          {label}
          {autofocus}
          hideLabel={narrow || !!heading}
          onScroll={syncPreviewScroll}
        />
      </div>
    {/snippet}
    {#snippet end()}
      <div class="flex min-h-0 min-w-0 flex-col" {...panelAttributes("end")}>
        <MarkdownPreview
          bind:this={preview}
          content={value}
          {onToggleTask}
          {emptyTitle}
          emptyHint={`${narrow ? "Write in the Markdown tab" : "Write on the left"}: ${emptyHint}`}
          hideTitle={narrow || !!heading}
        />
      </div>
    {/snippet}
  </SplitPane>
</div>
