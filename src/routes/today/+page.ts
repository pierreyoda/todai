import { redirect } from "@sveltejs/kit";

// Today's tickets are the home page: `/today` only holds its sub-pages, e.g. `/today/notes`.
export const load = () => redirect(307, "/");
