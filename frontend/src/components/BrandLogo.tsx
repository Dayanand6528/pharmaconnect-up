export function BrandLogo({ compact = false }: { compact?: boolean }) {
  return (
    <span className="inline-flex items-center gap-2.5 select-none">
      <svg
        width="38"
        height="38"
        viewBox="0 0 40 40"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
        className="h-9 w-9 shrink-0 drop-shadow-[0_2px_6px_rgba(11,51,60,0.16)]"
        aria-hidden="true"
      >
        <defs>
          <linearGradient id="pc-logo-grad" x1="4" y1="2" x2="36" y2="38" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stopColor="#0B333C" />
            <stop offset="100%" stopColor="#0F766E" />
          </linearGradient>
        </defs>
        <rect x="1" y="1" width="38" height="38" rx="11" fill="url(#pc-logo-grad)" />
        <rect x="1.5" y="1.5" width="37" height="37" rx="10.5" stroke="#FFFFFF" strokeOpacity="0.16" />
        {/* Transparency frame */}
        <path
          d="M11 16V13.5C11 12.1193 12.1193 11 13.5 11H16M24 11H26.5C27.8807 11 29 12.1193 29 13.5V16M29 24V26.5C29 27.8807 27.8807 29 26.5 29H24M16 29H13.5C12.1193 29 11 27.8807 11 26.5V24"
          stroke="#99F6E4"
          strokeWidth="2"
          strokeLinecap="round"
        />
        {/* Clean pharmacy cross */}
        <path
          d="M20 14.5V25.5M14.5 20H25.5"
          stroke="#FFFFFF"
          strokeWidth="3.2"
          strokeLinecap="round"
        />
      </svg>
      {!compact && (
        <span className="flex flex-col leading-tight">
          <span className="inline-flex items-center gap-1.5 text-[15px] font-bold tracking-tight text-navy-900">
            PharmaConnect
            <span className="rounded px-1.5 py-0.5 text-[10px] font-bold tracking-wider bg-navy-50 text-navy-700 border border-navy-100">
              UP
            </span>
          </span>
          <span className="text-[11px] font-medium text-slate-500">
            Pharmacy Transparency Platform
          </span>
        </span>
      )}
    </span>
  );
}
