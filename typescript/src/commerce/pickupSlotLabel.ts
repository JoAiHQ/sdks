/** Formats a pickup slot in a locale-aware 24h label. Pass timeZone when the meeting/policy provides one. */
export const formatPickupSlotLabel = (
  iso: string,
  locale: string,
  timeZone?: string | null,
): string =>
  new Intl.DateTimeFormat(locale, {
    ...(timeZone ? { timeZone } : {}),
    weekday: 'short',
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
  }).format(new Date(iso))
