import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createSwitchWorkspaceMutation } from "../api/mutations";
import { PREVIOUS_VERSION } from "../model/previousVersion";
import type { Workspace } from "../model/types";

/**
 * Opens another workspace, or tells why it can't. The user stays on the current page, which then shows its data. Must be
 * called during component initialization.
 */
export const createWorkspaceSwitch = () => {
  const switchWorkspace = createSwitchWorkspaceMutation();
  return (picked: Workspace) => {
    if (picked.isActive || switchWorkspace.isPending) return;
    if (picked.previousSchema) {
      toasts.show(
        `Can't open “${picked.name}”: ${PREVIOUS_VERSION.description}`,
        { tone: "error" },
      );
      return;
    }
    if (!picked.available) {
      toasts.show(`Can't open “${picked.name}”: its database is missing`, {
        tone: "error",
      });
      return;
    }
    switchWorkspace.mutate(picked, {
      onError: () =>
        toasts.show(`Could not switch to “${picked.name}”`, { tone: "error" }),
    });
  };
};
