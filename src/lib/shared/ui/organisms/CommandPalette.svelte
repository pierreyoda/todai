<script lang="ts" module>
import type { TextPart } from "../../utils/textParts";
import type { IconComponent, Tone } from "../props";

/** What the user can find, or do. */
export type PaletteItem = {
  /** Its own, in all the groups. */
  id: string;
  /** Its name, with what matches the search. */
  label: readonly TextPart[];
  /** Under its name, e.g. the part of a longer text that matches. */
  excerpt?: readonly TextPart[];
  icon: IconComponent;
  iconTone?: Tone;
  /** What the icon means, if it tells something that the rest doesn't. */
  iconLabel?: string;
  /** At its end: what sets it apart. */
  detail?: string;
  /** E.g. nothing is left to do about it. */
  muted?: boolean;
  /** Can be opened in another way, with Command (Control outside macOS): see `alternateLabel`. */
  hasAlternate?: boolean;
  /** Stays open once it's picked, for the parent to close it: e.g. once it's done. */
  keepsOpen?: boolean;
};

export type PaletteGroup<Item extends PaletteItem = PaletteItem> = {
  title: string;
  items: readonly Item[];
  /** Under its items, e.g. that there are more. */
  note?: string;
};

export type CommandPaletteProps<Item extends PaletteItem = PaletteItem> = {
  /** Bindable. */
  show: boolean;
  /** Bindable: what's typed. Emptied each time that it opens. */
  query: string;
  /** Its name for screen readers, and that of its field. */
  label: string;
  placeholder?: string;
  /** Without the empty ones: in the order to show them. */
  groups: readonly PaletteGroup<Item>[];
  /** Called once it's closed, unless the item keeps it open. */
  onPick: (item: Item, how: { alternate: boolean }) => void;
  /** While `groups` are those of an earlier text: Enter then waits for the new ones. */
  searching?: boolean;
  /** While what was picked is being done. */
  pending?: boolean;
  /** What went wrong: the groups stay usable. */
  error?: string;
  emptyText?: string;
  openLabel?: string;
  alternateLabel?: string;
  closeLabel?: string;
};
</script>

<script lang="ts" generics="Item extends PaletteItem">
  import { IS_MAC } from "../../utils/platform.ts";
  import Highlight from "../atoms/Highlight.svelte";
  import Icon from "../atoms/Icon.svelte";
  import Text from "../atoms/Text.svelte";
  import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
  import { Combobox } from "../behaviors/combobox.svelte";
  import { isShortcut } from "../behaviors/shortcut";
  import IconMagnifyingGlass from "../icons/IconMagnifyingGlass.svelte";
  import IconSpinner from "../icons/IconSpinner.svelte";
  import InlineMessage from "../molecules/InlineMessage.svelte";
  import ShortcutHint from "../molecules/ShortcutHint.svelte";
  import { textOf } from "../../utils/textParts";

  /** Everything that the user can find or do, from the keyboard: the focus stays in its field. */
  let {
    show = $bindable(),
    query = $bindable(),
    label,
    placeholder = label,
    groups,
    onPick,
    searching = false,
    pending = false,
    error,
    emptyText = "No results",
    openLabel = "open",
    alternateLabel,
    closeLabel = "close",
  }: CommandPaletteProps<Item> = $props();

  const uid = $props.id();
  /** How long a search takes before it's shown: fast ones would flicker. */
  const SLOW_MS = 150;

  let dialog = $state<HTMLDialogElement>();
  let field = $state<HTMLInputElement>();

  const items = $derived(groups.flatMap((group) => group.items));
  const combobox = new Combobox({
    id: uid,
    options: () =>
      items.map(({ id, label }) => ({ value: id, label: textOf(label) })),
    typed: () => query,
    creatable: () => false,
    // By the parent
    searched: () => true,
    alwaysActive: true,
    onPick: ({ value }) => pick(value),
  });
  const active = $derived(items[combobox.active]);
  /** With the index of each item among all of them. */
  const shown = $derived.by(() => {
    let count = 0;
    return groups.map(({ title, items, note }) => ({
      title,
      note,
      rows: items.map((item) => ({ item, index: count++ })),
    }));
  });

  $effect(() => {
    if (!show) {
      dialog?.close();
      return;
    }
    query = "";
    waiting = null;
    combobox.hide();
    combobox.open = true;
    dialog?.showModal();
    field?.focus();
  });

  const close = () => {
    // At once: the focus is back where it was before what's picked opens
    dialog?.close();
    show = false;
  };

  const pick = (id: string, alternate = false) => {
    const item = items.find((it) => it.id === id);
    if (!item || pending) return;
    waiting = null;
    if (!item.keepsOpen) close();
    onPick(item, { alternate: alternate && !!item.hasAlternate });
  };

  /** Enter was pressed before the results of what's typed: how. */
  let waiting = $state<{ alternate: boolean } | null>(null);
  const enter = (alternate: boolean) => {
    // One that the user went to is on the screen: it's the one that they want
    if (searching && !combobox.isReached) waiting = { alternate };
    else if (active) pick(active.id, alternate);
  };
  $effect(() => {
    if (!waiting || searching) return;
    const { alternate } = waiting;
    waiting = null;
    if (active) pick(active.id, alternate);
  });

  const onkeydown = (event: KeyboardEvent) => {
    if (event.isComposing) return;
    const alternate = isShortcut(event, "Mod+Enter");
    if (alternate || isShortcut(event, "Enter")) {
      event.preventDefault();
      if (!event.repeat) enter(alternate);
    } else if (event.key !== "Escape") {
      // Escape is for the window itself
      combobox.handleKeydown(event);
    }
  };

  let isSlow = $state(false);
  $effect(() => {
    if (!searching) return;
    const timeout = setTimeout(() => (isSlow = true), SLOW_MS);
    return () => {
      clearTimeout(timeout);
      isSlow = false;
    };
  });

  const keepInView = (isActive: boolean) => (element: HTMLElement) => {
    if (isActive) element.scrollIntoView({ block: "nearest" });
  };

  /** Whether the press started on the backdrop: selecting a text may end there, which isn't a click on it. */
  let pressedBackdrop = false;

  const status = $derived.by(() => {
    if (searching) return "";
    if (items.length === 0) return emptyText;
    return items.length === 1 ? "1 result" : `${items.length} results`;
  });
