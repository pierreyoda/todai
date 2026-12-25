<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import Icon from "#shared/ui/atoms/Icon.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconLockClosed from "#shared/ui/icons/IconLockClosed.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import ConfirmDialog from "#shared/ui/organisms/ConfirmDialog.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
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

<Inline>
  <Inline as="span" gap="xs" title={sharing.hint} role="status">
    <Icon
      icon={shared ? IconUsers : IconLockClosed}
      tone={shared ? "accent" : "neutral"}
    />
    <Text
      as="span"
      size="small"
      level="muted"
      tone={shared ? "accent" : undefined}
    >
      {sharing.label}
    </Text>
  </Inline>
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
</Inline>

<ConfirmDialog
  bind:show={stopping}
  title="Stop sharing this note?"
  confirmLabel="Stop sharing"
  cancelLabel="Keep sharing"
  onConfirm={() => void setShared(false)}
>
  <Text>
    Your next push removes it from the files of your team. You keep it here, as
    a private note.
  </Text>
  <Text>
    Your teammates can still have older copies of it. GitHub also keeps its
    previous versions, in the history of the repository and in its pull
    requests: whoever can read the repository can find them.
  </Text>
</ConfirmDialog>
