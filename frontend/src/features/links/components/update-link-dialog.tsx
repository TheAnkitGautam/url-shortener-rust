import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { toast } from "sonner";
import { FormField } from "../../../components/form-field";
import { Button } from "../../../components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
  DialogTrigger,
} from "../../../components/ui/dialog";
import { Input } from "../../../components/ui/input";
import { getErrorMessage } from "../../../lib/api-error";
import { fromLocalInputDateTime, toLocalInputDateTime } from "../../../lib/dates";
import type { LinkDetails } from "../../../types/api";
import { updateLinkSchema, type UpdateLinkInput, type UpdateLinkOutput } from "../link-schemas";
import { useUpdateLink } from "../use-links";

export function UpdateLinkDialog({ link }: { link: LinkDetails }) {
  const updateLink = useUpdateLink(link.code);
  const form = useForm<UpdateLinkInput, unknown, UpdateLinkOutput>({
    resolver: zodResolver(updateLinkSchema),
    defaultValues: {
      expiresAt: toLocalInputDateTime(link.expiresAt),
      clearExpiresAt: false,
      maxClicks: link.maxClicks ?? "",
      clearMaxClicks: false,
    },
  });

  const onSubmit = form.handleSubmit(async (values) => {
    try {
      await updateLink.mutateAsync({
        expiresAt: values.clearExpiresAt ? null : fromLocalInputDateTime(values.expiresAt),
        clearExpiresAt: values.clearExpiresAt,
        maxClicks: values.clearMaxClicks || !values.maxClicks ? null : Number(values.maxClicks),
        clearMaxClicks: values.clearMaxClicks,
      });
      toast.success("Link settings updated.");
    } catch (error) {
      toast.error(getErrorMessage(error));
    }
  });

  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button variant="outline">Edit limits</Button>
      </DialogTrigger>
      <DialogContent className="max-w-lg">
        <DialogHeader>
          <DialogTitle>Edit link settings</DialogTitle>
          <DialogDescription>Adjust expiry and click cap for /{link.code}.</DialogDescription>
        </DialogHeader>
        <form className="space-y-4" onSubmit={onSubmit}>
          <FormField id="expiresAt" label="Expires at" error={form.formState.errors.expiresAt}>
            <Input id="expiresAt" type="datetime-local" {...form.register("expiresAt")} />
          </FormField>
          <label className="flex items-center gap-2 text-sm">
            <input type="checkbox" className="size-4" {...form.register("clearExpiresAt")} />
            Clear expiry
          </label>
          <FormField id="maxClicks" label="Max clicks" error={form.formState.errors.maxClicks}>
            <Input id="maxClicks" type="number" min={1} placeholder="Unlimited" {...form.register("maxClicks")} />
          </FormField>
          <label className="flex items-center gap-2 text-sm">
            <input type="checkbox" className="size-4" {...form.register("clearMaxClicks")} />
            Clear click cap
          </label>
          <Button className="w-full" type="submit" disabled={updateLink.isPending}>
            Save changes
          </Button>
        </form>
      </DialogContent>
    </Dialog>
  );
}
