<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import IconLockClosed from "#shared/ui/icons/IconLockClosed.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { createShareNoteMutation } from "../api/mutations";
import { notePublishedQueryOptions } from "../api/queries";
import { describeSharing } from "../model/sharing";

/** Whether the user shares a note with their team, and the button to change it: only for a workspace that has one. */
type NoteSharingProps = {
  day: Day;
  shared: boolean;
  /** Whether there's nothing to share yet. */
  blank: boolean;
  /** Saves what's written, before sharing it: whether it's saved. */
  save: () => Promise<boolean>;
};
const { day, shared, blank, save }: NoteSharingProps = $props();

const published = createQuery(() => notePublishedQueryOptions(day));
const share = createShareNoteMutation();

const sharing = $derived(
  describeSharing({ shared, published: published.data ?? false }),
);
let stopping = $state(false);

const setShared = async (shared: boolean) => {
  stopping = false;
  // Else, there may be no note to share yet
  if (await save()) share.mutate({ day, shared });
};

const stop = () => {
  // Nobody has it yet, as far as todai knows
  if (published.data === false) void setShared(false);
  else stopping = true;
};
</script>

<div class="sharing">
  <span class={["state", shared && "shared"]} title={sharing.hint} role="status">
    {#if shared}
      <IconUsers />
    {:else}
      <IconLockClosed />
    {/if}
    {sharing.label}
  </span>
  {#if shared}
    <Button variant="secondary" size="xs" disabled={share.isPending} onclick={stop}>
      Stop sharing
    </Button>
  {:else}
    <Button
      variant="secondary"
      size="xs"
      disabled={blank || share.isPending}
      title={blank ? "Write something to share first" : undefined}
      onclick={() => setShared(true)}
    >
      Share
    </Button>
  {/if}
</div>

<Modal bind:show={stopping}>
  {#snippet header()}
    Stop sharing this note?
  {/snippet}
  <div class="content">
    <p>
      Your next push removes it from the files of your team. You keep it here, as
      a private note.
    </p>
    <p>
      Your teammates can still have older copies of it. GitHub also keeps its
      previous versions, in the history of the repository and in its pull
      requests: whoever can read the repository can find them.
    </p>
  </div>
  {#snippet actions()}
    <Button variant="secondary" onclick={() => (stopping = false)}>
      Keep sharing
    </Button>
    <Button onclick={() => setShared(false)}>Stop sharing</Button>
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .sharing {
    @apply flex shrink-0 items-center gap-2;
  }

  .state {
    @apply flex items-center gap-1.5 text-xs text-slate-400;

    &.shared {
      @apply text-pink-300;
    }
  }

  .content {
    @apply flex flex-col gap-3 text-sm/6 text-slate-300;
  }
</style>
