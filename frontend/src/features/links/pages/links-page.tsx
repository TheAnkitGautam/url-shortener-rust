import { Link2, Plus } from "lucide-react";
import { useState } from "react";
import { EmptyState } from "../../../components/empty-state";
import { ErrorState } from "../../../components/error-state";
import { PageHeader } from "../../../components/page-header";
import { Skeleton } from "../../../components/skeleton";
import { Button } from "../../../components/ui/button";
import { CreateLinkDialog } from "../components/create-link-dialog";
import { LinkTable } from "../components/link-table";
import { useLinks } from "../use-links";

const pageSize = 20;

export function LinksPage() {
  const [page, setPage] = useState(1);
  const query = useLinks(page, pageSize);

  return (
    <div className="space-y-6">
      <PageHeader
        title="Links"
        description="Create, inspect, and manage your short links."
        action={<CreateLinkDialog />}
      />

      {query.isLoading ? <Skeleton className="h-96 w-full" /> : null}
      {query.isError ? <ErrorState error={query.error} onRetry={() => query.refetch()} /> : null}
      {query.data ? (
        query.data.items.length === 0 ? (
          <EmptyState
            icon={<Link2 className="size-5" />}
            title="No links yet"
            description="Create a short link and it will appear here with click totals and status."
            action={<CreateLinkDialog />}
          />
        ) : (
          <>
            <LinkTable links={query.data.items} />
            <div className="flex items-center justify-between">
              <p className="text-sm text-muted-foreground">
                Page {query.data.page} of {Math.max(query.data.totalPages, 1)}
              </p>
              <div className="flex gap-2">
                <Button
                  variant="outline"
                  disabled={query.data.page <= 1}
                  onClick={() => setPage((current) => Math.max(1, current - 1))}
                >
                  Previous
                </Button>
                <Button
                  variant="outline"
                  disabled={query.data.page >= query.data.totalPages}
                  onClick={() => setPage((current) => current + 1)}
                >
                  Next
                </Button>
              </div>
            </div>
          </>
        )
      ) : null}
      {!query.data && !query.isLoading && !query.isError ? (
        <EmptyState
          icon={<Plus className="size-5" />}
          title="Nothing to show"
          description="The API returned no data for this page."
        />
      ) : null}
    </div>
  );
}
