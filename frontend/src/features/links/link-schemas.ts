import { z } from "zod";

const optionalSlug = z
  .string()
  .trim()
  .toLowerCase()
  .optional()
  .transform((value) => (value ? value : undefined))
  .refine((value) => !value || /^[a-z0-9-]{4,20}$/.test(value), {
    message: "Use 4-20 lowercase letters, numbers, or hyphens.",
  });

const optionalPositiveInt = z.coerce
  .number()
  .int("Must be a whole number.")
  .positive("Must be greater than zero.")
  .optional()
  .or(z.literal("").transform(() => undefined));

export const createLinkSchema = z
  .object({
    mode: z.enum(["single", "ab"]),
    destinationUrl: z.string().trim().url("Enter a valid destination URL.").optional().or(z.literal("")),
    customSlug: optionalSlug,
    expiresAt: z.string().optional(),
    maxClicks: optionalPositiveInt,
    variants: z.array(
      z.object({
        label: z.string().trim().min(1, "Label is required.").max(50),
        destinationUrl: z.string().trim(),
        trafficPercentage: z.coerce.number().int().min(1).max(99),
      }),
    ),
  })
  .superRefine((values, ctx) => {
    if (values.mode === "single" && !values.destinationUrl) {
      ctx.addIssue({
        code: "custom",
        path: ["destinationUrl"],
        message: "Destination URL is required.",
      });
    }

    if (values.mode === "ab") {
      if (values.variants.length < 2) {
        ctx.addIssue({
          code: "custom",
          path: ["variants"],
          message: "Add at least two variants.",
        });
      }
      const total = values.variants.reduce((sum, variant) => sum + Number(variant.trafficPercentage), 0);
      if (total !== 100) {
        ctx.addIssue({
          code: "custom",
          path: ["variants"],
          message: "Variant traffic must total 100%.",
        });
      }

      values.variants.forEach((variant, index) => {
        if (!variant.destinationUrl) {
          ctx.addIssue({
            code: "custom",
            path: ["variants", index, "destinationUrl"],
            message: "Destination URL is required.",
          });
          return;
        }

        const parsedUrl = z.string().url().safeParse(variant.destinationUrl);
        if (!parsedUrl.success) {
          ctx.addIssue({
            code: "custom",
            path: ["variants", index, "destinationUrl"],
            message: "Enter a valid destination URL.",
          });
        }
      });
    }
  });

export const updateLinkSchema = z.object({
  expiresAt: z.string().optional(),
  clearExpiresAt: z.boolean(),
  maxClicks: optionalPositiveInt,
  clearMaxClicks: z.boolean(),
});

export type CreateLinkInput = z.input<typeof createLinkSchema>;
export type CreateLinkOutput = z.output<typeof createLinkSchema>;
export type UpdateLinkInput = z.input<typeof updateLinkSchema>;
export type UpdateLinkOutput = z.output<typeof updateLinkSchema>;
