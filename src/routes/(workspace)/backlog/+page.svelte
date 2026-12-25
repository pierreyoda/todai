<script lang="ts">
import { createScopeTickets, type TicketScope } from "#domains/tickets";
import ScopeTickets from "#shell/ScopeTickets.svelte";

/** The incomplete tickets planned neither on a day nor in a sprint. */
const scope: TicketScope = { kind: "backlog" };
const scopeTickets = createScopeTickets(scope);
</script>

<ScopeTickets {scope} {scopeTickets} />
