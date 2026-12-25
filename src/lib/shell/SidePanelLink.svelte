<script lang="ts">
import NavItem, {
  type NavItemProps,
} from "#shared/ui/molecules/NavItem.svelte";
import { resolve } from "$app/paths";
import { page } from "$app/state";
import type { RouteId } from "$app/types";

/** A page that doesn't need parameters, so it can be linked to as is. */
type StaticRouteId = Exclude<RouteId, `${string}[${string}`>;

type SidePanelLinkProps = Pick<
  NavItemProps,
  "label" | "icon" | "hint" | "nested" | "items" | "indicator" | "indicatorTone"
> & {
  routeId: StaticRouteId;
  /** Whether it's also current on its sub-pages, e.g. the calendar's on a day's note opened from it. */
  currentOnSubPages?: boolean;
};
const {
  routeId,
  currentOnSubPages = false,
  ...item
}: SidePanelLinkProps = $props();

/** Without the groups organizing the routes (e.g. `(workspace)`), as their URLs are. */
const withoutGroups = (id: string) => id.replace(/\/\([^/]+\)/g, "") || "/";

const current = $derived.by(() => {
  const id = withoutGroups(page.route.id ?? "/");
  const linked = withoutGroups(routeId);
  return id === linked || (currentOnSubPages && id.startsWith(`${linked}/`));
});
</script>

<NavItem {...item} href={resolve(routeId)} {current} />
