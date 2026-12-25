<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createPushMutation } from "../api/mutations";
import { openOnGitHub } from "../api/openOnGitHub";
import {
  pushPreviewQueryOptions,
  syncStatusQueryOptions,
} from "../api/queries";
import { byState, countOf } from "../model/changes";
import type { PushOutcome } from "../model/types";
import { syncWindows } from "../state/syncWindows.svelte";
import { createTeamMembers } from "../state/teamMembers.svelte";
import PushedChanges from "./PushedChanges.svelte";

/** What a push would publish, and whether to merge it at once: asked at each push. */
type PushModalProps = {
  show: boolean;
};
let { show = $bindable() }: PushModalProps = $props();

const formId = $props.id();
const members = createTeamMembers();
const teammates = $derived(
  members.all.filter(({ login }) => !members.isMe(login)),
);
const status = createQuery(() => syncStatusQueryOptions);
const preview = createQuery(() => pushPreviewQueryOptions);
const changes = $derived(byState(preview.data ?? []));
const proposal = $derived(status.data?.proposal);
const isOpen = $derived(proposal?.state === "open");
/** The changes that aren't in the open pull request, or not anymore. */
const newCount = $derived(changes.toPush.length + changes.undone.length);

let merge = $state(true);
let reviewers = $state<readonly string[]>([]);
/** That merging also merges what's in review, which the user may not think of when pushing something else. */
let confirmed = $state(false);
const needsConfirmation = $derived(
  merge && isOpen && newCount > 0 && changes.inReview.length > 0,
);

/** Once pushed, if it's still to be merged. */
let proposed = $state<Extract<PushOutcome, { kind: "proposed" }> | null>(null);
const push = createPushMutation({
  onSuccess: (outcome) => {
    switch (outcome.kind) {
      case "conflicts":
        syncWindows.open("conflicts");
        return;
      case "proposed":
        proposed = outcome;
        return;
      case "merged":
        toasts.show(
          outcome.files > 0
            ? `${countOf(outcome.files, "changed item")} shared with your team`
            : "Nothing left to review: the pull request is closed",
        );
        break;
      case "nothingToPush":
        toasts.show("Nothing to push");
        break;
    }
    show = false;
  },
});

const isEmpty = $derived(!!preview.data && preview.data.length === 0);
/** Whether there's something to do with the open pull request, if nothing is new: merging it, or asking for reviews. */
const hasPurpose = $derived(
  newCount > 0 || (isOpen && (merge || reviewers.length > 0)),
);
const ready = $derived(
  !push.isPending &&
    preview.isSuccess &&
    status.data?.conflicts === 0 &&
    hasPurpose &&
    (!needsConfirmation || confirmed),
);
const submitLabel = $derived.by(() => {
  if (push.isPending) return merge ? "Merging…" : "Pushing…";
  if (merge) return newCount > 0 ? "Push and merge" : "Merge";
  return newCount > 0 ? "Push for review" : "Ask for a review";
});

const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
  if (ready) push.mutate({ merge, reviewers: merge ? [] : reviewers });
};
</script>

