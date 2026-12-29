import { BarChart3, Copy, ExternalLink, MoreHorizontal, Trash2 } from "lucide-react";
import { Link } from "react-router-dom";
import { toast } from "sonner";
import { Badge } from "../../../components/ui/badge";
import { Button } from "../../../components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "../../../components/ui/dropdown-menu";
import { copyToClipboard } from "../../../lib/clipboard";
import { formatDate, relativeTime } from "../../../lib/dates";
import type { PagedLink } from "../../../types/api";
import { buildShortUrl, statusLabel, statusVariant } from "../link-utils";
import { useDeleteLink } from "../use-links";

export function LinkTable({ links }: { links: PagedLink[] }) {
  const deleteLink = useDeleteLink();

  const handleDelete = async (code: string) => {
    if (!window.confirm(`Delete /${code}? This cannot be undone.`)) return;
    try {
      await deleteLink.mutateAsync(code);
      toast.success("Link deleted.");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not delete link.");
    }
  };

  return (
    <div className="overflow-hidden rounded-lg border bg-card">
      <div className="overflow-x-auto">
        <table className="w-full text-left text-sm">
          <thead className="bg-muted/60 text-xs uppercase text-muted-foreground">
            <tr>
              <th className="px-4 py-3">Code</th>
              <th className="px-4 py-3">Type</th>
              <th className="px-4 py-3">Status</th>
              <th className="px-4 py-3">Clicks</th>
              <th className="px-4 py-3">Created</th>
              <th className="px-4 py-3">Expires</th>
              <th className="px-4 py-3 text-right">Actions</th>
            </tr>
          </thead>
          <tbody className="divide-y">
            {links.map((link) => (
              <tr key={link.code} className="hover:bg-muted/40">
                <td className="px-4 py-3">
                  <Link className="font-medium text-primary hover:underline" to={`/links/${link.code}`}>
                    /{link.code}
                  </Link>
                </td>
                <td className="px-4 py-3">{link.isAbTest ? "A/B test" : "Single URL"}</td>
                <td className="px-4 py-3">
                  <Badge variant={statusVariant(link.status, link.isActive)}>
                    {statusLabel(link.status, link.isActive)}
                  </Badge>
                </td>
                <td className="px-4 py-3">{link.totalClicks.toLocaleString()}</td>
                <td className="px-4 py-3 text-muted-foreground">{relativeTime(link.createdAt)}</td>
                <td className="px-4 py-3 text-muted-foreground">{formatDate(link.expiresAt)}</td>
                <td className="px-4 py-3 text-right">
                  <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                      <Button variant="ghost" size="icon" aria-label={`Actions for ${link.code}`}>
                        <MoreHorizontal className="size-4" />
                      </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                      <DropdownMenuItem onSelect={() => copyToClipboard(buildShortUrl(link.code))} className="gap-2">
                        <Copy className="size-4" />
                        Copy URL
                      </DropdownMenuItem>
                      <DropdownMenuItem asChild className="gap-2">
                        <Link to={`/links/${link.code}/analytics`}>
                          <BarChart3 className="size-4" />
                          Analytics
                        </Link>
                      </DropdownMenuItem>
                      <DropdownMenuItem asChild className="gap-2">
                        <a href={buildShortUrl(link.code)} target="_blank" rel="noreferrer">
                          <ExternalLink className="size-4" />
                          Open
                        </a>
                      </DropdownMenuItem>
                      <DropdownMenuItem onSelect={() => handleDelete(link.code)} className="gap-2 text-destructive">
                        <Trash2 className="size-4" />
                        Delete
                      </DropdownMenuItem>
                    </DropdownMenuContent>
                  </DropdownMenu>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
