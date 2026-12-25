import { error } from "@sveltejs/kit";

/** Only in development: the application has no such page. */
export const load = () => {
  if (!import.meta.env.DEV) error(404, "Not found");
};
