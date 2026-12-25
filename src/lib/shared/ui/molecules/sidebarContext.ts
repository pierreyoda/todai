import { createContext } from "svelte";

const [getCollapsed, setCollapsed, hasCollapsed] =
  createContext<() => boolean>();

/** For what a `Sidebar` contains: whether it's collapsed to a rail of icons. */
export const provideSidebarCollapsed = setCollapsed;

/** Called while a component is created: always false out of a `Sidebar`. */
export const sidebarCollapsed = (): (() => boolean) =>
  hasCollapsed() ? getCollapsed() : () => false;
