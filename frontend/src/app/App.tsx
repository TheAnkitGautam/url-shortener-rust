import { lazy, Suspense } from "react";
import { Navigate, Route, Routes } from "react-router-dom";
import { Skeleton } from "../components/skeleton";
import { AuthLayout } from "../layouts/auth-layout";
import { DashboardLayout } from "../layouts/dashboard-layout";
import { NotFoundPage } from "../pages/not-found-page";
import { ProtectedRoute } from "./protected-route";

const LoginPage = lazy(() =>
  import("../features/auth/pages/login-page").then((module) => ({ default: module.LoginPage })),
);
const RegisterPage = lazy(() =>
  import("../features/auth/pages/register-page").then((module) => ({ default: module.RegisterPage })),
);
const VerifyEmailPage = lazy(() =>
  import("../features/auth/pages/verify-email-page").then((module) => ({
    default: module.VerifyEmailPage,
  })),
);
const DashboardPage = lazy(() =>
  import("../features/dashboard/dashboard-page").then((module) => ({ default: module.DashboardPage })),
);
const LinksPage = lazy(() =>
  import("../features/links/pages/links-page").then((module) => ({ default: module.LinksPage })),
);
const LinkDetailsPage = lazy(() =>
  import("../features/links/pages/link-details-page").then((module) => ({
    default: module.LinkDetailsPage,
  })),
);
const AnalyticsPage = lazy(() =>
  import("../features/links/pages/analytics-page").then((module) => ({ default: module.AnalyticsPage })),
);

export function App() {
  return (
    <Suspense fallback={<RouteFallback />}>
      <Routes>
        <Route element={<AuthLayout />}>
          <Route path="/login" element={<LoginPage />} />
          <Route path="/register" element={<RegisterPage />} />
          <Route path="/verify-email" element={<VerifyEmailPage />} />
        </Route>

        <Route element={<ProtectedRoute />}>
          <Route element={<DashboardLayout />}>
            <Route index element={<Navigate to="/dashboard" replace />} />
            <Route path="/dashboard" element={<DashboardPage />} />
            <Route path="/links" element={<LinksPage />} />
            <Route path="/links/:code" element={<LinkDetailsPage />} />
            <Route path="/links/:code/analytics" element={<AnalyticsPage />} />
          </Route>
        </Route>

        <Route path="*" element={<NotFoundPage />} />
      </Routes>
    </Suspense>
  );
}

function RouteFallback() {
  return (
    <main className="mx-auto w-full max-w-7xl px-4 py-8 sm:px-6">
      <Skeleton className="h-96 w-full" />
    </main>
  );
}
