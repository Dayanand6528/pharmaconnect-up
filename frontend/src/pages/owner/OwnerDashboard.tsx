import { useEffect, useState } from 'react';
import { Link, useLocation } from 'react-router-dom';
import {
  Bell,
  ClipboardList,
  Download,
  ExternalLink,
  FilePlus2,
  History,
  LayoutDashboard,
  Pill,
  Printer,
  QrCode,
  ShieldCheck,
  Upload,
  UserCheck,
} from 'lucide-react';
import { QRCodeSVG } from 'qrcode.react';
import { DashboardLayout } from '@/components/DashboardLayout';
import {
  Alert,
  Badge,
  Button,
  Card,
  CardContent,
  CardHeader,
  CardTitle,
  Input,
  Label,
  Select,
  TableWrapper,
  Textarea,
} from '@/components/ui/primitives';
import { apiRequest, buildApiUrl, getStoredToken } from '@/lib/api';
import { categoryLabel, formatCurrencyINR, formatDateIST, formatIST, statusLabel } from '@/lib/utils';

export function OwnerDashboard() {
  const location = useLocation();
  const section = location.pathname.replace(/^\/dashboard\/?/, '') || 'overview';

  const [pharmacies, setPharmacies] = useState<any[]>([]);
  const [selectedId, setSelectedId] = useState<string>('');
  const [detail, setDetail] = useState<any | null>(null);
  const [history, setHistory] = useState<any | null>(null);
  const [notifications, setNotifications] = useState<any[]>([]);
  const [msg, setMsg] = useState<{ type: 'success' | 'error' | 'info'; text: string } | null>(null);

  const loadList = async () => {
    try {
      const res = await apiRequest<{ items: any[] }>('/api/v1/owner/pharmacies');
      setPharmacies(res.items || []);
      if (!selectedId && res.items?.length) setSelectedId(res.items[0].pharmacy_id);
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message || 'Unable to load pharmacies.' });
    }
  };

  const loadDetail = async (id: string) => {
    if (!id) return;
    try {
      const [d, h] = await Promise.all([
        apiRequest(`/api/v1/owner/pharmacies/${id}`),
        apiRequest(`/api/v1/owner/pharmacies/${id}/history`),
      ]);
      setDetail(d);
      setHistory(h);
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  useEffect(() => {
    loadList();
    apiRequest<{ items: any[] }>('/api/v1/owner/notifications')
      .then((r) => setNotifications(r.items || []))
      .catch(() => {});
  }, []);

  useEffect(() => {
    if (selectedId) loadDetail(selectedId);
  }, [selectedId]);

  const navItems = [
    { to: '/dashboard', label: 'Overview', icon: <LayoutDashboard className="h-4 w-4" /> },
    { to: '/dashboard/onboarding', label: 'Onboarding Wizard', icon: <FilePlus2 className="h-4 w-4" /> },
    { to: '/dashboard/licences', label: 'Licences & Evidence', icon: <ShieldCheck className="h-4 w-4" /> },
    { to: '/dashboard/pharmacists', label: 'Pharmacists & Consent', icon: <UserCheck className="h-4 w-4" /> },
    { to: '/dashboard/stock', label: 'Stock & Import', icon: <Pill className="h-4 w-4" /> },
    { to: '/dashboard/pricing', label: 'Conditional Pricing', icon: <ClipboardList className="h-4 w-4" /> },
    { to: '/dashboard/qr', label: 'QR & Counter Poster', icon: <QrCode className="h-4 w-4" /> },
    { to: '/dashboard/history', label: 'History & Checklist', icon: <History className="h-4 w-4" /> },
    { to: '/dashboard/notifications', label: 'Notifications', icon: <Bell className="h-4 w-4" /> },
  ];

  return (
    <DashboardLayout title="Pharmacy Owner Dashboard" items={navItems}>
      <div className="space-y-6">
        {/* Tenant selector */}
        {pharmacies.length > 0 && section !== 'onboarding' && (
          <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3 bg-white border border-slate-200 rounded-lg p-4 no-print">
            <div>
              <div className="text-xs text-slate-500">Active pharmacy workspace</div>
              <div className="font-semibold text-navy-900">
                {detail?.profile?.public_display_name || 'Select pharmacy'}
              </div>
            </div>
            <div className="flex flex-wrap items-center gap-2">
              <Select
                value={selectedId}
                onChange={(e) => setSelectedId(e.target.value)}
                className="sm:w-72"
              >
                {pharmacies.map((p) => (
                  <option key={p.pharmacy_id} value={p.pharmacy_id}>
                    {p.public_display_name} ({statusLabel(p.publication_status)})
                  </option>
                ))}
              </Select>
              {detail?.profile?.website_slug && detail?.profile?.publication_status === 'published' && (
                <Link to={`/?preview_tenant=${encodeURIComponent(detail.profile.website_slug)}`}>
                  <Button variant="outline" size="sm">
                    <ExternalLink className="h-4 w-4" /> View public page
                  </Button>
                </Link>
              )}
            </div>
          </div>
        )}

        {msg && <Alert variant={msg.type === 'error' ? 'error' : msg.type === 'success' ? 'success' : 'info'}>{msg.text}</Alert>}

        {section === 'overview' && (
          <OverviewSection detail={detail} history={history} onSubmitReview={async () => {
            if (!selectedId) return;
            try {
              await apiRequest(`/api/v1/owner/pharmacies/${selectedId}/submit`, {
                method: 'POST',
                body: JSON.stringify({ owner_declaration_accepted: true }),
              });
              setMsg({ type: 'success', text: 'Application submitted for platform review.' });
              await loadDetail(selectedId);
            } catch (e: any) {
              setMsg({ type: 'error', text: e.message });
            }
          }} />
        )}

        {section === 'onboarding' && (
          <OnboardingSection onCreated={async (newId) => {
            await loadList();
            setSelectedId(newId);
            setMsg({ type: 'success', text: 'Draft pharmacy created! Now add licences, pharmacist records, and stock.' });
          }} setMsg={setMsg} />
        )}

        {section === 'licences' && detail && (
          <LicencesSection pharmacyId={selectedId} licences={detail.licences || []} refresh={() => loadDetail(selectedId)} setMsg={setMsg} />
        )}

        {section === 'pharmacists' && detail && (
          <PharmacistsSection pharmacyId={selectedId} pharmacists={detail.pharmacists || []} refresh={() => loadDetail(selectedId)} setMsg={setMsg} />
        )}

        {section === 'stock' && detail && (
          <StockSection pharmacyId={selectedId} inventory={detail.inventory || []} refresh={() => loadDetail(selectedId)} setMsg={setMsg} />
        )}

        {section === 'pricing' && detail && (
          <PricingSection pharmacyId={selectedId} profile={detail.profile} prices={detail.hospital_prices || []} refresh={() => loadDetail(selectedId)} setMsg={setMsg} />
        )}

        {section === 'qr' && detail && (
          <QrPosterSection pharmacyId={selectedId} profile={detail.profile} />
        )}

        {section === 'history' && history && (
          <HistoryChecklistSection history={history} />
        )}

        {section === 'notifications' && (
          <NotificationsSection items={notifications} />
        )}

        {!detail && section !== 'onboarding' && section !== 'notifications' && (
          <Card>
            <CardContent className="py-10 text-center space-y-3">
              <p className="text-sm text-slate-600">No pharmacy profile found for this account yet.</p>
              <Link to="/dashboard/onboarding">
                <Button>Start Onboarding Wizard</Button>
              </Link>
            </CardContent>
          </Card>
        )}
      </div>
    </DashboardLayout>
  );
}

function OverviewSection({
  detail,
  history,
  onSubmitReview,
}: {
  detail: any;
  history: any;
  onSubmitReview: () => void;
}) {
  if (!detail) return null;
  const p = detail.profile;
  const pendingItems = (history?.checklist || []).filter((c: any) => c.status === 'incomplete' && c.applicability === 'applicable');

  return (
    <div className="space-y-6">
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <Card><CardContent className="p-4">
          <div className="text-xs text-slate-500">Publication state</div>
          <div className="mt-1 font-semibold text-navy-900">{statusLabel(p.publication_status)}</div>
        </CardContent></Card>
        <Card><CardContent className="p-4">
          <div className="text-xs text-slate-500">Last stock publication</div>
          <div className="mt-1 font-semibold text-navy-900 text-sm">{formatIST(p.last_stock_published_at)}</div>
        </CardContent></Card>
        <Card><CardContent className="p-4">
          <div className="text-xs text-slate-500">Next update due (IST)</div>
          <div className="mt-1 font-semibold text-navy-900 text-sm">{formatIST(p.next_stock_due_at)}</div>
        </CardContent></Card>
        <Card><CardContent className="p-4">
          <div className="text-xs text-slate-500">Profile setup tasks open</div>
          <div className="mt-1 font-semibold text-navy-900">{pendingItems.length} task(s)</div>
        </CardContent></Card>
      </div>

      <Card>
        <CardHeader><CardTitle>Pharmacy Summary</CardTitle></CardHeader>
        <CardContent className="grid grid-cols-1 md:grid-cols-2 gap-4 text-sm">
          <div><span className="text-slate-500">Registered firm:</span> <strong>{p.registered_firm_name}</strong></div>
          <div><span className="text-slate-500">Category:</span> <strong>{categoryLabel(p.pharmacy_category)}</strong></div>
          <div><span className="text-slate-500">Subdomain URL:</span> <code className="text-xs bg-slate-100 px-1.5 py-0.5 rounded">{p.public_url || 'Not chosen'}</code></div>
          <div><span className="text-slate-500">District / PIN:</span> {p.district} — {p.pincode}</div>
          <div><span className="text-slate-500">Drug licences recorded:</span> {(detail.licences || []).length}</div>
          <div><span className="text-slate-500">Pharmacists recorded:</span> {(detail.pharmacists || []).length}</div>
          <div><span className="text-slate-500">Inventory items:</span> {(detail.inventory || []).length}</div>
          <div><span className="text-slate-500">PTR/PTC pricing mode:</span> {p.pricing_disclosure_enabled ? 'Enabled (hospital/in-patient)' : 'Not applicable / disabled'}</div>
        </CardContent>
      </Card>

      {(p.publication_status === 'draft' || p.publication_status === 'correction_requested') && (
        <Card>
          <CardContent className="p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
            <div className="text-sm text-slate-700">
              Ready to request platform review? Ensure at least one drug licence, one pharmacist record, one medicine row, and a valid subdomain slug are saved.
            </div>
            <Button onClick={onSubmitReview}>Submit for platform review</Button>
          </CardContent>
        </Card>
      )}
    </div>
  );
}

function OnboardingSection({
  onCreated,
  setMsg,
}: {
  onCreated: (id: string) => void;
  setMsg: (m: any) => void;
}) {
  const [form, setForm] = useState({
    registered_firm_name: '',
    public_display_name: '',
    pharmacy_category: 'standalone_retail',
    ownership_type: 'proprietorship',
    licence_holder_name: '',
    licensed_premises_address: '',
    district: 'Lucknow',
    pincode: '226010',
    public_phone: '',
    public_email: '',
    opening_hours_note: '',
    website_slug: '',
  });
  const [slugCheck, setSlugCheck] = useState<{ available: boolean; reason?: string; preview_url?: string } | null>(null);

  const checkSlug = async () => {
    if (!form.website_slug.trim()) return;
    try {
      const res = await apiRequest(`/api/v1/public/slug-check?slug=${encodeURIComponent(form.website_slug.trim())}`);
      setSlugCheck(res);
    } catch (e: any) {
      setSlugCheck({ available: false, reason: e.message });
    }
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const res = await apiRequest<{ pharmacy_id: string }>('/api/v1/owner/pharmacies', {
        method: 'POST',
        body: JSON.stringify(form),
      });
      onCreated(res.pharmacy_id);
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle>Create Pharmacy Profile Draft</CardTitle>
        <p className="text-xs text-slate-500 mt-1">
          Incomplete drafts are never published. Do not enter Aadhaar, PAN, home address, or bank details.
        </p>
      </CardHeader>
      <CardContent>
        <form onSubmit={handleSubmit} className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div>
            <Label>Registered Firm Name *</Label>
            <Input required value={form.registered_firm_name} onChange={(e) => setForm({ ...form, registered_firm_name: e.target.value })} />
          </div>
          <div>
            <Label>Public Display Name *</Label>
            <Input required value={form.public_display_name} onChange={(e) => setForm({ ...form, public_display_name: e.target.value })} />
          </div>
          <div>
            <Label>Pharmacy Category *</Label>
            <Select value={form.pharmacy_category} onChange={(e) => setForm({ ...form, pharmacy_category: e.target.value })}>
              <option value="standalone_retail">Standalone Retail Pharmacy (PTR/PTC off by default)</option>
              <option value="hospital_inpatient">Hospital / In-Patient Pharmacy</option>
              <option value="nursing_home">Nursing Home Pharmacy</option>
              <option value="clinic_dispensary">Clinic / Dispensary</option>
            </Select>
          </div>
          <div>
            <Label>Ownership Type *</Label>
            <Select value={form.ownership_type} onChange={(e) => setForm({ ...form, ownership_type: e.target.value })}>
              <option value="proprietorship">Proprietorship</option>
              <option value="partnership">Partnership</option>
              <option value="private_limited">Private Limited</option>
              <option value="trust_hospital">Trust / Hospital</option>
              <option value="llp">LLP</option>
            </Select>
          </div>
          <div>
            <Label>Licence Holder Name *</Label>
            <Input required value={form.licence_holder_name} onChange={(e) => setForm({ ...form, licence_holder_name: e.target.value })} />
          </div>
          <div className="grid grid-cols-2 gap-3">
            <div>
              <Label>District (UP) *</Label>
              <Input required value={form.district} onChange={(e) => setForm({ ...form, district: e.target.value })} />
            </div>
            <div>
              <Label>PIN Code *</Label>
              <Input required pattern="[1-9][0-9]{5}" value={form.pincode} onChange={(e) => setForm({ ...form, pincode: e.target.value })} />
            </div>
          </div>
          <div className="md:col-span-2">
            <Label>Licensed Premises Address *</Label>
            <Textarea required rows={2} value={form.licensed_premises_address} onChange={(e) => setForm({ ...form, licensed_premises_address: e.target.value })} />
          </div>
          <div>
            <Label>Approved Public Phone</Label>
            <Input value={form.public_phone} onChange={(e) => setForm({ ...form, public_phone: e.target.value })} />
          </div>
          <div>
            <Label>Opening Hours Note</Label>
            <Input value={form.opening_hours_note} onChange={(e) => setForm({ ...form, opening_hours_note: e.target.value })} placeholder="Mon–Sat: 9:00 AM – 9:00 PM" />
          </div>
          <div className="md:col-span-2">
            <Label>Requested Subdomain Slug (lowercase, numbers, hyphens)</Label>
            <div className="flex gap-2">
              <Input
                value={form.website_slug}
                onChange={(e) => {
                  setForm({ ...form, website_slug: e.target.value.toLowerCase() });
                  setSlugCheck(null);
                }}
                placeholder="example-medical-lucknow"
              />
              <Button variant="outline" onClick={checkSlug}>Check availability</Button>
            </div>
            {slugCheck && (
              <p className={`mt-1 text-xs ${slugCheck.available ? 'text-trust-700' : 'text-red-700'}`}>
                {slugCheck.available
                  ? `Available! Preview URL: ${slugCheck.preview_url}`
                  : slugCheck.reason}
              </p>
            )}
          </div>
          <div className="md:col-span-2 pt-2">
            <Button type="submit">Save Draft Profile</Button>
          </div>
        </form>
      </CardContent>
    </Card>
  );
}

function LicencesSection({
  pharmacyId,
  licences,
  refresh,
  setMsg,
}: {
  pharmacyId: string;
  licences: any[];
  refresh: () => void;
  setMsg: (m: any) => void;
}) {
  const [form, setForm] = useState({
    licence_form_type: 'Form 20 (Retail)',
    licence_number: '',
    licence_holder_name: '',
    validity_type: 'perpetual_retention',
    valid_until: '',
  });

  const add = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/licences`, {
        method: 'POST',
        body: JSON.stringify({
          ...form,
          valid_until: form.valid_until || null,
        }),
      });
      setForm({ ...form, licence_number: '' });
      setMsg({ type: 'success', text: 'Licence record added for platform review.' });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  const uploadEvidence = async (licenceId: string, file: File) => {
    const fd = new FormData();
    fd.append('file', file);
    try {
      await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/licences/${licenceId}/evidence`, {
        method: 'POST',
        body: fd,
      });
      setMsg({ type: 'success', text: 'Private evidence uploaded securely (never publicly accessible).' });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  return (
    <div className="space-y-6">
      <Card>
        <CardHeader><CardTitle>Add Drug Licence</CardTitle></CardHeader>
        <CardContent>
          <form onSubmit={add} className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div>
              <Label>Licence Form / Type</Label>
              <Select value={form.licence_form_type} onChange={(e) => setForm({ ...form, licence_form_type: e.target.value })}>
                <option>Form 20 (Retail)</option>
                <option>Form 21 (Schedule C/C1)</option>
                <option>Form 20B (Wholesale)</option>
                <option>Form 21B (Wholesale C/C1)</option>
                <option>Form 20 (Hospital Pharmacy)</option>
              </Select>
            </div>
            <div>
              <Label>Licence Number *</Label>
              <Input required value={form.licence_number} onChange={(e) => setForm({ ...form, licence_number: e.target.value })} />
            </div>
            <div>
              <Label>Licence Holder Name *</Label>
              <Input required value={form.licence_holder_name} onChange={(e) => setForm({ ...form, licence_holder_name: e.target.value })} />
            </div>
            <div>
              <Label>Validity Type</Label>
              <Select value={form.validity_type} onChange={(e) => setForm({ ...form, validity_type: e.target.value })}>
                <option value="perpetual_retention">Perpetual / Periodic retention fee</option>
                <option value="date_bound">Date-bound expiry</option>
                <option value="renewal_pending">Renewal pending</option>
              </Select>
            </div>
            {form.validity_type === 'date_bound' && (
              <div>
                <Label>Valid Until</Label>
                <Input type="date" value={form.valid_until} onChange={(e) => setForm({ ...form, valid_until: e.target.value })} />
              </div>
            )}
            <div className="md:col-span-2">
              <Button type="submit">Add licence record</Button>
            </div>
          </form>
        </CardContent>
      </Card>

      <Card>
        <CardHeader><CardTitle>Recorded Drug Licences ({licences.length})</CardTitle></CardHeader>
        <CardContent>
          <TableWrapper>
            <thead className="bg-slate-50 text-xs uppercase text-slate-600">
              <tr>
                <th className="px-3 py-2">Form</th>
                <th className="px-3 py-2">Number</th>
                <th className="px-3 py-2">Review Status</th>
                <th className="px-3 py-2">Private Evidence</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {licences.map((lic) => (
                <tr key={lic.licence_id}>
                  <td className="px-3 py-2 font-medium">{lic.licence_form_type}</td>
                  <td className="px-3 py-2 font-mono text-xs">{lic.licence_number}</td>
                  <td className="px-3 py-2"><Badge>{statusLabel(lic.verification_status)}</Badge></td>
                  <td className="px-3 py-2 text-xs">
                    <div className="flex items-center gap-2">
                      <span>{lic.has_evidence ? lic.private_evidence_name || 'Uploaded (private)' : 'Not uploaded'}</span>
                      <label className="cursor-pointer text-navy-700 font-medium hover:underline">
                        Upload PDF/Img
                        <input
                          type="file"
                          className="hidden"
                          accept=".pdf,.png,.jpg,.jpeg,.webp"
                          onChange={(e) => {
                            const f = e.target.files?.[0];
                            if (f) uploadEvidence(lic.licence_id, f);
                          }}
                        />
                      </label>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </TableWrapper>
        </CardContent>
      </Card>
    </div>
  );
}

function PharmacistsSection({
  pharmacyId,
  pharmacists,
  refresh,
  setMsg,
}: {
  pharmacyId: string;
  pharmacists: any[];
  refresh: () => void;
  setMsg: (m: any) => void;
}) {
  const [form, setForm] = useState({
    full_name: '',
    qualification: 'B.Pharm',
    registration_number: '',
    shift_note: '',
  });

  const add = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/pharmacists`, {
        method: 'POST',
        body: JSON.stringify(form),
      });
      setForm({ full_name: '', qualification: 'B.Pharm', registration_number: '', shift_note: '' });
      setMsg({ type: 'success', text: 'Pharmacist record saved.' });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  const setConsent = async (pharmacistId: string, granted: boolean) => {
    try {
      await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/pharmacists/${pharmacistId}/consent`, {
        method: 'POST',
        body: JSON.stringify({
          consent_granted: granted,
          consent_text_version: 'v1.0',
          withdrawal_reason: granted ? undefined : 'Withdrawn via owner dashboard',
        }),
      });
      setMsg({
        type: 'success',
        text: granted
          ? 'Explicit photo display consent recorded.'
          : 'Consent withdrawn. Public photo reference removed immediately and cache invalidated.',
      });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  return (
    <div className="space-y-6">
      <Card>
        <CardHeader><CardTitle>Add Registered Pharmacist</CardTitle></CardHeader>
        <CardContent>
          <form onSubmit={add} className="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div><Label>Full Name *</Label><Input required value={form.full_name} onChange={(e) => setForm({ ...form, full_name: e.target.value })} /></div>
            <div><Label>UP State Pharmacy Council Reg. No. *</Label><Input required value={form.registration_number} onChange={(e) => setForm({ ...form, registration_number: e.target.value })} /></div>
            <div><Label>Qualification</Label><Input value={form.qualification} onChange={(e) => setForm({ ...form, qualification: e.target.value })} /></div>
            <div><Label>Shift Note (optional)</Label><Input value={form.shift_note} onChange={(e) => setForm({ ...form, shift_note: e.target.value })} /></div>
            <div className="md:col-span-2"><Button type="submit">Add Pharmacist</Button></div>
          </form>
        </CardContent>
      </Card>

      <Card>
        <CardHeader><CardTitle>Pharmacists & Photo Consent Ledger</CardTitle></CardHeader>
        <CardContent className="space-y-3">
          {pharmacists.map((ph) => (
            <div key={ph.pharmacist_id} className="rounded-md border border-slate-200 p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <div className="text-sm">
                <div className="font-semibold text-navy-900">{ph.full_name}</div>
                <div className="text-xs text-slate-600">{ph.state_pharmacy_council} · <span className="font-mono">{ph.registration_number}</span></div>
                <div className="mt-1 flex gap-2">
                  <Badge variant={ph.photo_consent_active ? 'green' : 'neutral'}>
                    {ph.photo_consent_active ? 'Photo consent active' : 'No public photo consent'}
                  </Badge>
                  <Badge>{statusLabel(ph.verification_status)}</Badge>
                </div>
              </div>
              <div className="flex gap-2">
                {!ph.photo_consent_active ? (
                  <Button variant="outline" size="sm" onClick={() => setConsent(ph.pharmacist_id, true)}>
                    Record photo consent
                  </Button>
                ) : (
                  <Button variant="danger" size="sm" onClick={() => setConsent(ph.pharmacist_id, false)}>
                    Withdraw photo consent
                  </Button>
                )}
              </div>
            </div>
          ))}
        </CardContent>
      </Card>
    </div>
  );
}

function StockSection({
  pharmacyId,
  inventory,
  refresh,
  setMsg,
}: {
  pharmacyId: string;
  inventory: any[];
  refresh: () => void;
  setMsg: (m: any) => void;
}) {
  const [form, setForm] = useState({
    medicine_name: '',
    brand_name: '',
    generic_name: '',
    strength: '',
    pack_size: '',
    availability_status: 'in_stock',
    private_quantity: '',
  });
  const [importBatch, setImportBatch] = useState<any | null>(null);

  const saveDraftItem = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/inventory`, {
        method: 'POST',
        body: JSON.stringify({
          ...form,
          private_quantity: form.private_quantity ? Number(form.private_quantity) : null,
        }),
      });
      setForm({ ...form, medicine_name: '', brand_name: '', generic_name: '', strength: '', pack_size: '', private_quantity: '' });
      setMsg({ type: 'info', text: 'Draft item saved. Click “Publish Stock List” to refresh Last Updated.' });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  const publishNow = async () => {
    try {
      const res = await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/inventory/publish`, { method: 'POST' });
      setMsg({ type: 'success', text: `Published ${res.item_count} item(s). Next update due ${formatIST(res.next_stock_due_at)}.` });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  const uploadFile = async (file: File) => {
    const fd = new FormData();
    fd.append('file', file);
    try {
      const res = await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/imports`, { method: 'POST', body: fd });
      setImportBatch(res);
      setMsg({
        type: res.status === 'validated' ? 'info' : 'error',
        text: res.note,
      });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  const publishBatch = async () => {
    if (!importBatch?.batch_id) return;
    try {
      const res = await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/imports/${importBatch.batch_id}/publish`, {
        method: 'POST',
      });
      setMsg({ type: 'success', text: `Import published (${res.items_published} items). Last Updated refreshed.` });
      setImportBatch(null);
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  return (
    <div className="space-y-6">
      {/* CSV/XLSX Import Card */}
      <Card>
        <CardHeader className="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
          <div>
            <CardTitle className="flex items-center gap-2"><Upload className="h-4 w-4" /> CSV / XLSX Safe Stock Import</CardTitle>
            <p className="text-xs text-slate-500 mt-1">Failed imports never erase or corrupt your previous published list.</p>
          </div>
          <a href="/templates/stock_import_template.csv" download>
            <Button variant="outline" size="sm"><Download className="h-4 w-4" /> Download CSV template</Button>
          </a>
        </CardHeader>
        <CardContent className="space-y-4">
          <input
            type="file"
            accept=".csv,.xlsx"
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) uploadFile(f);
            }}
            className="text-sm"
          />
          {importBatch && (
            <div className="rounded-md border border-slate-200 p-4 space-y-3 bg-slate-50 text-xs">
              <div className="flex flex-wrap gap-3">
                <span>Status: <strong>{importBatch.status}</strong></span>
                <span>Total: <strong>{importBatch.total_rows}</strong></span>
                <span>Valid: <strong>{importBatch.valid_rows}</strong></span>
                <span>Errors: <strong>{importBatch.error_rows}</strong></span>
                <span>Duplicates: <strong>{importBatch.duplicate_rows}</strong></span>
              </div>
              {importBatch.errors?.length > 0 && (
                <div className="space-y-1 text-red-700">
                  {importBatch.errors.map((err: any, i: number) => (
                    <div key={i}>Row {err.row_number} ({err.field}): {err.message}</div>
                  ))}
                </div>
              )}
              {importBatch.status === 'validated' && (
                <Button variant="success" size="sm" onClick={publishBatch}>Confirm & Publish Import Batch</Button>
              )}
            </div>
          )}
        </CardContent>
      </Card>

      {/* Manual Entry */}
      <Card>
        <CardHeader className="flex flex-row items-center justify-between">
          <CardTitle>Manual Medicine Entry (Draft)</CardTitle>
          <Button variant="success" size="sm" onClick={publishNow}>Publish Stock List</Button>
        </CardHeader>
        <CardContent>
          <form onSubmit={saveDraftItem} className="grid grid-cols-1 md:grid-cols-3 gap-3">
            <div><Label>Medicine Name *</Label><Input required value={form.medicine_name} onChange={(e) => setForm({ ...form, medicine_name: e.target.value })} /></div>
            <div><Label>Brand Name</Label><Input value={form.brand_name} onChange={(e) => setForm({ ...form, brand_name: e.target.value })} /></div>
            <div><Label>Generic / Composition</Label><Input value={form.generic_name} onChange={(e) => setForm({ ...form, generic_name: e.target.value })} /></div>
            <div><Label>Availability</Label>
              <Select value={form.availability_status} onChange={(e) => setForm({ ...form, availability_status: e.target.value })}>
                <option value="in_stock">In stock</option>
                <option value="temporarily_unavailable">Temporarily unavailable</option>
                <option value="out_of_stock">Out of stock</option>
                <option value="not_published">Not published (draft)</option>
              </Select>
            </div>
            <div><Label>Private Quantity (never public)</Label><Input type="number" min={0} value={form.private_quantity} onChange={(e) => setForm({ ...form, private_quantity: e.target.value })} /></div>
            <div className="flex items-end"><Button type="submit" className="w-full">Save Draft Item</Button></div>
          </form>
        </CardContent>
      </Card>

      {/* Current List */}
      <Card>
        <CardHeader><CardTitle>Current Inventory ({inventory.length})</CardTitle></CardHeader>
        <CardContent>
          <TableWrapper>
            <thead className="bg-slate-50 text-xs uppercase text-slate-600">
              <tr>
                <th className="px-3 py-2">Medicine</th>
                <th className="px-3 py-2">Availability</th>
                <th className="px-3 py-2">Private Qty</th>
                <th className="px-3 py-2">Published</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {inventory.map((it) => (
                <tr key={it.inventory_id}>
                  <td className="px-3 py-2 font-medium">{it.medicine_name}</td>
                  <td className="px-3 py-2"><Badge>{it.availability_status}</Badge></td>
                  <td className="px-3 py-2 text-xs text-slate-500">{it.private_quantity ?? '—'} (private)</td>
                  <td className="px-3 py-2 text-xs">{formatIST(it.published_at)}</td>
                </tr>
              ))}
            </tbody>
          </TableWrapper>
        </CardContent>
      </Card>
    </div>
  );
}

