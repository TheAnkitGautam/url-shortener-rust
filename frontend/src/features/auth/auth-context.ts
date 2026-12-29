import { createContext } from "react";
import type { LoginResponse, UserInfo } from "../../types/api";

export type AuthContextValue = {
  user: UserInfo | null;
  isAuthenticated: boolean;
  isBootstrapping: boolean;
  setAuthenticatedSession: (response: LoginResponse) => void;
  logout: () => Promise<void>;
};

export const AuthContext = createContext<AuthContextValue | null>(null);
