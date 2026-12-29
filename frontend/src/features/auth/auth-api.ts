import { apiClient } from "../../lib/api-client";
import type { LoginResponse, RegisterResponse } from "../../types/api";

export type LoginPayload = {
  email: string;
  password: string;
};

export type RegisterPayload = LoginPayload & {
  userName: string;
  confirmPassword: string;
};

export type VerifyEmailPayload = {
  email: string;
  otp: string;
};

export const authApi = {
  login: (payload: LoginPayload) =>
    apiClient<LoginResponse>("/api/auth/login", {
      method: "POST",
      body: JSON.stringify(payload),
      auth: false,
    }),
  register: (payload: RegisterPayload) =>
    apiClient<RegisterResponse>("/api/auth/register", {
      method: "POST",
      body: JSON.stringify(payload),
      auth: false,
    }),
  verifyEmail: (payload: VerifyEmailPayload) =>
    apiClient<LoginResponse>("/api/auth/verify-email", {
      method: "POST",
      body: JSON.stringify(payload),
      auth: false,
    }),
  resendOtp: (email: string) =>
    apiClient<{ success: boolean; message: string }>("/api/auth/resend-otp", {
      method: "POST",
      body: JSON.stringify({ email }),
      auth: false,
    }),
  refreshToken: () =>
    apiClient<LoginResponse>("/api/auth/refresh-token", {
      method: "POST",
      auth: false,
      skipRefresh: true,
    }),
  logout: () =>
    apiClient<void>("/api/auth/logout", {
      method: "POST",
      skipRefresh: true,
    }),
};
