export class ApiError extends Error {
  readonly status: number;
  readonly details: unknown;

  constructor(message: string, status: number, details?: unknown) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.details = details;
  }
}

type ProblemDetails = {
  title?: string;
  detail?: string;
  message?: string;
  error?: string;
  errors?: Record<string, string[]>;
  details?: Record<string, string[]>;
};

export function getErrorMessage(error: unknown) {
  if (error instanceof ApiError) return error.message;
  if (error instanceof Error) return error.message;
  return "Something went wrong. Please try again.";
}

export function getFriendlyStatusMessage(status: number) {
  switch (status) {
    case 400:
      return "Please check the highlighted fields and try again.";
    case 401:
      return "Your session has expired. Please sign in again.";
    case 403:
      return "You do not have permission to do that yet.";
    case 404:
      return "We could not find what you were looking for.";
    case 409:
      return "That value is already in use. Please choose another one.";
    case 429:
      return "Too many attempts. Please wait a moment and try again.";
    default:
      if (status >= 500) return "The server had a problem. Please try again shortly.";
      return "Something went wrong. Please try again.";
  }
}

export function extractApiMessage(body: unknown, fallback: string) {
  if (!body || typeof body !== "object") return fallback;

  const problem = body as ProblemDetails;
  const validationErrors = problem.errors ?? problem.details;
  if (validationErrors) {
    const firstError = Object.values(validationErrors).flat()[0];
    if (firstError) return firstError;
  }

  if (typeof problem.error === "string" && problem.error && problem.error !== "Unauthorized.") {
    return problem.error;
  }

  if (problem.errors) {
    const firstError = Object.values(problem.errors).flat()[0];
    if (firstError) return firstError;
  }

  return problem.detail ?? problem.message ?? problem.title ?? fallback;
}
