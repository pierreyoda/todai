<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";

import Icon from "../atoms/Icon.svelte";
import { getMenuContext, type MenuState } from "../behaviors/menu.svelte";
import IconCheck from "../icons/IconCheck.svelte";
import IconChevronRight from "../icons/IconChevronRight.svelte";
import type { IconComponent } from "../props";

/** An action of a menu, or one of its values. */
type DropdownItemProps = {
  /** Renders a link instead of a button. */
  href?: string;
  disabled?: boolean;
  /** Called before the whole dropdown closes, if it does (see `keepOpen`). */
  onclick?: (event: MouseEvent) => void;
  /**
   * Whether clicking the item leaves the dropdown open. Defaults to its menu's `keepOpenOnClick`.
   *
   * Must be `false` for items opening a modal: WebKit's `showModal()` hides the menu without a `toggle` event,
   * which leaves it open in state, and impossible to reopen.
   */
  keepOpen?: boolean;
  icon?: IconComponent;
  /** In place of the icon, only decorative, e.g. a tag's dot. Left empty, it still takes the place of an icon. */
  leading?: Snippet;
  /** Muted, at its end: e.g. a date, or a shortcut. */
  detail?: string;
  /** `danger` is for what deletes or removes something. */
  tone?: "neutral" | "danger";
  /** Set to make it a checkbox item (`menuitemcheckbox`), showing whether it's checked by a box in place of `icon`. */
  checked?: boolean;
  /** Set to make it one choice among several (`menuitemradio`), e.g. of a `DropdownSelect`: marked when it's the current one. */
  selected?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Internal: the submenu this item opens, provided by `DropdownSubmenu`. */
  submenu?: MenuState;
  children: Snippet;
};
const {
  href,
  disabled = false,
  onclick,
  keepOpen,
  icon,
  leading,
  detail,
  tone = "neutral",
  checked,
  selected,
  class: extraClass,
  submenu,
  children,
}: DropdownItemProps = $props();

const menu = getMenuContext();

let element = $state<HTMLElement>();
$effect(() => {
  if (submenu) submenu.triggerEl = element;
});

const role = $derived.by(() => {
  if (selected !== undefined) return "menuitemradio";
  return checked === undefined ? "menuitem" : "menuitemcheckbox";
});
const isLink = $derived(!!href && !disabled && !submenu);

function handleClick(event: MouseEvent) {
  if (disabled) {
    event.preventDefault();
    return;
  }
  if (submenu) {
    // `detail` is 0 for clicks triggered by the keyboard (Enter, Space)
    submenu.show(event.detail === 0 ? "first" : "none");
    return;
  }
  onclick?.(event);
  if (!(keepOpen ?? menu.getKeepOpenOnClick())) menu.root.hide();
}

function handleKeydown(event: KeyboardEvent) {
  if (!submenu || disabled || event.key !== "ArrowRight") return;
  event.preventDefault();
  submenu.show("first");
}

function handlePointerEnter() {
  menu.scheduleHover(() => {
    if (submenu && !disabled) {
      // Opening a submenu closes its open siblings (popover stack)
      submenu.show("none");
    } else {
      menu.openChild?.hide();
    }
  });
}
</script>

<svelte:element
  this={isLink ? "a" : "button"}
  bind:this={element}
  href={isLink ? href : undefined}
  type={isLink ? undefined : "button"}
  id={submenu?.triggerId}
  {role}
  aria-checked={selected ?? checked}
  tabindex="-1"
  aria-disabled={disabled || undefined}
  aria-haspopup={submenu ? "menu" : undefined}
  aria-expanded={submenu ? submenu.open : undefined}
  aria-controls={submenu?.menuId}
  class={["item", tone, extraClass]}
  onclick={handleClick}
  onkeydown={handleKeydown}
  onpointerenter={handlePointerEnter}
  onpointermove={(event: PointerEvent) =>
    menu.hoverItem(event.currentTarget as HTMLElement)}
  onpointerleave={(event: PointerEvent) =>
    menu.unhoverItem(event.currentTarget as HTMLElement)}
>
  {#if checked !== undefined}
    <!-- As `Checkbox` draws it -->
    <span class={["box", checked && "checked"]} aria-hidden="true">
      <svg viewBox="0 0 14 14" fill="none">
        <path d="M3 8L6 11L11 3.5" />
      </svg>
    </span>
  {:else if icon}
    <span class="icon"><Icon {icon} /></span>
  {/if}
  {#if leading}
    <span class="leading" aria-hidden="true">{@render leading()}</span>
  {/if}
  <span class="label">{@render children()}</span>
  {#if detail}
    <span class="detail">{detail}</span>
  {/if}
  {#if selected}
    <span class="mark"><Icon icon={IconCheck} /></span>
  {/if}
  {#if submenu}
    <span class="icon"><Icon icon={IconChevronRight} /></span>
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .item {
    @apply flex w-full cursor-default items-center gap-3 rounded-lg px-3 py-1.5 text-left select-none;
    @apply text-control text-content-strong;
    /* Highlighted: hovered or focused with the keyboard */
    @apply outline-hidden focus:bg-selection;
    /* Submenu open while the pointer is in it */
    @apply aria-expanded:not-focus:bg-fill-strong;
    @apply aria-disabled:cursor-not-allowed aria-disabled:opacity-50;
  }

  /* All that's in a highlighted item is as readable, whatever its tone: also what comes from the parent, e.g. a badge */
  .item:focus {
    --color-content: var(--color-content-on-solid);
    --color-content-strong: var(--color-content-on-solid);
    --color-content-muted: var(--color-content-on-solid);
    --color-line-strong: var(--color-content-on-solid);
    --color-accent: var(--color-content-on-solid);
    --color-info: var(--color-content-on-solid);
    --color-success: var(--color-content-on-solid);
    --color-warning: var(--color-content-on-solid);
    --color-danger: var(--color-content-on-solid);
  }

  .icon {
    @apply inline-flex shrink-0 text-content-muted;
  }

  .leading {
    @apply inline-flex min-w-4 shrink-0 items-center justify-center text-content-muted;
  }

  .danger,
  .danger .icon {
    @apply text-danger;
  }

  /* Where the icon would be, as wide */
  .box {
    @apply flex size-4 shrink-0 items-center justify-center rounded-sm border border-content-muted bg-fill text-content-on-solid;

    &.checked {
      @apply border-accent-solid bg-accent-solid;
    }

    svg {
      @apply size-3.5 stroke-current stroke-2 opacity-0;
      stroke-linecap: round;
      stroke-linejoin: round;
    }

    &.checked svg {
      @apply opacity-100;
    }
  }

  /* Pink wouldn't stand out on the highlight */
  .item:focus .box.checked {
    @apply border-content-on-solid bg-content-on-solid text-selection;
  }

  .mark {
    @apply inline-flex shrink-0 text-accent;
  }

  .label {
    @apply min-w-0 flex-1 truncate;
  }

  .detail {
    @apply ml-3 shrink-0 text-small text-content-muted tabular-nums;
  }
</style>
