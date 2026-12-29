import { zodResolver } from "@hookform/resolvers/zod";
import { Loader2, MailCheck } from "lucide-react";
import { useForm } from "react-hook-form";
import { Link, useNavigate, useSearchParams } from "react-router-dom";
import { toast } from "sonner";
import { FormField } from "../../../components/form-field";
import { Button } from "../../../components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "../../../components/ui/card";
import { Input } from "../../../components/ui/input";
import { getErrorMessage } from "../../../lib/api-error";
import { authApi } from "../auth-api";
import { verifyEmailSchema, type VerifyEmailFormValues } from "../auth-schemas";
import { useAuth } from "../use-auth";

export function VerifyEmailPage() {
  const [params] = useSearchParams();
  const navigate = useNavigate();
  const { setAuthenticatedSession } = useAuth();
  const form = useForm<VerifyEmailFormValues>({
    resolver: zodResolver(verifyEmailSchema),
    defaultValues: { email: params.get("email") ?? "", otp: "" },
  });

  const onSubmit = form.handleSubmit(async (values) => {
    try {
      const response = await authApi.verifyEmail(values);
      setAuthenticatedSession(response);
      toast.success("Email verified. You are signed in.");
      navigate("/dashboard", { replace: true });
    } catch (error) {
      toast.error(getErrorMessage(error));
    }
  });

  const resend = async () => {
    const email = form.getValues("email");
    const result = await verifyEmailSchema.pick({ email: true }).safeParseAsync({ email });
    if (!result.success) {
      form.setError("email", { message: "Enter your email before resending." });
      return;
    }

    try {
      const response = await authApi.resendOtp(email);
      toast.success(response.message);
    } catch (error) {
      toast.error(getErrorMessage(error));
    }
  };

  return (
    <Card>
      <CardHeader>
        <div className="mb-2 grid size-10 place-items-center rounded-md bg-primary/10 text-primary">
          <MailCheck className="size-5" />
        </div>
        <CardTitle>Verify email</CardTitle>
        <CardDescription>Enter the one-time code sent to your inbox.</CardDescription>
      </CardHeader>
      <CardContent>
        <form className="space-y-4" onSubmit={onSubmit} noValidate>
          <FormField id="email" label="Email" error={form.formState.errors.email}>
            <Input id="email" type="email" autoComplete="email" {...form.register("email")} />
          </FormField>
          <FormField id="otp" label="Verification code" error={form.formState.errors.otp}>
            <Input id="otp" inputMode="numeric" autoComplete="one-time-code" {...form.register("otp")} />
          </FormField>
          <Button className="w-full" type="submit" disabled={form.formState.isSubmitting}>
            {form.formState.isSubmitting && <Loader2 className="size-4 animate-spin" />}
            Verify and continue
          </Button>
        </form>
        <div className="mt-5 flex items-center justify-between text-sm">
          <button className="font-medium text-primary hover:underline" type="button" onClick={resend}>
            Resend code
          </button>
          <Link className="text-muted-foreground hover:text-foreground" to="/login">
            Back to sign in
          </Link>
        </div>
      </CardContent>
    </Card>
  );
}