</script>

<dialog
  bind:this={dialog}
  aria-label={label}
  class="palette"
  oncancel={() => {
    // Escape: `close` comes later, and the shortcut pressed before it would close the palette again
    show = false;
  }}
  onclose={() => {
    // It may be open again by then
    if (!dialog?.open) show = false;
  }}
  onpointerdown={(event) => (pressedBackdrop = event.target === dialog)}
  onclick={(event) => {
    if (event.target === dialog && pressedBackdrop) close();
  }}
>
  <div class="search">
    <Icon
      icon={isSlow || pending ? IconSpinner : IconMagnifyingGlass}
      size="md"
      tone="neutral"
      spin={isSlow || pending}
    />
    <input
      {...combobox.input}
      bind:this={field}
      type="text"
      aria-label={label}
      aria-busy={searching || pending || undefined}
      {placeholder}
      bind:value={
        () => query,
        (typed) => {
          query = typed;
          waiting = null;
          combobox.search();
        }
      }
      {onkeydown}
    />
  </div>

  {#if error}
    <InlineMessage tone="danger" variant="plain" class="mx-4 mt-3 mb-1">
      {error}
    </InlineMessage>
  {/if}
  {#if items.length > 0}
    <!-- It scrolls by itself, with the keys of the input -->
    <div
      role="listbox"
      id={combobox.listId}
      aria-label={label}
      aria-busy={searching || undefined}
      class="results"
    >
      {#each shown as { title, rows, note }, group (title)}
        <div role="group" aria-labelledby="{uid}-group-{group}">
          <div class="title" id="{uid}-group-{group}" role="presentation">
            {title}
          </div>
          {#each rows as { item, index } (item.id)}
            <!-- svelte-ignore a11y_click_events_have_key_events: the input handles the keys -->
            <!-- svelte-ignore a11y_interactive_supports_focus: the input keeps the focus, and tells which one is active -->
            <div
              role="option"
              id={combobox.itemId(index)}
              aria-selected={index === combobox.active}
              class={["option", index === combobox.active && "active"]}
              onpointerdown={(event) => event.preventDefault()}
              onmousedown={(event) => event.preventDefault()}
              onpointermove={() => combobox.highlight(index)}
              onclick={(event) =>
                pick(item.id, IS_MAC ? event.metaKey : event.ctrlKey)}
              {@attach keepInView(index === combobox.active)}
            >
              <Icon
                icon={item.icon}
                tone={index === combobox.active
                  ? undefined
                  : (item.iconTone ?? "neutral")}
                label={item.iconLabel}
              />
              <span class="texts">
                <span class={["label", item.muted && "muted"]}>
                  <Highlight parts={item.label} />
                </span>
                {#if item.excerpt}
                  <span class="excerpt"><Highlight parts={item.excerpt} /></span>
                {/if}
              </span>
              {#if item.detail}
                <span class="detail">{item.detail}</span>
              {/if}
            </div>
          {/each}
        </div>
        {#if note}
          <!-- Not an option: read with the number of results -->
          <div class="note" role="presentation" aria-hidden="true">{note}</div>
        {/if}
      {/each}
    </div>
  {:else if !searching}
    <Text level="muted" align="center" class="px-4 py-8" aria-hidden="true">
      {emptyText}
    </Text>
  {/if}
  <VisuallyHidden role="status">
    {show ? status : ""}
    {#if show}
      {groups.flatMap(({ note }) => note ?? []).join(" ")}
    {/if}
  </VisuallyHidden>

  <footer>
    <ShortcutHint keys="↵" label={openLabel} />
    {#if alternateLabel}
      <ShortcutHint
        keys={IS_MAC ? "⌘↵" : "Ctrl+↵"}
        label={alternateLabel}
        class={["transition-opacity", !active?.hasAlternate && "invisible"]}
      />
    {/if}
    <ShortcutHint keys="esc" label={closeLabel} class="ml-auto" />
  </footer>
</dialog>

<style lang="postcss">
  @reference "../theme.css";

  .palette {
    /* In the top layer, and near the top: the results then change under the field, which stays there */
    @apply fixed inset-x-0 top-[min(12dvh,8rem)] m-0 mx-auto max-w-none overflow-hidden p-0;
    @apply max-h-[min(34rem,calc(100dvh-min(12dvh,8rem)-1rem))] w-[min(35rem,calc(100vw-2rem))];
    @apply rounded-2xl border border-line bg-surface-raised text-body text-content shadow-modal outline-hidden;

    &::backdrop {
      background-color: var(--color-backdrop);
    }
    /* Only while open: a display set otherwise would override the browser's hiding of closed dialogs */
    &[open] {
      @apply flex flex-col;
      animation: enter var(--transition-duration-fast) ease-out;
      &::backdrop {
        animation: fade var(--transition-duration-fast) ease-out;
      }
    }
  }

  .search {
    @apply flex shrink-0 items-center gap-3 border-b border-line px-4;
  }

  input {
    /* It always has the focus: its caret tells it */
    @apply h-12 min-w-0 flex-1 bg-transparent text-title text-content-strong outline-hidden placeholder:text-content-muted;
  }

  .results {
    @apply min-h-0 flex-auto overflow-y-auto overscroll-contain p-1.5;
  }

  .title {
    @apply px-3 pt-2 pb-1 text-caption font-medium text-content-muted select-none;
  }

  /* As a `DropdownItem` */
  .option {
    /* The title of its group stays in view */
    @apply flex scroll-mt-9 scroll-mb-2 cursor-default items-center gap-3 rounded-lg px-3 py-1.5 text-control text-content-strong select-none;
  }

  .texts {
    @apply flex min-w-0 flex-1 flex-col;
  }

  .label,
  .excerpt {
    @apply truncate;
  }
  .muted {
    @apply text-content-muted;
  }

  .excerpt,
  .detail {
    @apply text-small text-content-muted;
  }
  .detail {
    @apply max-w-2/5 shrink-0 truncate;
  }

  .active {
    --color-content-muted: var(--color-content-on-solid);
    @apply bg-selection text-content-on-solid;
  }

  .note {
    @apply px-3 py-1.5 text-small text-content-muted;
  }

  footer {
    @apply flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1 border-t border-line px-4 py-2;
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(-0.5rem) scale(0.98);
    }
    to {
      opacity: 1;
      transform: none;
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
    to {
      opacity: 1;
    }
  }
</style>