function PricingSection({
  pharmacyId,
  profile,
  prices,
  refresh,
  setMsg,
}: {
  pharmacyId: string;
  profile: any;
  prices: any[];
  refresh: () => void;
  setMsg: (m: any) => void;
}) {
  const [form, setForm] = useState({
    medicine_name: '',
    manufacturer: '',
    brand_name: '',
    generic_composition: '',
    ptr_amount: '',
    ptc_amount: '',
    mrp_amount: '',
    private_invoice_ref: '',
    public_visible: true,
  });

  if (!profile.pricing_disclosure_enabled) {
    return (
      <Alert variant="info">
        <strong>Conditional PTR / PTC Pricing is disabled</strong> for <em>{categoryLabel(profile.pharmacy_category)}</em>. Standalone retail pharmacies are not assumed to require PTR/PTC disclosure unless confirmed applicable rules specify it.
      </Alert>
    );
  }

  const add = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiRequest(`/api/v1/owner/pharmacies/${pharmacyId}/pricing`, {
        method: 'POST',
        body: JSON.stringify({
          ...form,
          ptr_amount: form.ptr_amount ? Number(form.ptr_amount) : null,
          ptc_amount: form.ptc_amount ? Number(form.ptc_amount) : null,
          mrp_amount: form.mrp_amount ? Number(form.mrp_amount) : null,
        }),
      });
      setMsg({ type: 'success', text: 'Verified pricing row recorded with price history.' });
      refresh();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  return (
    <div className="space-y-6">
      <Alert variant="warning">Enter verified invoice-backed PTR/PTC figures only. Never fabricate or estimate values. Invoice references stay strictly private.</Alert>
      <Card>
        <CardHeader><CardTitle>Add Hospital / In-Patient Pricing Row</CardTitle></CardHeader>
        <CardContent>
          <form onSubmit={add} className="grid grid-cols-1 md:grid-cols-3 gap-3">
            <div><Label>Medicine Name *</Label><Input required value={form.medicine_name} onChange={(e) => setForm({ ...form, medicine_name: e.target.value })} /></div>
            <div><Label>Brand Name *</Label><Input required value={form.brand_name} onChange={(e) => setForm({ ...form, brand_name: e.target.value })} /></div>
            <div><Label>Manufacturer *</Label><Input required value={form.manufacturer} onChange={(e) => setForm({ ...form, manufacturer: e.target.value })} /></div>
            <div className="md:col-span-2"><Label>Generic / Composition *</Label><Input required value={form.generic_composition} onChange={(e) => setForm({ ...form, generic_composition: e.target.value })} /></div>
            <div><Label>Private Invoice Ref</Label><Input value={form.private_invoice_ref} onChange={(e) => setForm({ ...form, private_invoice_ref: e.target.value })} /></div>
            <div><Label>PTR (₹)</Label><Input type="number" step="0.01" min={0} value={form.ptr_amount} onChange={(e) => setForm({ ...form, ptr_amount: e.target.value })} /></div>
            <div><Label>PTC (₹)</Label><Input type="number" step="0.01" min={0} value={form.ptc_amount} onChange={(e) => setForm({ ...form, ptc_amount: e.target.value })} /></div>
            <div><Label>MRP (₹)</Label><Input type="number" step="0.01" min={0} value={form.mrp_amount} onChange={(e) => setForm({ ...form, mrp_amount: e.target.value })} /></div>
            <div className="md:col-span-3"><Button type="submit">Save Pricing Entry</Button></div>
          </form>
        </CardContent>
      </Card>
      <Card>
        <CardHeader><CardTitle>Recorded PTR / PTC Rows ({prices.length})</CardTitle></CardHeader>
        <CardContent>
          <TableWrapper>
            <thead className="bg-slate-50 text-xs uppercase text-slate-600">
              <tr><th className="px-3 py-2">Brand</th><th className="px-3 py-2">PTR</th><th className="px-3 py-2">PTC</th><th className="px-3 py-2">MRP</th><th className="px-3 py-2">Private Invoice</th></tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {prices.map((pr) => (
                <tr key={pr.price_id}>
                  <td className="px-3 py-2 font-medium">{pr.brand_name}</td>
                  <td className="px-3 py-2 font-mono text-xs">{formatCurrencyINR(pr.ptr_amount)}</td>
                  <td className="px-3 py-2 font-mono text-xs">{formatCurrencyINR(pr.ptc_amount)}</td>
                  <td className="px-3 py-2 font-mono text-xs">{formatCurrencyINR(pr.mrp_amount)}</td>
                  <td className="px-3 py-2 text-xs text-slate-500">{pr.private_invoice_ref || '—'}</td>
                </tr>
              ))}
            </tbody>
          </TableWrapper>
        </CardContent>
      </Card>
    </div>
  );
}

