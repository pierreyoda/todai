<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ButtonProps } from "../atoms/Button.svelte";
import type { Placement } from "../behaviors/positioning";

/** Those of `Button` are for its main action, except `variant`, `size` and `disabled`, which are for both. */
export type SplitButtonProps = Omit<ButtonProps, "iconEnd"> & {
  /** The alternatives: some `DropdownItem`. */
  menu: Snippet;
  menuLabel?: string;
  placement?: Placement;
};
</script>

<script lang="ts">
  import Button from "../atoms/Button.svelte";
  import IconChevronDown from "../icons/IconChevronDown.svelte";
  import ButtonGroup from "../molecules/ButtonGroup.svelte";
  import DropdownTrigger from "../molecules/DropdownTrigger.svelte";
  import Dropdown from "./Dropdown.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";

  /** A main action, with its alternatives in a menu, which closes once one is picked. */
  let {
    children,
    variant = "primary",
    size = "md",
    disabled = false,
    pending = false,
    menu,
    menuLabel = "Other actions",
    placement = "bottom-end",
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: SplitButtonProps = $props();
</script>

<Dropdown>
  <span class={["split", variant, extraClass]}>
    <ButtonGroup attached>
      <Button {...rest} {variant} {size} {disabled} {pending} bind:ref>
        {@render children?.()}
      </Button>
      <DropdownTrigger>
        {#snippet children(trigger)}
          <Button
            {variant}
            {size}
            disabled={disabled || pending}
            icon={IconChevronDown}
            aria-label={menuLabel}
            {...trigger}
          />
        {/snippet}
      </DropdownTrigger>
    </ButtonGroup>
  </span>
  <DropdownMenu {placement} keepOpenOnClick={false}>
    {@render menu()}
  </DropdownMenu>
</Dropdown>

<style lang="postcss">
  @reference "../theme.css";

  .split {
    @apply inline-flex max-w-full;
    :global(button[aria-haspopup]) {
      @apply px-1.5;
    }
  }

  /* The secondary ones have a border between them, and the ghost ones nothing */
  .primary,
  .danger {
    :global(button[aria-haspopup]) {
      border-left-color: color-mix(
        in oklab,
        var(--color-content-on-solid) 35%,
        transparent
      );
    }
  }
</style>
