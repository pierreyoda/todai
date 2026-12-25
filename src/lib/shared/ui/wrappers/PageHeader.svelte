<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content } from "../props";

/** The native attributes go to its element. */
export type PageHeaderProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "title"
> & {
  title: Content;
  /** What the page is for, under its title. */
  subtitle?: Content;
  /** The page it was opened from. */
  back?: { href: string; label: string };
  /** After the title, on its line: e.g. a state, or a date. */
  meta?: Content;
  /** On the right. */
  actions?: Snippet;
  /** Under the title, on a line that wraps: e.g. some dates and counts. */
  details?: Snippet;
  /** On the left of the title and its details, e.g. a chart of the progress. */
  aside?: Snippet;
  /** Under all of it. */
  children?: Snippet;
  /** With its own padding and a line under it: for a page without padding, whose content is under this line. */
  divided?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { afterNavigate } from "$app/navigation";
  import { navigating } from "$app/state";
  import Button from "../atoms/Button.svelte";
  import Heading from "../atoms/Heading.svelte";
  import Text from "../atoms/Text.svelte";
  import IconChevronLeft from "../icons/IconChevronLeft.svelte";

  /**
   * The top of a page. After a change of page the focus goes to its title: screen readers tell where the user is, and
   * Tab goes on from there.
   */
  const {
    title,
    subtitle,
    back,
    meta,
    actions,
    details,
    aside,
    children,
    divided = false,
    class: extraClass,
    ...rest
  }: PageHeaderProps = $props();

  let heading = $state<HTMLElement>();

  /** Unless something has the focus already: a field with `autofocus`, or what the user went to meanwhile. */
  const focusTitle = () => {
    const { activeElement, body } = document;
    if (activeElement && activeElement !== body) return;
    heading?.focus({ preventScroll: true });
  };

  // Once SvelteKit gave the focus to the field with `autofocus`, if any. Not when only the query of the address changes
  afterNavigate(({ from, to }) => {
    if (from?.url.pathname !== to?.url.pathname) focusTitle();
  });

  // Shown later than its page, e.g. once its data is loaded: after the fields that take the focus themselves
  onMount(() => {
    if (navigating.to) return;
    const timer = setTimeout(focusTitle);
    return () => clearTimeout(timer);
  });
</script>

<header {...rest} class={["page-header", divided && "divided", extraClass]}>
  <div class={["top", aside && "with-aside"]}>
    {@render aside?.()}
    <div class="main">
      <div class="line">
        {#if back}
          <Button
            variant="ghost"
            size="sm"
            icon={IconChevronLeft}
            href={back.href}
            class="-ml-2"
          >
            {back.label}
          </Button>
        {/if}
        <div class="titles">
          <div class="title">
            <Heading
              bind:ref={heading}
              level={1}
              truncate
              tabindex={-1}
              title={typeof title === "string" ? title : undefined}
            >
              {#if typeof title === "string"}{title}{:else}{@render title()}{/if}
            </Heading>
            {#if typeof meta === "string"}
              <Text as="span" level="muted">{meta}</Text>
            {:else}
              {@render meta?.()}
            {/if}
          </div>
          {#if typeof subtitle === "string"}
            <Text level="muted">{subtitle}</Text>
          {:else}
            {@render subtitle?.()}
          {/if}
        </div>
        {#if actions}
          <div class="actions">{@render actions()}</div>
        {/if}
      </div>
      {#if details}
        <div class="details">{@render details()}</div>
      {/if}
    </div>
  </div>
  {@render children?.()}
</header>

<style lang="postcss">
  @reference "../theme.css";

  .page-header {
    @apply @container flex shrink-0 flex-col gap-2;
  }

  .divided {
    @apply border-b border-line-subtle px-6 pt-5 pb-4;
  }

  .top {
    @apply flex items-center gap-6;
  }

  .main {
    @apply flex min-w-0 flex-1 flex-col gap-2;
  }

  .line {
    @apply flex flex-wrap items-start gap-x-3 gap-y-2;
  }

  /* As high as the actions, for the title to be in the middle of them */
  .titles {
    @apply flex min-w-0 flex-1 basis-64 flex-col gap-1;
  }

  .title {
    @apply flex min-h-7 min-w-0 items-center gap-3;
  }

  .actions {
    @apply ml-auto flex flex-wrap items-center gap-2;
  }

  .details {
    @apply flex flex-wrap items-center gap-x-6 gap-y-1;
  }

  /* Smaller in a narrow window, with the actions under the title: it would be cut otherwise */
  .with-aside {
    @apply @max-[40rem]:items-start @max-[40rem]:gap-5 @max-[40rem]:[--chart-size:--spacing(18)];

    .titles {
      @apply @max-[40rem]:basis-full;
    }

    .actions {
      @apply @max-[40rem]:ml-0;
    }
  }
</style>