function QrPosterSection({ pharmacyId, profile }: { pharmacyId: string; profile: any }) {
  if (!profile.website_slug) {
    return <Alert variant="warning">Configure a subdomain slug before generating your QR code and poster.</Alert>;
  }
  const publicUrl = profile.public_url || `https://${profile.website_slug}.PLATFORM_ROOT_DOMAIN`;
  const token = getStoredToken();

  const downloadFromApi = async (format: 'svg' | 'png' | 'pdf', filename: string) => {
    const res = await fetch(buildApiUrl(`/api/v1/owner/pharmacies/${pharmacyId}/qr?format=${format}`), {
      headers: token ? { Authorization: `Bearer ${token}` } : {},
    });
    if (!res.ok) return;
    const blob = await res.blob();
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap gap-2 no-print">
        <Button onClick={() => window.print()}><Printer className="h-4 w-4" /> Print Bilingual Counter Poster</Button>
        <Button variant="outline" onClick={() => downloadFromApi('svg', `${profile.website_slug}-qr.svg`)}><Download className="h-4 w-4" /> SVG QR</Button>
        <Button variant="outline" onClick={() => downloadFromApi('png', `${profile.website_slug}-qr.png`)}><Download className="h-4 w-4" /> PNG QR</Button>
        <Button variant="outline" onClick={() => downloadFromApi('pdf', `${profile.website_slug}-poster.pdf`)}><Download className="h-4 w-4" /> PDF Poster (API)</Button>
      </div>

      {/* Print-ready bilingual poster (renders full Devanagari in browser) */}
      <div className="print-poster mx-auto max-w-2xl bg-white border-2 border-navy-900 rounded-lg overflow-hidden shadow-md">
        <div className="bg-navy-900 text-white px-6 py-5 text-center">
          <div className="text-xs uppercase tracking-widest text-emerald-300 font-semibold">
            Information / Transparency QR · सूचना QR (Not a UPI / Payment QR)
          </div>
          <h2 className="mt-1 text-2xl font-bold">{profile.public_display_name}</h2>
          <p className="text-sm text-slate-200 mt-0.5">{profile.district}, Uttar Pradesh</p>
        </div>
        <div className="p-8 text-center space-y-5">
          <p className="text-sm font-medium text-navy-900">
            Scan to view drug licences, pharmacist details & weekly medicine availability
          </p>
          <p className="text-sm text-slate-700">
            दवा लाइसेंस, फार्मासिस्ट विवरण और साप्ताहिक दवा उपलब्धता देखने के लिए स्कैन करें
          </p>
          <div className="inline-block rounded-lg border-4 border-navy-900 p-4 bg-white">
            <QRCodeSVG value={publicUrl} size={220} fgColor="#0B2545" bgColor="#FFFFFF" level="M" />
          </div>
          <div className="rounded bg-trust-50 border border-trust-100 px-4 py-2 text-xs font-semibold text-trust-700">
            यह भुगतान (UPI) QR कोड नहीं है — दिस इज़ नॉट अ पेमेंट QR
          </div>
          <div className="font-mono text-sm text-navy-800 break-all">{publicUrl}</div>
          <div className="text-xs text-slate-500">
            Last Stock Update: {formatIST(profile.last_stock_published_at)}
          </div>
        </div>
      </div>
    </div>
  );
}

