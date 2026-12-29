import { Link, Outlet } from "react-router-dom";
import { Link2 } from "lucide-react";

export function AuthLayout() {
  return (
    <main className="grid min-h-screen grid-cols-1 bg-background lg:grid-cols-[1.05fr_0.95fr]">
      <section className="flex min-h-screen items-center justify-center px-4 py-10">
        <div className="w-full max-w-md">
          <Link to="/" className="mb-8 inline-flex items-center gap-2 text-sm font-semibold">
            <span className="grid size-9 place-items-center rounded-md bg-primary text-primary-foreground">
              <Link2 className="size-4" />
            </span>
            LinkShortener
          </Link>
          <Outlet />
        </div>
      </section>
      <aside className="hidden bg-primary p-10 text-primary-foreground lg:flex lg:flex-col lg:justify-between">
        <div className="max-w-xl">
          <p className="text-sm font-medium uppercase tracking-[0.2em] text-primary-foreground/70">
            Production link operations
          </p>
          <h1 className="mt-6 text-5xl font-semibold leading-tight">
            Short links, experiments, limits, and analytics in one clean workspace.
          </h1>
        </div>
        <div className="grid grid-cols-3 gap-3 text-sm">
          {["A/B routing", "Secure sessions", "Live analytics"].map((item) => (
            <div key={item} className="rounded-md border border-white/20 bg-white/10 p-4">
              {item}
            </div>
          ))}
        </div>
      </aside>
    </main>
  );
}
