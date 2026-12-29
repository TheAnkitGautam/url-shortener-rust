import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { linksApi, type CreateLinkPayload, type UpdateLinkPayload } from "./links-api";

export const linkKeys = {
  all: ["links"] as const,
  lists: () => [...linkKeys.all, "list"] as const,
  list: (page: number, pageSize: number) => [...linkKeys.lists(), page, pageSize] as const,
  detail: (code: string) => [...linkKeys.all, "detail", code] as const,
  analytics: (code: string, days: number) => [...linkKeys.all, "analytics", code, days] as const,
};

export function useLinks(page: number, pageSize: number) {
  return useQuery({
    queryKey: linkKeys.list(page, pageSize),
    queryFn: () => linksApi.list(page, pageSize),
  });
}

export function useLinkDetails(code: string) {
  return useQuery({
    queryKey: linkKeys.detail(code),
    queryFn: () => linksApi.details(code),
    enabled: Boolean(code),
  });
}

export function useLinkAnalytics(code: string, days: number) {
  return useQuery({
    queryKey: linkKeys.analytics(code, days),
    queryFn: () => linksApi.analytics(code, days),
    enabled: Boolean(code),
  });
}

export function useCreateLink() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (payload: CreateLinkPayload) => linksApi.create(payload),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: linkKeys.lists() }),
  });
}

export function useUpdateLink(code: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (payload: UpdateLinkPayload) => linksApi.update(code, payload),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: linkKeys.lists() });
      queryClient.invalidateQueries({ queryKey: linkKeys.detail(code) });
    },
  });
}

export function useDeleteLink() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (code: string) => linksApi.delete(code),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: linkKeys.lists() }),
  });
}
