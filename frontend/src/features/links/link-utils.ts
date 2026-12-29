import type { LinkStatus } from "../../types/api";

// Short links are served by the backend redirect endpoint at `{base}/{code}`,
// not by the SPA. Point them at the API host, falling back to the current
// origin when the frontend and backend share a domain in production.
const SHORT_LINK_BASE_URL =
  import.meta.env.VITE_SHORT_LINK_BASE_URL ??
  import.meta.env.VITE_API_BASE_URL ??
  window.location.origin;

export function buildShortUrl(code: string) {
  return `${SHORT_LINK_BASE_URL.replace(/\/$/, "")}/${code}`;
}

export function statusLabel(status: LinkStatus | "", isActive?: boolean) {
  if (typeof status === "number") {
    return ["Disabled", "Expired", "Click limit reached", "Active"][status] ?? "Unknown";
  }
  if (status) return status === "ClickLimitReached" ? "Click limit reached" : status;
  return isActive ? "Active" : "Disabled";
}

export function statusVariant(status?: LinkStatus, isActive?: boolean) {
  const label = status === undefined ? statusLabel("", isActive) : statusLabel(status, isActive);
  if (label === "Active") return "success" as const;
  if (label === "Expired" || label === "Click limit reached") return "warning" as const;
  return "secondary" as const;
}
