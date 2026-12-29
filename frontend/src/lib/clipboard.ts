import { toast } from "sonner";

export async function copyToClipboard(value: string, label = "Copied") {
  try {
    await navigator.clipboard.writeText(value);
    toast.success(label);
  } catch {
    toast.error("Clipboard access was blocked by the browser.");
  }
}
