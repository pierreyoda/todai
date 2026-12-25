/** What a caught error tells, if anything: the backend rejects its commands with a message, as a string. */
export const errorMessage = (error: unknown): string | undefined =>
  (typeof error === "string"
    ? error
    : error instanceof Error
      ? error.message
      : undefined) || undefined;
