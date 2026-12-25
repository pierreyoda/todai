<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content } from "../props";

export type WizardStep = {
  id: string;
  title: string;
  /** Under its title. */
  hint?: string;
};

/** The native attributes go to its element. */
export type WizardProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  steps: readonly WizardStep[];
  /** Bindable: the index of the step shown. */
  current?: number;
  /** The fields of a step. */
  children: Snippet<[step: WizardStep]>;
  /** Whether the step shown is filled in. */
  canContinue?: boolean;
  /** Before the next step, e.g. to check this one: it stays if this returns or resolves to `false`. */
  onContinue?: (step: WizardStep) => unknown;
  /** Once the last step is sent. */
  onFinish: () => unknown;
  /** While something is being checked or saved. */
  pending?: boolean;
  /** As the one of `Form`. */
  error?: Content | null;
  /** Its name, for screen readers. */
  label: string;
  backLabel?: string;
  continueLabel?: string;
  finishLabel?: string;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import { tick } from "svelte";
  import Button from "../atoms/Button.svelte";
  import Heading from "../atoms/Heading.svelte";
  import Icon from "../atoms/Icon.svelte";
  import Pressable from "../atoms/Pressable.svelte";
  import Text from "../atoms/Text.svelte";
  import IconCheckCircle from "../icons/IconCheckCircle.svelte";
  import Form from "./Form.svelte";

  /** A form with some steps, one at a time: Enter in a text field goes to the next one. */
  let {
    steps,
    current = $bindable(0),
    children,
    canContinue = true,
    onContinue,
    onFinish,
    pending = false,
    error,
    label,
    backLabel = "Back",
    continueLabel = "Continue",
    finishLabel = "Finish",
    class: extraClass,
    ...rest
  }: WizardProps = $props();

  const id = $props.id();
  const step = $derived(steps[current]);
  const isLast = $derived(current === steps.length - 1);
  /** While `onContinue` is answering. */
  let checking = $state(false);
  const busy = $derived(pending || checking);

  const goTo = async (index: number) => {
    current = index;
    // The title of the step is read, then Tab goes to its first field
    await tick();
    document.getElementById(`${id}-title`)?.focus();
  };

  const submit = async () => {
    if (!canContinue || busy) return;
    const from = current;
    checking = true;
    try {
      if ((await onContinue?.(step)) === false) return;
      if (isLast) await onFinish();
      // Unless it went elsewhere meanwhile
      else if (current === from) await goTo(from + 1);
    } finally {
      checking = false;
    }
  };
</script>

<section {...rest} class={["wizard", extraClass]} aria-label={label}>
  <ol class="steps">
    {#each steps as { id: stepId, title }, index (stepId)}
      <li
        class={["step", index < current && "done", index === current && "current"]}
        aria-current={index === current ? "step" : undefined}
      >
        {#if index < current}
          <Pressable
            shape="pill"
            class="-mx-1.5"
            disabled={busy}
            onclick={() => goTo(index)}
          >
            <Icon icon={IconCheckCircle} size="md" tone="success" />
            <Text as="span" size="small">{title}</Text>
          </Pressable>
        {:else}
          <span class="mark" aria-hidden="true">{index + 1}</span>
          <Text
            as="span"
            size="small"
            level={index === current ? "strong" : "muted"}
            weight={index === current ? "medium" : undefined}
          >
            {title}
          </Text>
        {/if}
      </li>
    {/each}
  </ol>
  {#if step}
    <Form onSubmit={submit} pending={busy} {error}>
      <div class="titles">
        <Heading level={3} size="title" id={`${id}-title`} tabindex={-1}>
          {step.title}
        </Heading>
        {#if step.hint}
          <Text level="muted">{step.hint}</Text>
        {/if}
      </div>
      {#key step.id}
        {@render children(step)}
      {/key}
      {#snippet actions()}
        {#if current > 0}
          <Button
            variant="ghost"
            disabled={busy}
            onclick={() => goTo(current - 1)}
          >
            {backLabel}
          </Button>
        {/if}
        <Button type="submit" pending={busy} disabled={!canContinue}>
          {isLast ? finishLabel : continueLabel}
        </Button>
      {/snippet}
    </Form>
  {/if}
</section>

<style lang="postcss">
  @reference "../theme.css";

  .wizard {
    @apply flex min-w-0 flex-col gap-6;
  }

  .steps {
    @apply flex flex-wrap items-center gap-x-2 gap-y-1;
  }

  .step {
    @apply flex min-h-6 items-center gap-1.5;
    /* A line between two steps */
    &:not(:last-child)::after {
      @apply ml-1 h-px w-6 bg-line-strong content-[""];
    }
  }

  .mark {
    @apply grid size-5 place-items-center rounded-full border border-line-strong text-caption font-semibold text-content-muted tabular-nums;
    .current > & {
      @apply border-accent text-accent;
    }
  }

  .titles {
    @apply flex flex-col gap-1;
  }
</style>
