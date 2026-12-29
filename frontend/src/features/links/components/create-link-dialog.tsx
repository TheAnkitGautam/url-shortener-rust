import { zodResolver } from "@hookform/resolvers/zod";
import { Plus, Trash2 } from "lucide-react";
import { useFieldArray, useForm, useWatch } from "react-hook-form";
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
import { Tabs, TabsContent, TabsList, TabsTrigger } from "../../../components/ui/tabs";
import { getErrorMessage } from "../../../lib/api-error";
import { fromLocalInputDateTime } from "../../../lib/dates";
import { createLinkSchema, type CreateLinkInput, type CreateLinkOutput } from "../link-schemas";
import { useCreateLink } from "../use-links";
import { copyToClipboard } from "../../../lib/clipboard";
import { useEffect, useState } from "react";
const EMPTY_VARIANTS: NonNullable<CreateLinkInput["variants"]> = [];

const defaultValues: CreateLinkInput = {
  mode: "single",
  destinationUrl: "",
  customSlug: "",
  expiresAt: "",
  maxClicks: "",
  variants: [
    { label: "A", destinationUrl: "", trafficPercentage: 50 },
    { label: "B", destinationUrl: "", trafficPercentage: 50 },
  ],
};

export function CreateLinkDialog() {
  const [open, setOpen] = useState(false);
  const createLink = useCreateLink();
  const form = useForm<CreateLinkInput, unknown, CreateLinkOutput>({
    resolver: zodResolver(createLinkSchema),
    defaultValues,
  });
  const mode = useWatch({ control: form.control, name: "mode" });
  const watchedVariants = useWatch({ control: form.control, name: "variants" }) ?? EMPTY_VARIANTS;
  const variants = useFieldArray({ control: form.control, name: "variants" });
  const totalTraffic = watchedVariants.reduce((sum, item) => sum + Number(item.trafficPercentage || 0), 0);
  const { trigger, formState: { isSubmitted } } = form;
  useEffect(() => { if (isSubmitted) void trigger("variants"); }, [watchedVariants, mode, isSubmitted, trigger]);

  const onSubmit = form.handleSubmit(async (values) => {
    try {
      const response = await createLink.mutateAsync({
        destinationUrl: values.mode === "single" ? values.destinationUrl : null,
        customSlug: values.customSlug || null,
        expiresAt: fromLocalInputDateTime(values.expiresAt) ?? null,
        maxClicks: values.maxClicks ? Number(values.maxClicks) : null,
        variants: values.mode === "ab" ? values.variants : null,
      });
      toast.success("Short link created.");
      if (response.shortUrl) await copyToClipboard(response.shortUrl, "Short URL copied");
      form.reset(defaultValues);
      setOpen(false);
    } catch (error) {
      toast.error(getErrorMessage(error));
    }
  });

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button>
          <Plus className="size-4" />
          New link
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Create short link</DialogTitle>
          <DialogDescription>
            Create a standard destination or split traffic across A/B variants.
          </DialogDescription>
        </DialogHeader>
        <form className="space-y-5" onSubmit={onSubmit} noValidate>
          <Tabs value={mode} onValueChange={(value) => form.setValue("mode", value as "single" | "ab")}>
            <TabsList className="grid w-full grid-cols-2">
              <TabsTrigger value="single">Single URL</TabsTrigger>
              <TabsTrigger value="ab">A/B test</TabsTrigger>
            </TabsList>
            <TabsContent value="single">
              <FormField
                id="destinationUrl"
                label="Destination URL"
                error={form.formState.errors.destinationUrl}
              >
                <Input
                  id="destinationUrl"
                  placeholder="https://example.com/landing"
                  {...form.register("destinationUrl")}
                />
              </FormField>
            </TabsContent>
            <TabsContent value="ab" className="space-y-4">
              <div className="flex items-center justify-between">
                <p className="text-sm text-muted-foreground">Traffic total: {totalTraffic}%</p>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() =>
                    variants.append({ label: `V${variants.fields.length + 1}`, destinationUrl: "", trafficPercentage: 1 })
                  }
                >
                  Add variant
                </Button>
              </div>
              {form.formState.errors.variants?.root?.message ? (
                <p className="text-sm text-destructive">{form.formState.errors.variants.root.message}</p>
              ) : null}
              {variants.fields.map((field, index) => (
                <div key={field.id} className="grid gap-3 rounded-md border p-3 sm:grid-cols-[0.6fr_1fr_7rem_auto]">
                  <Input placeholder="Label" {...form.register(`variants.${index}.label`)} />
                  <Input placeholder="https://example.com/a" {...form.register(`variants.${index}.destinationUrl`)} />
                  <Input type="number" min={1} max={99} {...form.register(`variants.${index}.trafficPercentage`)} />
                  <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    disabled={variants.fields.length <= 2}
                    onClick={() => variants.remove(index)}
                    aria-label="Remove variant"
                  >
                    <Trash2 className="size-4" />
                  </Button>
                </div>
              ))}
            </TabsContent>
          </Tabs>

          <div className="grid gap-4 sm:grid-cols-2">
            <FormField id="customSlug" label="Custom slug" error={form.formState.errors.customSlug}>
              <Input id="customSlug" placeholder="summer2026" {...form.register("customSlug")} />
            </FormField>
            <FormField id="maxClicks" label="Max clicks" error={form.formState.errors.maxClicks}>
              <Input id="maxClicks" type="number" min={1} placeholder="Unlimited" {...form.register("maxClicks")} />
            </FormField>
          </div>
          <FormField id="expiresAt" label="Expires at" error={form.formState.errors.expiresAt}>
            <Input id="expiresAt" type="datetime-local" {...form.register("expiresAt")} />
          </FormField>
          <Button className="w-full" type="submit" disabled={createLink.isPending}>
            Create link
          </Button>
        </form>
      </DialogContent>
    </Dialog>
  );
}
