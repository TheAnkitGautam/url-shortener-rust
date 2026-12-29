import { ApiError, extractApiMessage, getFriendlyStatusMessage } from "./api-error";
import { tokenStore } from "./token-store";

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL ?? "";

type RequestOptions = RequestInit & {
  auth?: boolean;
  skipRefresh?: boolean;
};

let refreshPromise: Promise<boolean> | null = null;

async function parseResponse(response: Response) {
  if (response.status === 204) return undefined;
  const contentType = response.headers.get("content-type") ?? "";
  if (contentType.includes("application/json")) return response.json();
  return response.text();
}

async function refreshAccessToken() {
  refreshPromise ??= fetch(`${API_BASE_URL}/api/auth/refresh-token`, {
    method: "POST",
    credentials: "include",
  })
    .then(async (response) => {
      const body = await parseResponse(response);
      if (!response.ok) {
        tokenStore.clear();
        return false;
      }
      tokenStore.setSession(body.accessToken, body.accessTokenExpiresAtUtc);
      return true;
    })
    .finally(() => {
      refreshPromise = null;
    });

  return refreshPromise;
}

function notifySessionExpired() {
  tokenStore.clear();
  window.dispatchEvent(new Event("auth:session-expired"));
}

export async function apiClient<T>(path: string, options: RequestOptions = {}): Promise<T> {
  const headers = new Headers(options.headers);
  const isFormData = options.body instanceof FormData;

  if (!isFormData && !headers.has("Content-Type") && options.body) {
    headers.set("Content-Type", "application/json");
  }

  if (options.auth !== false) {
    const token = tokenStore.getAccessToken();
    if (token) headers.set("Authorization", `Bearer ${token}`);
  }

  let response: Response;

  try {
    response = await fetch(`${API_BASE_URL}${path}`, {
      ...options,
      headers,
      credentials: "include",
    });
  } catch {
    throw new ApiError(
      "We could not reach the server. Please check that the API is running and try again.",
      0,
    );
  }

  if (response.status === 401 && options.auth !== false && !options.skipRefresh) {
    const refreshed = await refreshAccessToken();
    if (refreshed) {
      return apiClient<T>(path, { ...options, skipRefresh: true });
    }
    notifySessionExpired();
  }

  const body = await parseResponse(response);

  if (!response.ok) {
    const fallback = getFriendlyStatusMessage(response.status);
    throw new ApiError(
      extractApiMessage(body, fallback),
      response.status,
      body,
    );
  }

  return body as T;
}
