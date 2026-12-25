<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldRadio from "#shared/ui/molecules/FieldRadio.svelte";
import FieldSet from "#shared/ui/molecules/FieldSet.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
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

const MODES = [
  {
    value: true,
    label: "Merge now",
    description: "Your team gets it with its next pull.",
  },
  {
    value: false,
    label: "Request a review",
    description: "It waits in a pull request, until someone merges it.",
  },
];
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
  preview.isSuccess &&
    status.data?.conflicts === 0 &&
    hasPurpose &&
    (!needsConfirmation || confirmed),
);
const submitLabel = $derived.by(() => {
  if (merge) return newCount > 0 ? "Push and merge" : "Merge";
  return newCount > 0 ? "Push for review" : "Ask for a review";
});

const onSubmit = () => {
  if (ready) push.mutate({ merge, reviewers: merge ? [] : reviewers });
};
</script>

<Modal
  title={proposed ? "In review" : "Push"}
  bind:show onCloseRequest={() => !push.isPending}>
  {#if proposed}
    {@const { url, refusal, files } = proposed}
    <Text>
      Your team gets {countOf(files, "changed item")} once the pull request is
      merged. Until then, your next pushes update it.
    </Text>
    {#if refusal}
      <InlineMessage
        tone="warning"
        role="alert"
        title={merge
          ? "GitHub didn't merge it"
          : "The reviewers couldn't be asked"}
      >
        {refusal}
      </InlineMessage>
    {/if}
    <Button
      variant="secondary"
      size="sm"
      class="self-start"
      onclick={() => openOnGitHub(url)}
    >
      Open the pull request
    </Button>
  {:else if preview.isError || status.isError}
    <ErrorBanner
      title="Could not tell what to push"
      error={preview.error ?? status.error}
    />
  {:else if !preview.data || !status.data}
    <LoadingState size="sm" label="Looking for your changes…" />
  {:else if status.data.conflicts > 0}
    <Text>
      You and your team changed the same things. Choose what to keep first:
      nothing is pushed until then.
    </Text>
  {:else if isEmpty && !isOpen}
    <Text>Your team already has everything in this workspace.</Text>
  {:else}
    <Form id={formId} pending={push.isPending} {onSubmit}>
      {#if proposal?.state === "closed"}
        <InlineMessage
          tone="warning"
          title="Your last pull request was closed without being merged"
        >
          Pushing opens another one with the same changes. To give them up
          instead, see your team's page.
        </InlineMessage>
      {:else if proposal?.isOutdated}
        <InlineMessage tone="warning" title="Your pull request is out of date">
          Your team changed the same items since: pushing updates it.
        </InlineMessage>
      {/if}

      <PushedChanges title="To push" changes={changes.toPush} />
      <PushedChanges
        title="Undone since, to remove from your pull request"
        changes={changes.undone}
      />
      <PushedChanges title="Already in review" changes={changes.inReview} />

      <FieldRadio
        label="Then"
        variant="card"
        disabled={push.isPending}
        options={MODES}
        bind:value={merge}
      />

      {#if !merge && teammates.length > 0}
        <FieldSet legend="Reviewers (optional)" disabled={push.isPending}>
          <!-- The padding is for the outlines, which would be cut -->
          <ScrollArea padding="xs" class="-m-1 max-h-40">
            <Stack>
              {#each teammates as { login } (login)}
                <FieldCheckbox
                  label={members.nameOf(login)}
                  bind:checked={() => reviewers.includes(login), (asked) => {
                    reviewers = asked
                      ? [...reviewers, login]
                      : reviewers.filter((other) => other !== login);
                  }}
                />
              {/each}
            </Stack>
          </ScrollArea>
        </FieldSet>
      {/if}
      {#if needsConfirmation}
        <FieldCheckbox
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
    </Form>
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
      <Button
        type="submit"
        form={formId}
        disabled={!ready}
        pending={push.isPending}
      >
        {submitLabel}
      </Button>
    {/if}
  {/snippet}
</Modal>
