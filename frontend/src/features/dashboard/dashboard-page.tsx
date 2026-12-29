import { BarChart3, Link2, MousePointerClick, Plus, Split } from "lucide-react";
import { Link } from "react-router-dom";
import { EmptyState } from "../../components/empty-state";
import { ErrorState } from "../../components/error-state";
import { PageHeader } from "../../components/page-header";
import { Skeleton } from "../../components/skeleton";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "../../components/ui/card";
import { pluralize } from "../../lib/utils";
import { CreateLinkDialog } from "../links/components/create-link-dialog";
import { statusLabel, statusVariant } from "../links/link-utils";
import { useLinks } from "../links/use-links";

export function DashboardPage() {
  const query = useLinks(1, 8);

  if (query.isLoading) {
    return <Skeleton className="h-96 w-full" />;
  }

  if (query.isError) {
    return <ErrorState error={query.error} onRetry={() => query.refetch()} />;
  }

  if (!query.data) return null;

  const data = query.data;
  const links = data.items ?? [];

  const totalClicks = links.reduce(
    (sum, link) => sum + (link.totalClicks ?? 0),
    0,
  );

  const activeLinks = links.filter(
    (link) => statusLabel(link.status, link.isActive) === "Active",
  ).length;

  const abTests = links.filter((link) => link.isAbTest).length;

  return (
    <div className="space-y-8">
      <PageHeader
        title="Dashboard"
        description="A focused overview of your link portfolio."
        action={<CreateLinkDialog />}
      />

      <section className="grid gap-4 md:grid-cols-3">
        <MetricCard
          icon={<Link2 className="size-5" />}
          label="Total links"
          value={data.total ?? 0}
        />

        <MetricCard
          icon={<MousePointerClick className="size-5" />}
          label="Tracked clicks"
          value={totalClicks}
        />

        <MetricCard
          icon={<Split className="size-5" />}
          label="A/B experiments"
          value={abTests}
        />
      </section>

      <Card>
        <CardHeader className="flex-row items-center justify-between">
          <CardTitle>Recent links</CardTitle>
          <Button variant="outline" asChild>
            <Link to="/links">View all</Link>
          </Button>
        </CardHeader>

        <CardContent>
          {links.length === 0 ? (
            <EmptyState
              icon={<Plus className="size-5" />}
              title="Create your first short link"
              description="Start with a simple destination or launch an A/B test."
              action={<CreateLinkDialog />}
            />
          ) : (
            <div className="space-y-3">
              {links.map((link) => (
                <Link
                  key={link.code}
                  to={`/links/${link.code}`}
                  className="flex flex-col gap-3 rounded-md border p-4 transition-colors hover:bg-muted/50 sm:flex-row sm:items-center sm:justify-between"
                >
                  <div>
                    <div className="flex items-center gap-2">
                      <span className="font-medium text-primary">
                        /{link.code}
                      </span>

                      <Badge variant={statusVariant(link.status, link.isActive)}>
                        {statusLabel(link.status, link.isActive)}
                      </Badge>

                      {link.isAbTest ? (
                        <Badge variant="outline">A/B</Badge>
                      ) : null}
                    </div>

                    <p className="mt-1 text-sm text-muted-foreground">
                      {pluralize(link.totalClicks ?? 0, "click")} across{" "}
                      {(link.linkVariants ?? []).length} destination
                      {(link.linkVariants ?? []).length === 1 ? "" : "s"}
                    </p>
                  </div>

                  <BarChart3 className="size-5 text-muted-foreground" />
                </Link>
              ))}
            </div>
          )}
        </CardContent>
      </Card>

      <p className="text-sm text-muted-foreground">
        {activeLinks.toLocaleString()} of the recently loaded links are currently active.
      </p>
    </div>
  );
}

function MetricCard({
  icon,
  label,
  value,
}: {
  icon: React.ReactNode;
  label: string;
  value: number;
}) {
  return (
    <Card>
      <CardContent className="flex items-center gap-4 p-6">
        <div className="grid size-11 place-items-center rounded-md bg-primary/10 text-primary">
          {icon}
        </div>

        <div>
          <p className="text-sm text-muted-foreground">{label}</p>
          <p className="text-2xl font-semibold">
            {value.toLocaleString()}
          </p>
        </div>
      </CardContent>
    </Card>
  );
}