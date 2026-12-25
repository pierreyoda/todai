<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLFormAttributes } from "svelte/elements";
import type { Content, Space } from "../props";

/** The native attributes go to the form: its `id` is the `form` of a submit button out of it, e.g. at the end of a modal. */
export type FormProps = Omit<
  HTMLFormAttributes,
  "class" | "style" | "onsubmit"
> & {
  /** Its fields. */
  children?: Snippet;
  /** Not called while `pending`. The browser has already checked the native constraints of the fields. */
  onSubmit: (event: SubmitEvent) => unknown;
  /** While what it sends is being saved: it can't be sent again. */
  pending?: boolean;
  /** Why it couldn't be sent, or an `ErrorBanner` saying more about it. */
  error?: Content | null;
  /** Its buttons, one of which has the type `submit`: Enter in a text field then sends it too. */
  actions?: Snippet;
  /** Puts its buttons one under the other, on the whole width: for a small form. */
  stacked?: boolean;
  /** Between its fields. */
  gap?: Space;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLFormElement;
};
</script>

<script lang="ts">
  import ErrorBanner from "./ErrorBanner.svelte";

  let {
    children,
    onSubmit,
    pending = false,
    error,
    actions,
    stacked = false,
    gap = "lg",
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: FormProps = $props();

  const onsubmit = (event: SubmitEvent) => {
    event.preventDefault();
    // Nor does it reach the form around it, through a modal
    event.stopPropagation();
    if (!pending) onSubmit(event);
  };
</script>

<form
  bind:this={ref}
  {...rest}
  class={["form", `gap-size-${gap}`, extraClass]}
  aria-busy={pending || undefined}
  {onsubmit}
>
  {@render children?.()}
  {#if typeof error === "string"}
    {#if error}
      <ErrorBanner title={error} error={undefined} />
    {/if}
  {:else}
    {@render error?.()}
  {/if}
  {#if actions}
    <div class={["actions", stacked && "stacked"]}>{@render actions()}</div>
  {/if}
</form>

<style lang="postcss">
  @reference "../theme.css";

  .form {
    @apply flex min-w-0 flex-col;
  }

  .gap-size-xs {
    @apply gap-1;
  }
  .gap-size-sm {
    @apply gap-2;
  }
  .gap-size-md {
    @apply gap-3;
  }
  .gap-size-lg {
    @apply gap-4;
  }
  .gap-size-xl {
    @apply gap-6;
  }

  .actions {
    @apply flex flex-wrap items-center justify-end gap-2;
  }
  .stacked {
    @apply flex-col flex-nowrap items-stretch gap-3;
  }
</style>
