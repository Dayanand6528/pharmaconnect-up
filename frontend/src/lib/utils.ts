import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

/** Formats ISO UTC timestamp strictly in Asia/Kolkata (IST) for display. */
export function formatIST(iso?: string | null): string {
  if (!iso) return '—';
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return '—';
  return new Intl.DateTimeFormat('en-IN', {
    timeZone: 'Asia/Kolkata',
    day: '2-digit',
    month: 'short',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hour12: true,
  }).format(d) + ' IST';
}

export function formatDateIST(iso?: string | null): string {
  if (!iso) return '—';
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return '—';
  return new Intl.DateTimeFormat('en-IN', {
    timeZone: 'Asia/Kolkata',
    day: '2-digit',
    month: 'short',
    year: 'numeric',
  }).format(d);
}

export function categoryLabel(cat: string, lang: 'en' | 'hi' = 'en'): string {
  const map: Record<string, { en: string; hi: string }> = {
    standalone_retail: { en: 'Standalone Retail Pharmacy', hi: 'स्वतंत्र खुदरा फार्मेसी' },
    hospital_inpatient: { en: 'Hospital / In-Patient Pharmacy', hi: 'अस्पताल / इन-पेशेंट फार्मेसी' },
    nursing_home: { en: 'Nursing Home Pharmacy', hi: 'नर्सिंग होम फार्मेसी' },
    clinic_dispensary: { en: 'Clinic / Dispensary', hi: 'क्लिनिक / औषधालय' },
    custom: { en: 'Other Configured Category', hi: 'अन्य निर्धारित श्रेणी' },
  };
  return map[cat]?.[lang] ?? cat.replace(/_/g, ' ');
}

export function availabilityLabel(status: string, lang: 'en' | 'hi' = 'en'): string {
  const map: Record<string, { en: string; hi: string }> = {
    in_stock: { en: 'In stock', hi: 'उपलब्ध' },
    out_of_stock: { en: 'Out of stock', hi: 'उपलब्ध नहीं' },
    temporarily_unavailable: { en: 'Temporarily unavailable', hi: 'अस्थायी रूप से अनुपलब्ध' },
    not_published: { en: 'Not published', hi: 'अप्रकाशित' },
  };
  return map[status]?.[lang] ?? status;
}

export function statusLabel(status: string): string {
  const map: Record<string, string> = {
    draft: 'Draft',
    submitted: 'Submitted for review',
    correction_requested: 'Correction requested',
    approved: 'Approved (platform)',
    published: 'Published',
    rejected: 'Rejected',
    suspended: 'Suspended',
    platform_reviewed: 'Platform reviewed',
    pending: 'Pending review',
    incomplete: 'Incomplete',
    not_applicable: 'Not applicable',
  };
  return map[status] ?? status.replace(/_/g, ' ');
}

export const PLATFORM_ROOT_DOMAIN =
  import.meta.env.VITE_PLATFORM_ROOT_DOMAIN || 'PLATFORM_ROOT_DOMAIN';

export function buildTenantDisplayUrl(slug: string): string {
  return `https://${slug}.${PLATFORM_ROOT_DOMAIN}`;
}

export function formatCurrencyINR(value?: string | number | null): string {
  if (value === null || value === undefined || value === '') return '—';
  const num = typeof value === 'string' ? Number(value) : value;
  if (!Number.isFinite(num)) return '—';
  return `₹${num.toFixed(2)}`;
}
