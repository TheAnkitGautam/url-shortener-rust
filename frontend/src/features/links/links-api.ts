import { apiClient } from "../../lib/api-client";
import type { CreateLinkResponse, LinkAnalytics, LinkDetails, PagedLink, PagedResult } from "../../types/api";

export type LinkVariantPayload = {
  label: string;
  destinationUrl: string;
  trafficPercentage: number;
};

export type CreateLinkPayload = {
  destinationUrl?: string | null;
  customSlug?: string | null;
  expiresAt?: string | null;
  maxClicks?: number | null;
  variants?: LinkVariantPayload[] | null;
};

export type UpdateLinkPayload = {
  expiresAt?: string | null;
  clearExpiresAt: boolean;
  maxClicks?: number | null;
  clearMaxClicks: boolean;
};

export const linksApi = {
  list: (page = 1, pageSize = 20) =>
    apiClient<PagedResult<PagedLink>>(`/api/links?page=${page}&pageSize=${pageSize}`),
  create: (payload: CreateLinkPayload) =>
    apiClient<CreateLinkResponse>("/api/links", {
      method: "POST",
      body: JSON.stringify(payload),
    }),
  details: (code: string) => apiClient<LinkDetails>(`/api/links/${encodeURIComponent(code)}`),
  update: (code: string, payload: UpdateLinkPayload) =>
    apiClient<LinkDetails>(`/api/links/${encodeURIComponent(code)}`, {
      method: "PATCH",
      body: JSON.stringify(payload),
    }),
  delete: (code: string) =>
    apiClient<void>(`/api/links/${encodeURIComponent(code)}`, { method: "DELETE" }),
  analytics: (code: string, days = 30) =>
    apiClient<LinkAnalytics>(`/api/links/${encodeURIComponent(code)}/analytics?days=${days}`),
};
