import { useState } from "react";
import { useParams } from "react-router-dom";
import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { ErrorState } from "../../../components/error-state";
import { PageHeader } from "../../../components/page-header";
import { Skeleton } from "../../../components/skeleton";
import { Badge } from "../../../components/ui/badge";
import { Button } from "../../../components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "../../../components/ui/card";
import { Progress } from "../../../components/ui/progress";
import { formatDateTime } from "../../../lib/dates";
import { statusLabel, statusVariant } from "../link-utils";
import { useLinkAnalytics } from "../use-links";

const ranges = [7, 30, 90];

export function AnalyticsPage() {
  const { code = "" } = useParams();
  const [days, setDays] = useState(30);
  const query = useLinkAnalytics(code, days);

  if (query.isLoading) return <Skeleton className="h-96 w-full" />;
  if (query.isError) return <ErrorState error={query.error} onRetry={() => query.refetch()} />;
  if (!query.data) return null;

  const data = query.data;

  return (
    <div className="space-y-6">
      <PageHeader
        title={`Analytics for /${data.code}`}
        description={`Created ${formatDateTime(data.createdAt)}. Last clicked ${formatDateTime(data.lastClickedAt)}.`}
        action={
          <div className="flex gap-2">
            {ranges.map((range) => (
              <Button
                key={range}
                size="sm"
                variant={days === range ? "default" : "outline"}
                onClick={() => setDays(range)}
              >
                {range}d
              </Button>
            ))}
          </div>
        }
      />

      <section className="grid gap-4 md:grid-cols-4">
        <Metric label="Status" value={<Badge variant={statusVariant(data.status)}>{statusLabel(data.status)}</Badge>} />
        <Metric label="Total clicks" value={data.totalClicks.toLocaleString()} />
        <Metric label="Unique visitors" value={data.uniqueVisitors.toLocaleString()} />
        <Metric label="Expires" value={formatDateTime(data.expiresAt)} />
      </section>

      <Card>
        <CardHeader>
          <CardTitle>Clicks by day</CardTitle>
        </CardHeader>
        <CardContent className="h-80">
          <ResponsiveContainer width="100%" height="100%">
            <BarChart data={data.clicksByDay}>
              <CartesianGrid strokeDasharray="3 3" vertical={false} />
              <XAxis dataKey="date" tickLine={false} axisLine={false} />
              <YAxis allowDecimals={false} tickLine={false} axisLine={false} />
              <Tooltip />
              <Bar dataKey="count" fill="hsl(var(--primary))" radius={[4, 4, 0, 0]} />
            </BarChart>
          </ResponsiveContainer>
        </CardContent>
      </Card>

      <section className="grid gap-6 lg:grid-cols-3">
        <BreakdownCard title="Top referers" items={data.topReferers.map((item) => ({ label: item.referer || "Direct", count: item.count }))} />
        <BreakdownCard title="Top user agents" items={data.topUserAgents.map((item) => ({ label: item.userAgent, count: item.count }))} />
        <Card>
          <CardHeader>
            <CardTitle>Variant performance</CardTitle>
          </CardHeader>
          <CardContent className="space-y-4">
            {data.variants.length === 0 ? (
              <p className="text-sm text-muted-foreground">No variants reported for this link.</p>
            ) : (
              data.variants.map((variant) => (
                <div key={variant.id}>
                  <div className="mb-2 flex justify-between text-sm">
                    <span className="font-medium">{variant.label}</span>
                    <span className="text-muted-foreground">
                      {variant.clicks.toLocaleString()} clicks, {variant.actualPercentage.toFixed(1)}%
                    </span>
                  </div>
                  <Progress value={Math.min(100, variant.actualPercentage)} />
                </div>
              ))
            )}
          </CardContent>
        </Card>
      </section>

      {data.clickLimit ? (
        <Card>
          <CardHeader>
            <CardTitle>Click limit usage</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="mb-2 flex justify-between text-sm">
              <span>{data.clickLimit.maxClicks.toLocaleString()} max clicks</span>
              <span>{data.clickLimit.remainingClicks.toLocaleString()} remaining</span>
            </div>
            <Progress value={Math.min(100, data.clickLimit.usagePercentage)} />
          </CardContent>
        </Card>
      ) : null}
    </div>
  );
}

function Metric({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <Card>
      <CardContent className="p-5">
        <p className="text-sm text-muted-foreground">{label}</p>
        <div className="mt-2 font-semibold">{value}</div>
      </CardContent>
    </Card>
  );
}

function BreakdownCard({ title, items }: { title: string; items: Array<{ label: string; count: number }> }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>{title}</CardTitle>
      </CardHeader>
      <CardContent className="space-y-3">
        {items.length === 0 ? (
          <p className="text-sm text-muted-foreground">No data yet.</p>
        ) : (
          items.map((item) => (
            <div key={item.label} className="flex items-center justify-between gap-3 text-sm">
              <span className="truncate text-muted-foreground">{item.label}</span>
              <span className="font-medium">{item.count.toLocaleString()}</span>
            </div>
          ))
        )}
      </CardContent>
    </Card>
  );
}
