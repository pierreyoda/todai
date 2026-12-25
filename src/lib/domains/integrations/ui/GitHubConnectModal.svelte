<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { untrack } from "svelte";
import { openLink } from "#domains/tickets";
import type { Workspace } from "#domains/workspaces";
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import Code from "#shared/ui/atoms/Code.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldRadio from "#shared/ui/molecules/FieldRadio.svelte";
import Steps from "#shared/ui/molecules/Steps.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import type { Content } from "#shared/ui/props.ts";
import Card from "#shared/ui/wrappers/Card.svelte";
import {
  createConnectGitHubMutation,
  createRefindGhMutation,
} from "../api/mutations";
import { ghStatusQueryOptions } from "../api/queries";
import { preselectedGhAccount } from "../model/connection";

type GitHubConnectModalProps = {
  /** Bindable. */
  show: boolean;
  workspace: Workspace;
};
let { show = $bindable(), workspace }: GitHubConnectModalProps = $props();

/** Where the GitHub CLI is presented. */
const GH_URL = "https://cli.github.com";

const formId = $props.id();
const ghStatus = createQuery(() => ghStatusQueryOptions);
const refind = createRefindGhMutation();
const connect = createConnectGitHubMutation();

const accounts = $derived(ghStatus.data?.accounts ?? []);
const signedIn = $derived(accounts.filter((account) => account.signedIn));

const options = $derived(
  accounts.map(({ login, signedIn }) => ({
    value: login,
    label: login,
    disabled: !signedIn,
  })),
);

/** The login of the account to connect. */
let picked = $state<string | null>(null);
// Fresh each time it's opened: `gh auth login` may have been run since
$effect(() => {
  if (!show) return;
  untrack(() => {
    connect.reset();
    refind.reset();
    ghStatus.refetch();
  });
});
// Preselected each time it's opened, once the accounts are known, and again if the picked one isn't available anymore
$effect(() => {
  if (!show) {
    picked = null;
    return;
  }
  const preselected = preselectedGhAccount(accounts, workspace.githubLogin);
  untrack(() => {
    if (!signedIn.some((account) => account.login === picked)) {
      picked = preselected?.login ?? null;
    }
  });
});

const onSubmit = () => {
  if (!picked || connect.isPending) return;
  connect.mutate(
    { workspace, login: picked },
    { onSuccess: () => (show = false) },
  );
};
</script>

{#snippet installStep()}
  Install it: <Code>brew install gh</Code>, or see
  <Link
    href={GH_URL}
    onclick={(event) => {
      event.preventDefault();
      openLink(GH_URL);
    }}>cli.github.com</Link
  >
{/snippet}

{#snippet signInStep()}
  Sign in, in a terminal: <Code>gh auth login</Code>
{/snippet}

{#snippet setup(title: string, items: readonly Content[])}
  <Card padding="md">
    <Text level="strong" weight="medium">{title}</Text>
    <Steps {items} />
  </Card>
{/snippet}

<Modal title="Connect GitHub to {workspace.name}" bind:show>
  <Text level="muted">
    For this workspace only, through an account of the GitHub CLI (<Code
      >gh</Code
    >). todai only reads pull requests and issues, and stores no token: it asks
    <Code>gh</Code> for the account's when needed.
  </Text>

  {#if ghStatus.data === undefined}
    {#if ghStatus.isError}
      <ErrorBanner title="Could not ask the GitHub CLI" error={ghStatus.error} />
    {:else}
      <LoadingState size="sm" label="Looking for the GitHub CLI…" />
    {/if}
  {:else if ghStatus.data.path === null}
    {@render setup("The GitHub CLI isn't installed", [
      installStep,
      signInStep,
      "Check again",
    ])}
  {:else if signedIn.length === 0}
    {@render setup(
      "The GitHub CLI isn't signed in to any account on github.com",
      [signInStep, "Check again"],
    )}
  {:else}
    <Form id={formId} pending={connect.isPending} {onSubmit}>
      <FieldRadio
        label="Account"
        variant="card"
        {options}
        bind:value={picked}
        hint={ghPath}
      >
        {#snippet trailing(_, index)}
          {@const account = accounts[index]}
          {#if !account.signedIn}
            <Badge size="sm" variant="outline" tone="warning">
              Signed out: run gh auth login
            </Badge>
          {:else if account.active}
            <Badge size="sm" variant="outline">Default in gh</Badge>
          {/if}
        {/snippet}
      </FieldRadio>
    </Form>
  {/if}

  {#if refind.isError}
    <ErrorBanner
      title="Could not ask the GitHub CLI"
      error={refind.error}
      onDismiss={() => refind.reset()}
    />
  {/if}
  {#if connect.isError}
    <ErrorBanner
      title="Could not connect to GitHub"
      error={connect.error}
      onDismiss={() => connect.reset()}
    />
  {/if}
  {#snippet actions()}
    <Button variant="ghost" onclick={() => (show = false)}>Cancel</Button>
    {#if signedIn.length > 0}
      <Button
        type="submit"
        form={formId}
        disabled={!picked}
        pending={connect.isPending}
      >
        Connect
      </Button>
    {:else}
      <Button
        pending={refind.isPending || ghStatus.isFetching}
        onclick={() => refind.mutate()}
      >
        Check again
      </Button>
    {/if}
  {/snippet}
</Modal>

{#snippet ghPath()}
  GitHub CLI at <Code wrap>{ghStatus.data?.path}</Code>
{/snippet}
