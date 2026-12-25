<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createDiscardChangesMutation } from "../api/mutations";
import { openOnGitHub } from "../api/openOnGitHub";
import { syncStatusQueryOptions } from "../api/queries";
import { countOf } from "../model/changes";
import { syncWindows } from "../state/syncWindows.svelte";

/** Where the synchronization of the active workspace stands, on its team's page. */

const status = createQuery(() => syncStatusQueryOptions);
const discard = createDiscardChangesMutation({
  onSuccess: () => toasts.show("Changes given up: a backup has them"),
});
</script>

{#snippet pullRequest(url: string, label: string)}
  <a
    href={url}
    onclick={(event) => {
      event.preventDefault();
      openOnGitHub(url);
    }}>{label}</a
  >
{/snippet}

{#if status.isError}
  <ErrorBanner
    title="Could not tell where the synchronization stands"
    error={status.error}
  />
{:else if status.data}
  {@const { proposal, conflicts, incorrect, toPush, inReview, lastPulledAt } =
    status.data}
  <section class="sync" aria-label="Synchronization">
    <dl class="details">
      <dt>Last pull</dt>
      <dd>{lastPulledAt ? formatDateTime(lastPulledAt) : "Never"}</dd>
      <dt>To push</dt>
      <dd>{toPush > 0 ? countOf(toPush, "changed item") : "Nothing"}</dd>
      {#if proposal?.state === "open"}
        <dt>In review</dt>
        <dd>
          {countOf(inReview, "changed item")}, in
          {@render pullRequest(proposal.url, "your pull request")}
        </dd>
      {/if}
    </dl>

    {#if proposal?.state === "open" && proposal.isOutdated}
      <div class="notice" role="status">
        <p class="notice-title">Your pull request is out of date</p>
        <p>
          Your team changed the same items since. Push again to update it.
        </p>
      </div>
    {:else if proposal?.state === "closed"}
      <div class="notice" role="status">
        <p class="notice-title">
          {@render pullRequest(proposal.url, "Your pull request")} was closed
          without being merged
        </p>
        <p>
          Your changes are still here. Push them again, or give them up: its
          items get your team's version, and those that your team doesn't have
          are deleted. A backup is made first.
        </p>
        <div>
          <ConfirmButton
            variant="secondary"
            size="sm"
            disabled={discard.isPending}
            onclick={() => discard.mutate()}
          >
            Give up the changes
          </ConfirmButton>
        </div>
      </div>
    {/if}
    {#if discard.isError}
      <ErrorBanner
        title="Could not give up the changes"
        error={discard.error}
        onDismiss={() => discard.reset()}
      />
    {/if}
    {#if conflicts > 0}
      <div class="notice" role="status">
        <p class="notice-title">{countOf(conflicts, "conflict")} to resolve</p>
        <p>You and your team changed the same things.</p>
        <div>
          <Button size="sm" onclick={() => syncWindows.open("conflicts")}>
            Resolve…
          </Button>
        </div>
      </div>
    {/if}
    {#if incorrect.length > 0}
      <div class="notice" role="status">
        <p class="notice-title">
          {countOf(incorrect.length, "incorrect file")} ignored
        </p>
        <p>
          todai can't read these files of the team's folder. It never replaces
          them: fix them on GitHub, then pull again.
        </p>
        <ul class="files">
          {#each incorrect as { path, cause } (path)}
            <li>
              <code>{path}</code>
              <span>{cause}</span>
            </li>
          {/each}
        </ul>
      </div>
    {/if}

    <div class="actions">
      <Button size="sm" onclick={() => syncWindows.open("pull")}>Pull</Button>
      <Button
        variant="secondary"
        size="sm"
        onclick={() => syncWindows.open("push")}
      >
        Push…
      </Button>
    </div>
  </section>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .sync {
    @apply flex flex-col gap-4 border-t border-white/5 pt-4;
  }

  a {
    @apply font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
  }

  /* As the team's */
  .details {
    @apply grid grid-cols-[7.5rem_minmax(0,1fr)] gap-x-3 gap-y-1 text-[13px]/5;

    dt {
      @apply text-slate-400;
    }

    dd {
      @apply truncate text-white;
    }
  }

  .notice {
    @apply flex flex-col gap-1.5 rounded-lg bg-amber-400/8 p-3 text-[13px]/5 text-slate-300 ring-1 ring-amber-400/30;
  }

  .notice-title {
    @apply text-sm/5 font-medium text-white;
  }

  .files {
    @apply flex max-h-48 flex-col gap-2 overflow-y-auto pt-1;

    li {
      @apply flex flex-col;
    }

    code {
      @apply font-mono text-xs/5 wrap-anywhere text-white;
    }
  }

  .actions {
    @apply flex items-center gap-2;
  }
</style>
