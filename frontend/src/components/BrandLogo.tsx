import { ShieldCheck } from 'lucide-react';

export function BrandLogo({ compact = false }: { compact?: boolean }) {
  return (
    <span className="inline-flex items-center gap-2.5 font-semibold text-navy-900">
      <span className="flex h-9 w-9 items-center justify-center rounded-md bg-navy-900 text-white">
        <ShieldCheck className="h-5 w-5" aria-hidden="true" />
      </span>
      {!compact && (
        <span className="flex flex-col leading-tight">
          <span className="text-base tracking-tight">PharmaConnect UP</span>
          <span className="text-[11px] font-normal text-slate-500">
            Information Transparency Portal
          </span>
        </span>
      )}
    </span>
  );
}