function HistoryChecklistSection({ history }: { history: any }) {
  return (
    <div className="space-y-6">
      <Card>
        <CardHeader>
          <CardTitle>Platform Checklist Progress</CardTitle>
          <p className="text-xs text-slate-500 mt-1">
            {history.label}. Regulatory assumptions remain unverified until confirmed against official notifications.
          </p>
        </CardHeader>
        <CardContent>
          <TableWrapper>
            <thead className="bg-slate-50 text-xs uppercase text-slate-600">
              <tr>
                <th className="px-3 py-2">Requirement</th>
                <th className="px-3 py-2">Rule Ver.</th>
                <th className="px-3 py-2">Source Status</th>
                <th className="px-3 py-2">Checklist State</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {(history.checklist || []).map((c: any) => (
                <tr key={c.rule_code}>
                  <td className="px-3 py-2">
                    <div className="font-medium text-navy-900">{c.title_en}</div>
                    <div className="text-xs text-slate-500">{c.title_hi}</div>
                  </td>
                  <td className="px-3 py-2 text-xs">v{c.version_number}</td>
                  <td className="px-3 py-2"><Badge variant="amber">{c.source_status.replace(/_/g, ' ')}</Badge></td>
                  <td className="px-3 py-2"><Badge variant={c.status === 'platform_reviewed' ? 'green' : 'neutral'}>{statusLabel(c.status)}</Badge></td>
                </tr>
              ))}
            </tbody>
          </TableWrapper>
        </CardContent>
      </Card>

      <Card>
        <CardHeader><CardTitle>Stock Publication Snapshots</CardTitle></CardHeader>
        <CardContent>
          <TableWrapper>
            <thead className="bg-slate-50 text-xs uppercase text-slate-600">
              <tr><th className="px-3 py-2">Published (IST)</th><th className="px-3 py-2">Next Due (IST)</th><th className="px-3 py-2">Items</th><th className="px-3 py-2">In Stock</th></tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {(history.snapshots || []).map((s: any) => (
                <tr key={s.snapshot_id}>
                  <td className="px-3 py-2 text-xs">{formatIST(s.published_at)}</td>
                  <td className="px-3 py-2 text-xs">{formatIST(s.next_due_at)}</td>
                  <td className="px-3 py-2 text-xs">{s.item_count}</td>
                  <td className="px-3 py-2 text-xs">{s.in_stock_count}</td>
                </tr>
              ))}
            </tbody>
          </TableWrapper>
        </CardContent>
      </Card>
    </div>
  );
}

function NotificationsSection({ items }: { items: any[] }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle>Platform Reminders & Notifications</CardTitle>
        <p className="text-xs text-slate-500 mt-1">Factual platform updates only — never government notices.</p>
      </CardHeader>
      <CardContent className="space-y-3">
        {items.length === 0 ? (
          <p className="text-sm text-slate-500">No notifications yet.</p>
        ) : (
          items.map((n) => (
            <div key={n.notification_id} className="rounded-md border border-slate-200 p-4 space-y-1">
              <div className="flex items-center justify-between gap-2">
                <span className="font-semibold text-sm text-navy-900">{n.title_en}</span>
                <span className="text-xs text-slate-400">{formatDateIST(n.created_at)}</span>
              </div>
              <p className="text-xs text-slate-700">{n.body_en}</p>
            </div>
          ))
        )}
      </CardContent>
    </Card>
  );
}
