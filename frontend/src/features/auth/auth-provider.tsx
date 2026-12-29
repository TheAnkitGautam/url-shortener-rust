import { useCallback, useEffect, useMemo, useState } from "react";
import type { ReactNode } from "react";
import { authApi } from "./auth-api";
import { AuthContext, type AuthContextValue } from "./auth-context";
import { tokenStore } from "../../lib/token-store";
import type { LoginResponse, UserInfo } from "../../types/api";

export function AuthProvider({ children }: { children: ReactNode }) {
  const [user, setUser] = useState<UserInfo | null>(null);
  const [isBootstrapping, setIsBootstrapping] = useState(true);

  const setAuthenticatedSession = useCallback((response: LoginResponse) => {
    tokenStore.setSession(response.accessToken, response.accessTokenExpiresAtUtc);
    setUser(response.user);
  }, []);

  const logout = useCallback(async () => {
    try {
      await authApi.logout();
    } finally {
      tokenStore.clear();
      setUser(null);
    }
  }, []);

  useEffect(() => {
    let mounted = true;

    authApi
      .refreshToken()
      .then((response) => {
        if (mounted) setAuthenticatedSession(response);
      })
      .catch(() => {
        tokenStore.clear();
        if (mounted) setUser(null);
      })
      .finally(() => {
        if (mounted) setIsBootstrapping(false);
      });

    return () => {
      mounted = false;
    };
  }, [setAuthenticatedSession]);

  useEffect(() => {
    const handleSessionExpired = () => setUser(null);
    window.addEventListener("auth:session-expired", handleSessionExpired);
    return () => window.removeEventListener("auth:session-expired", handleSessionExpired);
  }, []);

  const value = useMemo<AuthContextValue>(
    () => ({
      user,
      isAuthenticated: Boolean(user && tokenStore.getAccessToken()),
      isBootstrapping,
      setAuthenticatedSession,
      logout,
    }),
    [isBootstrapping, logout, setAuthenticatedSession, user],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}
