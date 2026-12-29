export type UserInfo = {
  id: string;
  name: string;
  email: string;
  isEmailVerified: boolean;
};

export type LoginResponse = {
  accessToken: string;
  accessTokenExpiresAtUtc: string;
  user: UserInfo;
};

export type RegisterResponse = {
  userId: string;
  message: string;
};

export type LinkVariant = {
  id: string;
  label: string;
  destinationUrl: string;
  trafficPercentage: number;
  clicks?: number;
};

export type LinkStatus =
  | "Disabled"
  | "Expired"
  | "ClickLimitReached"
  | "Active"
  | number;

export type PagedLink = {
  code: string;
  isAbTest: boolean;
  isActive: boolean;
  status: LinkStatus;
  totalClicks: number;
  createdAt: string;
  expiresAt: string | null;
  linkVariants: LinkVariant[];
};

export type LinkDetails = {
  code: string;
  isAbTest: boolean;
  isActive: boolean;
  status: LinkStatus;
  totalClicks: number;
  createdAt: string;
  expiresAt: string | null;
  maxClicks: number | null;
  variants: LinkVariant[];
};

export type CreateLinkResponse = {
  id: string;
  code: string;
  shortUrl: string;
  isAbTest: boolean;
  expiresAt: string | null;
  maxClicks: number | null;
  createdAt: string;
  variants: LinkVariant[] | null;
};

export type PagedResult<T> = {
  items: T[];
  total: number;
  page: number;
  pageSize: number;
  totalPages: number;
};

export type LinkAnalytics = {
  code: string;
  status: LinkStatus;
  createdAt: string;
  expiresAt: string | null;
  totalClicks: number;
  uniqueVisitors: number;
  lastClickedAt: string | null;
  clickLimit: null | {
    maxClicks: number;
    remainingClicks: number;
    usagePercentage: number;
  };
  clicksByDay: Array<{ date: string; count: number }>;
  topReferers: Array<{ referer: string; count: number }>;
  topUserAgents: Array<{ userAgent: string; count: number }>;
  variants: Array<{
    id: string;
    label: string;
    trafficPercentage: number;
    clicks: number;
    actualPercentage: number;
  }>;
};