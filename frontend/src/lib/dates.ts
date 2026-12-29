import { format, formatDistanceToNowStrict, isValid, parseISO } from "date-fns";

export function formatDate(value?: string | null) {
  if (!value) return "Never";
  const date = parseISO(value);
  return isValid(date) ? format(date, "MMM d, yyyy") : "Invalid date";
}

export function formatDateTime(value?: string | null) {
  if (!value) return "Never";
  const date = parseISO(value);
  return isValid(date) ? format(date, "MMM d, yyyy h:mm a") : "Invalid date";
}

export function relativeTime(value?: string | null) {
  if (!value) return "Never";
  const date = parseISO(value);
  return isValid(date) ? `${formatDistanceToNowStrict(date)} ago` : "Invalid date";
}

export function toLocalInputDateTime(value?: string | null) {
  if (!value) return "";
  const date = parseISO(value);
  if (!isValid(date)) return "";
  const offsetMs = date.getTimezoneOffset() * 60_000;
  return new Date(date.getTime() - offsetMs).toISOString().slice(0, 16);
}

export function fromLocalInputDateTime(value?: string | null) {
  if (!value) return null;
  const date = new Date(value);
  return isValid(date) ? date.toISOString() : null;
}
