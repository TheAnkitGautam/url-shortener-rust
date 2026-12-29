import { BarChart3, Copy, ExternalLink } from "lucide-react";
import { Link, useParams } from "react-router-dom";
import { Badge } from "../../../components/ui/badge";
import { Button } from "../../../components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "../../../components/ui/card";
import { ErrorState } from "../../../components/error-state";
import { PageHeader } from "../../../components/page-header";
import { Progress } from "../../../components/ui/progress";
import { Skeleton } from "../../../components/skeleton";
import { copyToClipboard } from "../../../lib/clipboard";
import { formatDateTime } from "../../../lib/dates";
import { buildShortUrl, statusLabel, statusVariant } from "../link-utils";
import { UpdateLinkDialog } from "../components/update-link-dialog";
import { useLinkDetails } from "../use-links";

export function LinkDetailsPage() {
  const { code = "" } = useParams();
  const query = useLinkDetails(code);

  if (query.isLoading) return <Skeleton className="h-96 w-full" />;
  if (query.isError) return <ErrorState error={query.error} onRetry={() => query.refetch()} />;
  if (!query.data) return null;

  const link = query.data;
  const shortUrl = buildShortUrl(link.code);

  return (
    <div className="space-y-6">
      <PageHeader
        title={`/${link.code}`}
        description="Link details, destination split, limits, and quick actions."
        action={
          <>
            <Button variant="outline" onClick={() => copyToClipboard(shortUrl, "Short URL copied")}>
              <Copy className="size-4" />
              Copy
            </Button>
            <Button variant="outline" asChild>
              <a href={shortUrl} target="_blank" rel="noreferrer">
                <ExternalLink className="size-4" />
                Open
              </a>
            </Button>
            <Button asChild>
              <Link to={`/links/${link.code}/analytics`}>
                <BarChart3 className="size-4" />
                Analytics
              </Link>
            </Button>
          </>
        }
      />

      <section className="grid gap-4 md:grid-cols-4">
        <InfoCard label="Status" value={<Badge variant={statusVariant(link.status, link.isActive)}>{statusLabel(link.status, link.isActive)}</Badge>} />
        <InfoCard label="Total clicks" value={link.totalClicks.toLocaleString()} />
        <InfoCard label="Created" value={formatDateTime(link.createdAt)} />
        <InfoCard label="Expires" value={formatDateTime(link.expiresAt)} />
      </section>

      <div className="grid gap-6 lg:grid-cols-[1fr_22rem]">
        <Card>
          <CardHeader>
            <CardTitle>Destinations</CardTitle>
          </CardHeader>
          <CardContent className="space-y-4">
            {link.variants.map((variant) => (
              <div key={variant.id} className="rounded-md border p-4">
                <div className="flex items-center justify-between gap-4">
                  <div>
                    <p className="font-medium">{variant.label}</p>
                    <p className="break-all text-sm text-muted-foreground">{variant.destinationUrl}</p>
                  </div>
                  <Badge variant="outline">{variant.trafficPercentage}%</Badge>
                </div>
                <div className="mt-4 flex items-center gap-3">
                  <Progress value={variant.trafficPercentage} />
                  <span className="w-20 text-right text-sm text-muted-foreground">
                    {(variant.clicks ?? 0).toLocaleString()} clicks
                  </span>
                </div>
              </div>
            ))}
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Limits</CardTitle>
          </CardHeader>
          <CardContent className="space-y-4 text-sm">
            <div className="flex justify-between gap-4">
              <span className="text-muted-foreground">Max clicks</span>
              <span>{link.maxClicks?.toLocaleString() ?? "Unlimited"}</span>
            </div>
            <div className="flex justify-between gap-4">
              <span className="text-muted-foreground">Expiry</span>
              <span>{formatDateTime(link.expiresAt)}</span>
            </div>
            <UpdateLinkDialog link={link} />
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

function InfoCard({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <Card>
      <CardContent className="p-5">
        <p className="text-sm text-muted-foreground">{label}</p>
        <div className="mt-2 font-semibold">{value}</div>
      </CardContent>
    </Card>
  );
}
