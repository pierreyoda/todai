<script lang="ts">
import {
  needsUser,
  type Provider,
  type ProviderProblems,
  problemEntries,
} from "#core/integrations";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { linkProvider } from "../model/links";
import { describeProblem, statusesFetchedAt } from "../model/statuses";
import type { TicketLink } from "../model/types";

type LinkStatusesIndicatorProps = {
  /** Why providers couldn't be asked about the links' statuses. */
  problems: ProviderProblems;
  /** The links shown, for when their statuses are from. */
  links: readonly TicketLink[];
};
const { problems, links }: LinkStatusesIndicatorProps = $props();

const linksOf = (provider: Provider) =>
  links.filter((link) => linkProvider(link) === provider);

const described = $derived(
  problemEntries(problems).map(([provider, problem]) => ({
    provider,
    problem,
    ...describeProblem(provider, problem, statusesFetchedAt(linksOf(provider))),
  })),
);
</script>

<!-- At the end of the toolbar -->
<Inline as="span" role="status" gap="sm" class="ml-auto shrink-0">
  {#each described as { provider, problem, label, detail } (provider)}
    {@const attention = problem.kind !== "offline"}
    <!-- Fixed from the integrations settings, rather than by waiting -->
    <Chip
      size="sm"
      {label}
      title={detail}
      tone={attention ? "warning" : "neutral"}
      icon={attention ? IconExclamationTriangle : undefined}
      href={needsUser(problem) ? "/settings/integrations" : undefined}
      muted
    />
  {/each}
</Inline>
