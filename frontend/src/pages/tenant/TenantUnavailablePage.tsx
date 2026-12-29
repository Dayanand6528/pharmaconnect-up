import { ShieldAlert } from 'lucide-react';
import { Button, Card, CardContent } from '@/components/ui/primitives';

export function TenantUnavailablePage({
  tenantHost,
  reason,
}: {
  tenantHost: string;
  reason?: string;
}) {
  return (
    <div className="min-h-screen bg-slate-50 flex items-center justify-center p-4">
      <Card className="max-w-lg w-full">
        <CardContent className="py-10 text-center space-y-4">
          <div className="mx-auto flex h-12 w-12 items-center justify-center rounded-full bg-slate-100 text-navy-800">
            <ShieldAlert className="h-6 w-6" aria-hidden="true" />
          </div>
          <h1 className="text-xl font-bold text-navy-900">Pharmacy Page Unavailable</h1>
          <p className="text-sm text-slate-600">
            The requested address <code className="bg-slate-100 px-1.5 py-0.5 rounded">{tenantHost}</code> is not currently active, published, or verified on this platform.
          </p>
          {reason && <p className="text-xs text-slate-500">{reason}</p>}
          <p className="text-xs text-slate-500">
            Unpublished drafts, suspended pharmacies, reserved hostnames, and unknown subdomains never display another pharmacy’s data.
          </p>
          <div className="pt-2">
            <a href="/">
              <Button variant="outline">Return to platform home</Button>
            </a>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
