let accessToken: string | null = null;
let accessTokenExpiresAtUtc: string | null = null;

export const tokenStore = {
  getAccessToken: () => accessToken,
  getExpiresAt: () => accessTokenExpiresAtUtc,
  setSession: (token: string, expiresAt: string) => {
    accessToken = token;
    accessTokenExpiresAtUtc = expiresAt;
  },
  clear: () => {
    accessToken = null;
    accessTokenExpiresAtUtc = null;
  },
};