<Modal bind:show onCloseRequest={() => !push.isPending}>
  {#snippet header()}
    {proposed ? "In review" : "Push"}
  {/snippet}
  {#if proposed}
    {@const { url, refusal, files } = proposed}
    <div class="body">
      <p class="text">
        Your team gets {countOf(files, "changed item")} once the pull request
        is merged. Until then, your next pushes update it.
      </p>
      {#if refusal}
        <div class="notice" role="alert">
          <p class="notice-title">
            {merge
              ? "GitHub didn't merge it"
              : "The reviewers couldn't be asked"}
          </p>
          <p>{refusal}</p>
        </div>
      {/if}
      <div>
        <Button variant="secondary" size="sm" onclick={() => openOnGitHub(url)}>
          Open the pull request
        </Button>
      </div>
    </div>
  {:else if preview.isError || status.isError}
    <ErrorBanner
      title="Could not tell what to push"
      error={preview.error ?? status.error}
    />
  {:else if !preview.data || !status.data}
    <p class="text" role="status">Looking for your changes…</p>
  {:else if status.data.conflicts > 0}
    <p class="text">
      You and your team changed the same things. Choose what to keep first:
      nothing is pushed until then.
    </p>
  {:else if isEmpty && !isOpen}
    <p class="text">Your team already has everything in this workspace.</p>
  {:else}
    <form id={formId} class="body" {onsubmit}>
      {#if proposal?.state === "closed"}
        <div class="notice" role="status">
          <p class="notice-title">
            Your last pull request was closed without being merged
          </p>
          <p>
            Pushing opens another one with the same changes. To give them up
            instead, see your team's page.
          </p>
        </div>
      {:else if proposal?.isOutdated}
        <div class="notice" role="status">
          <p class="notice-title">Your pull request is out of date</p>
          <p>Your team changed the same items since: pushing updates it.</p>
        </div>
      {/if}

      <PushedChanges title="To push" changes={changes.toPush} />
      <PushedChanges
        title="Undone since, to remove from your pull request"
        changes={changes.undone}
      />
      <PushedChanges title="Already in review" changes={changes.inReview} />

      <fieldset class="modes" disabled={push.isPending}>
        <legend class="label">Then</legend>
        <label class={["mode", merge && "picked"]}>
          <input type="radio" value={true} bind:group={merge} />
          <span>
            <span class="mode-name">Merge now</span>
            <span class="mode-description">
              Your team gets it with its next pull.
            </span>
          </span>
        </label>
        <label class={["mode", !merge && "picked"]}>
          <input type="radio" value={false} bind:group={merge} />
          <span>
            <span class="mode-name">Request a review</span>
            <span class="mode-description">
              It waits in a pull request, until someone merges it.
            </span>
          </span>
        </label>
      </fieldset>

      {#if !merge && teammates.length > 0}
        <fieldset class="reviewers" disabled={push.isPending}>
          <legend class="label">Reviewers (optional)</legend>
          {#each teammates as { login } (login)}
            <FieldCheckbox
              color="pink"
              label={members.nameOf(login)}
              bind:checked={() => reviewers.includes(login), (asked) => {
                reviewers = asked
                  ? [...reviewers, login]
                  : reviewers.filter((other) => other !== login);
              }}
            />
          {/each}
        </fieldset>
      {/if}
      {#if needsConfirmation}
        <FieldCheckbox
          color="pink"
          label={`Also merge the ${countOf(changes.inReview.length, "change")} in review`}
          description="They're in the same pull request: they can't be merged apart."
          bind:checked={confirmed}
        />
      {/if}
      {#if push.isError}
        <ErrorBanner
          title="Could not push"
          error={push.error}
          onDismiss={() => push.reset()}
        />
      {/if}
    </form>
  {/if}
  {#snippet actions()}
    <Button
      variant="ghost"
      disabled={push.isPending}
      onclick={() => (show = false)}
    >
      {proposed || (isEmpty && !isOpen) ? "Close" : "Cancel"}
    </Button>
    {#if (status.data?.conflicts ?? 0) > 0}
      <Button onclick={() => syncWindows.open("conflicts")}>
        Resolve the conflicts
      </Button>
    {:else if !proposed && preview.data && (!isEmpty || isOpen)}
      <Button type="submit" form={formId} disabled={!ready}>
        {submitLabel}
      </Button>
    {/if}
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .body {
    @apply flex flex-col gap-4;
  }

  .text {
    @apply text-sm/6 text-slate-300;
  }

  .notice {
    @apply flex flex-col gap-1 rounded-lg bg-amber-400/8 p-3 text-[13px]/5 text-slate-300 ring-1 ring-amber-400/30;
  }

  .notice-title {
    @apply text-sm/5 font-medium text-white;
  }

  .modes {
    @apply m-0 flex flex-col gap-2 border-0 p-0;
  }

  .reviewers {
    @apply m-0 flex max-h-40 flex-col gap-2 overflow-y-auto border-0 p-0;
  }

  /* As the fields' labels */
  .label {
    @apply mb-1.5 p-0 text-sm/5 font-medium text-slate-300;
  }

  .mode {
    @apply flex cursor-pointer items-center gap-3 rounded-lg px-3 py-2 ring-1 ring-white/10 transition-colors hover:bg-white/5;

    &.picked {
      @apply bg-white/6 ring-pink-400/60;
    }

    input {
      @apply size-4 shrink-0 accent-pink-500 dark:scheme-dark;
    }
  }

  .mode-name {
    @apply block text-sm/5 font-medium text-white;
  }

  .mode-description {
    @apply block text-[13px]/5 text-slate-400;
  }
</style>
