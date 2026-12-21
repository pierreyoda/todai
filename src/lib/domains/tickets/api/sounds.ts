/** Shared, so it's only loaded once; created lazily, as there is no `Audio` outside the browser. */
let ticketCompletedAudio: HTMLAudioElement | null = null;

/** Plays a short bell, rewarding the completion of a ticket. */
export const playTicketCompletedSound = () => {
  if (!ticketCompletedAudio) {
    ticketCompletedAudio = new Audio("/sounds/ticket-completed.wav");
    ticketCompletedAudio.volume = 0.6;
  }
  // Restarts it when completing several tickets in a row
  ticketCompletedAudio.currentTime = 0;
  // A sound failing to play (e.g. no output device) must not break the completion
  ticketCompletedAudio.play().catch(() => {});
};
