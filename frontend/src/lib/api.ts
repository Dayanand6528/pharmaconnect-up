const API_BASE = (import.meta.env.VITE_API_BASE_URL || '').replace(/\/$/, '');

export function getStoredToken(): string | null {
  try {
    return localStorage.getItem('pc_up_token');
  } catch {
    return null;
  }
}

export function setStoredToken(token: string | null) {
  try {
    if (token) localStorage.setItem('pc_up_token', token);
    else localStorage.removeItem('pc_up_token');
  } catch {
    // ignore storage errors
  }
}

export class ApiClientError extends Error {
  status: number;
  code: string;
  issues?: Array<{ field: string; message: string }>;

  constructor(status: number, message: string, code = 'error', issues?: Array<{ field: string; message: string }>) {
    super(message);
    this.status = status;
    this.code = code;
    this.issues = issues;
  }
}

export async function apiRequest<T = any>(
  path: string,
  options: RequestInit & { tenantHost?: string } = {}
): Promise<T> {
  const { tenantHost, headers, body, ...rest } = options;
  const h = new Headers(headers);
  if (!(body instanceof FormData) && !h.has('Content-Type')) {
    h.set('Content-Type', 'application/json');
  }
  const token = getStoredToken();
  if (token && !h.has('Authorization')) {
    h.set('Authorization', `Bearer ${token}`);
  }
  if (tenantHost) {
    h.set('X-Tenant-Host', tenantHost);
  }

  const res = await fetch(`${API_BASE}${path}`, {
    ...rest,
    headers: h,
    body,
  });

  if (!res.ok) {
    let errData: any = null;
    try {
      errData = await res.json();
    } catch {
      // ignore non-json error
    }
    throw new ApiClientError(
      res.status,
      errData?.error || `Request failed (${res.status})`,
      errData?.code || 'http_error',
      errData?.issues
    );
  }

  const ct = res.headers.get('content-type') || '';
  if (ct.includes('application/json')) {
    return (await res.json()) as T;
  }
  return (await res.text()) as unknown as T;
}

export function buildApiUrl(path: string): string {
  return `${API_BASE}${path}`;
}

// ============================================================================
// Typed Public Pharmacy Payload (matches Rust allowlisted DTO exactly)
// ============================================================================
export interface PublicPharmacyPage {
  pharmacy_id: string;
  website_slug: string;
  public_url: string;
  registered_firm_name: string;
  public_display_name: string;
  pharmacy_category: string;
  custom_category_label?: string | null;
  licence_holder_name: string;
  licensed_premises_address: string;
  city_town?: string | null;
  district: string;
  state: string;
  pincode: string;
  public_phone?: string | null;
  public_email?: string | null;
  opening_hours_note?: string | null;
  opening_hours_note_hi?: string | null;
  holiday_note?: string | null;
  holiday_note_hi?: string | null;
  pricing_disclosure_enabled: boolean;
  last_stock_published_at?: string | null;
  published_at?: string | null;
  licences: Array<{
    licence_id: string;
    licence_form_type: string;
    licence_number: string;
    licence_holder_name: string;
    issuing_authority: string;
    issue_date?: string | null;
    validity_type: string;
    valid_until?: string | null;
    renewal_status: string;
    verification_status: string;
  }>;
  pharmacists: Array<{
    pharmacist_id: string;
    full_name: string;
    qualification?: string | null;
    state_pharmacy_council: string;
    registration_number: string;
    shift_note?: string | null;
    consented_public_photo_path?: string | null;
  }>;
  inventory: Array<{
    inventory_id: string;
    medicine_name: string;
    brand_name?: string | null;
    generic_name?: string | null;
    composition?: string | null;
    strength?: string | null;
    dosage_form?: string | null;
    pack_size?: string | null;
    manufacturer?: string | null;
    availability_status: string;
    mrp_amount?: string | null;
    published_at?: string | null;
  }>;
  hospital_prices: Array<{
    price_id: string;
    manufacturer: string;
    brand_name: string;
    generic_composition: string;
    strength?: string | null;
    pack_size?: string | null;
    ptr_amount?: string | null;
    ptc_amount?: string | null;
    mrp_amount?: string | null;
    effective_date: string;
    last_updated_at: string;
  }>;
  disclaimers: {
    availability_en: string;
    availability_hi: string;
    platform_en: string;
    platform_hi: string;
  };
}
