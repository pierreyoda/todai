<script lang="ts">
import SvelteMarkdown, {
  type MarkedExtension,
} from "@humanspeak/svelte-markdown";
import { openUrl } from "@tauri-apps/plugin-opener";
import { tick } from "svelte";

import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import IconPhoto from "#shared/ui/icons/IconPhoto.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import Prose from "#shared/ui/organisms/Prose.svelte";

/** Markdown, rendered: e.g. in an editor's preview, or in the calendar's preview of a day's note. */
type MarkdownContentProps = {
  content: string;
  /**
   * Checks or unchecks the task shown `index`-th, `checked` before, with `text` as its text. Returns whether it did:
   * not if its line can't be found in `content`. Without it, tasks can't be checked.
   */
  onToggleTask?: (task: {
    index: number;
    checked: boolean;
    text: string;
  }) => boolean;
  /** What in-text links (`#heading`) scroll, if they can. */
  scroller?: HTMLElement;
  /** `sm` is for a preview, e.g. in a popover. */
  size?: "sm" | "md";
};
const { content, onToggleTask, scroller, size }: MarkdownContentProps =
  $props();

/** HTML isn't interpreted but shown as typed: the text can neither load remote content, nor navigate the app. */
const NO_HTML: MarkedExtension = {
  tokenizer: { html: () => undefined, tag: () => undefined },
};
// The same array at each render: a new one would have the whole text parsed again
const extensions = [NO_HTML];

let root = $state<HTMLElement>();

const taskBoxes = () => [
  ...(root?.querySelectorAll<HTMLInputElement>("[data-task] input") ?? []),
];

const onTaskClick = (event: MouseEvent, checked: boolean, text: string) => {
  if (!onToggleTask) return;
  const box = event.currentTarget as HTMLInputElement;
  const index = taskBoxes().indexOf(box);
  const focused = document.activeElement === box;
  if (!onToggleTask({ index, checked, text })) {
    // Left as it is
    event.preventDefault();
    return;
  }
  // Rendered again from the edited text: focus follows, for the keyboard
  if (focused) void tick().then(() => taskBoxes()[index]?.focus());
};

const isExternal = (href: string) => /^(https?|mailto|tel):/i.test(href);

/** Opens external links in their default application, and in-text ones (`#heading`) here: never in the app. */
const onLinkClick = (event: MouseEvent, href: string) => {
  event.preventDefault();
  if (href.startsWith("#")) {
    const target = root?.querySelector(
      `#${CSS.escape(decodeURIComponent(href.slice(1)))}`,
    );
    // Rather than `scrollIntoView`, which would also scroll the page around it
    if (scroller && target) {
      scroller.scrollTop +=
        target.getBoundingClientRect().top -
        scroller.getBoundingClientRect().top;
    }
  } else if (isExternal(href)) {
    openUrl(href).catch((error) =>
      console.error(`Could not open ${href}:`, error),
    );
  }
};
</script>

<Prose bind:ref={root} {size}>
  <SvelteMarkdown source={content} {extensions}>
    {#snippet listitem({ task, checked = false, text = "", children })}
      {#if task}
        <li data-task={checked ? "done" : "open"}>
          <Checkbox
            {checked}
            disabled={!onToggleTask}
            aria-label={text.split("\n", 1)[0]}
            onclick={(event) => onTaskClick(event, checked, text)}
          />
          <div>{@render children?.()}</div>
        </li>
      {:else}
        <li>{@render children?.()}</li>
      {/if}
    {/snippet}
    {#snippet link({ href = "", title, children })}
      <!-- On one line: spaces would be underlined with the link -->
      <Link {href} title={title ?? href} onclick={(event) => onLinkClick(event, href)}
        >{@render children?.()}{#if isExternal(href)}<Icon
            icon={IconArrowTopRightOnSquare}
            size="xs"
            class="ml-0.5"
          /><VisuallyHidden>{" (opens in your browser)"}</VisuallyHidden>{/if}</Link
      >
    {/snippet}
    {#snippet image({ href, title, text })}
      <!-- Not loaded: remote images would be fetched as the text is written -->
      <Chip label={text || "Image"} icon={IconPhoto} size="sm" title={title ?? href} />
    {/snippet}
  </SvelteMarkdown>
</Prose>
