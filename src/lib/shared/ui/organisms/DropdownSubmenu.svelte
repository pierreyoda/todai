<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";
import { getMenuContext, MenuState } from "../behaviors/menu.svelte";
import DropdownItem from "../molecules/DropdownItem.svelte";
import type { IconComponent } from "../props";
import DropdownMenu from "./DropdownMenu.svelte";

type DropdownSubmenuProps = {
  /** Text of the item opening the submenu. */
  label: string;
  /** Of the item opening the submenu. */
  icon?: IconComponent;
  disabled?: boolean;
  /** Whether clicking a submenu item leaves the dropdown open. Defaults to the parent menu's. */
  keepOpenOnClick?: boolean;
  /** Scrolls after some ten items. */
  compact?: boolean;
  /** Applied to the submenu panel, for its placement only. */
  class?: ClassValue;
  /** The submenu items, which can include nested `DropdownSubmenu`s. */
  children: Snippet;
};
const {
  label,
  icon,
  disabled = false,
  keepOpenOnClick,
  compact,
  class: extraClass,
  children,
}: DropdownSubmenuProps = $props();

const id = $props.id();
const menu = new MenuState({ id, parent: getMenuContext() });
</script>

<DropdownItem {icon} {disabled} submenu={menu}>{label}</DropdownItem>
<!-- Rendered inside the parent menu: nested popovers stay open together, and close with it -->
<DropdownMenu
  {menu}
  placement="right-start"
  {keepOpenOnClick}
  {compact}
  class={extraClass}
>
  {@render children()}
</DropdownMenu>
