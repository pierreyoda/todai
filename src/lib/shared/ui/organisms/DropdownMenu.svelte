<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";

import {
  getMenuContext,
  type MenuState,
  setMenuContext,
} from "../behaviors/menu.svelte";
import { keepPlaced, type Placement } from "../behaviors/positioning";

type DropdownMenuProps = {
  /** Side of the button the menu opens on, flipped when it would overflow the viewport. */
  placement?: Placement;
  /** For screen readers, if it isn't opened by a button, whose name it takes. */
  label?: string;
  /** Scrolls after some ten items, to stay below its button rather than over it. */
  compact?: boolean;
  /**
   * Whether clicking one of its items leaves the dropdown open; items can override it with `keepOpen`.
   * Defaults to the parent menu's for submenus, `true` otherwise.
   */
  keepOpenOnClick?: boolean;
  /** For its placement only, e.g. its width. */
  class?: ClassValue;
  /** Internal: the submenu state, provided by `DropdownSubmenu`. */
  menu?: MenuState;
  children: Snippet;
};
const {
  placement = "bottom-start",
  label,
  compact = false,
  keepOpenOnClick,
  class: extraClass,
  menu: submenu,
  children,
}: DropdownMenuProps = $props();

// svelte-ignore state_referenced_locally: a menu level never changes
const menu = submenu ?? getMenuContext();
menu.getPlacement = () => placement;
menu.getKeepOpenOnClick = () =>
  keepOpenOnClick ?? menu.parent?.getKeepOpenOnClick() ?? true;
// Items belong to this menu level
setMenuContext(menu);

// Keep the menu anchored to its trigger
$effect(() => {
  if (!menu.open || !menu.menuEl) return;
  return keepPlaced(menu.menuEl, () => menu.position());
});
</script>

<div
  bind:this={menu.menuEl}
  id={menu.menuId}
  popover="auto"
  role="menu"
  tabindex="-1"
  aria-label={label}
  aria-labelledby={label ? undefined : menu.triggerEl?.id || undefined}
  class={["menu", compact && "compact", extraClass]}
  onbeforetoggle={(event) => menu.handleBeforeToggle(event)}
  ontoggle={(event) => menu.handleToggle(event)}
  onkeydown={(event) => menu.handleKeydown(event)}
  onpointerenter={() => menu.parent?.cancelHover()}
>
  {#if menu.used}
    {@render children()}
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .menu {
    /* Reset popover defaults: the menu is positioned by script */
    @apply inset-auto m-0;
    /* Sizing: scrolls when taller than the viewport */
    @apply max-h-[calc(100dvh-1rem)] w-max max-w-[calc(100vw-1rem)] min-w-48 overflow-y-auto overscroll-contain;
    @apply isolate rounded-xl p-1 surface-overlay outline-hidden;
    /* Opening transition */
    @apply transition-opacity duration-fast ease-out starting:opacity-0;
  }

  .compact {
    @apply max-h-[min(22rem,calc(100dvh-1rem))];
  }
</style>
