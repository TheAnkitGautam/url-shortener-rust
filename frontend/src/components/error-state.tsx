import { AlertCircle } from "lucide-react";
import { getErrorMessage } from "../lib/api-error";
import { Button } from "./ui/button";
import { Card, CardContent } from "./ui/card";

export function ErrorState({ error, onRetry }: { error: unknown; onRetry?: () => void }) {
  return (
    <Card>
      <CardContent className="flex flex-col items-center py-10 text-center">
        <AlertCircle className="size-8 text-destructive" />
        <h3 className="mt-4 text-lg font-semibold">Could not load this view</h3>
        <p className="mt-2 max-w-md text-sm text-muted-foreground">{getErrorMessage(error)}</p>
        {onRetry ? (
          <Button className="mt-5" variant="outline" onClick={onRetry}>
            Try again
          </Button>
        ) : null}
      </CardContent>
    </Card>
  );
}
