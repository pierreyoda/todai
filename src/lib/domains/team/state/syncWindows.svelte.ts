export type SyncWindow = "pull" | "push" | "conflicts";

/**
 * The synchronization's window that's open, whatever opened it (the side panel, the team's page): `SyncWindows` shows
 * it. Pulling is one too, as the user must not edit meanwhile what the pull changes.
 */
class SyncWindowsState {
  current = $state<SyncWindow | null>(null);

  open = (window: SyncWindow) => {
    this.current = window;
  };
  close = () => {
    this.current = null;
  };
}

export const syncWindows = new SyncWindowsState();
