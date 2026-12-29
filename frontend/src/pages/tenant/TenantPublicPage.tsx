import { useEffect, useMemo, useState } from 'react';
import {
  Building2,
  Clock,
  FileText,
  Globe,
  Mail,
  MapPin,
  Phone,
  Printer,
  QrCode,
  Search,
  UserCheck,
} from 'lucide-react';
import { QRCodeSVG } from 'qrcode.react';
import { apiRequest, ApiClientError, type PublicPharmacyPage } from '@/lib/api';
import {
  availabilityLabel,
  categoryLabel,
  formatCurrencyINR,
  formatDateIST,
  formatIST,
} from '@/lib/utils';
import { Alert, Badge, Button, Card, CardContent, CardHeader, CardTitle, Input, Select, TableWrapper } from '@/components/ui/primitives';
import { useI18n } from '@/i18n';
import { TenantUnavailablePage } from './TenantUnavailablePage';

export function TenantPublicPage({ tenantHost }: { tenantHost: string }) {
  const { lang, toggleLang, t } = useI18n();
  const [data, setData] = useState<PublicPharmacyPage | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [search, setSearch] = useState('');
  const [availFilter, setAvailFilter] = useState('all');

  useEffect(() => {
    setLoading(true);
    setError(null);
    apiRequest<PublicPharmacyPage>(`/api/v1/public/pharmacy?host=${encodeURIComponent(tenantHost)}`, {
      tenantHost,
    })
      .then((res) => {
        if (
          !res ||
          typeof res !== 'object' ||
          typeof res.public_display_name !== 'string' ||
          !res.disclaimers ||
          !Array.isArray(res.inventory)
        ) {
          setError('Public pharmacy API is not connected or returned an invalid response.');
          return;
        }
        setData(res);
        document.title = `${res.public_display_name} — Public Pharmacy Information`;
      })
      .catch((err) => {
        if (err instanceof ApiClientError) {
          setError(err.message);
        } else {
          setError('Unable to load pharmacy information page.');
        }
      })
      .finally(() => setLoading(false));
  }, [tenantHost]);

  const filteredInventory = useMemo(() => {
    if (!data) return [];
    const q = search.trim().toLowerCase();
    return data.inventory.filter((item) => {
      if (availFilter !== 'all' && item.availability_status !== availFilter) return false;
      if (!q) return true;
      return (
        item.medicine_name.toLowerCase().includes(q) ||
        (item.brand_name || '').toLowerCase().includes(q) ||
        (item.generic_name || '').toLowerCase().includes(q) ||
        (item.composition || '').toLowerCase().includes(q)
      );
    });
  }, [data, search, availFilter]);

  if (loading) {
    return (
      <div className="min-h-screen bg-slate-50 flex items-center justify-center p-6">
        <p className="text-sm text-slate-600">Loading public pharmacy details...</p>
      </div>
    );
  }

  if (error || !data) {
    return <TenantUnavailablePage tenantHost={tenantHost} reason={error || undefined} />;
  }

  const availBadgeVariant = (st: string) => {
    if (st === 'in_stock') return 'green' as const;
    if (st === 'temporarily_unavailable') return 'amber' as const;
    if (st === 'out_of_stock') return 'red' as const;
    return 'neutral' as const;
  };

  return (
    <div className="min-h-screen bg-slate-50">
      {/* Subtle Non-Government Transparency Header Bar */}
      <div className="bg-navy-900 text-slate-100 text-xs py-2 px-4 no-print">
        <div className="mx-auto max-w-5xl flex items-center justify-between gap-3">
          <span>{lang === 'en' ? data.disclaimers.platform_en : data.disclaimers.platform_hi}</span>
          <Button
            variant="ghost"
            size="sm"
            onClick={toggleLang}
            className="text-white hover:bg-navy-800 shrink-0 min-h-[30px] px-2.5 text-xs"
          >
            <Globe className="h-3.5 w-3.5" />
            {lang === 'en' ? 'हिंदी' : 'English'}
          </Button>
        </div>
      </div>

      {/* Pharmacy Identity Header */}
      <header className="bg-white border-b border-slate-200">
        <div className="mx-auto max-w-5xl px-4 sm:px-6 py-6 sm:py-8">
          <div className="flex flex-col sm:flex-row sm:items-start justify-between gap-4">
            <div>
              <div className="flex flex-wrap items-center gap-2 mb-2">
                <Badge variant="blue">{categoryLabel(data.pharmacy_category, lang)}</Badge>
                <Badge variant="neutral">Platform reviewed</Badge>
              </div>
              <h1 className="text-2xl sm:text-3xl font-bold text-navy-900 tracking-tight">
                {data.public_display_name}
              </h1>
              <p className="mt-1 text-sm text-slate-600">
                {lang === 'en' ? 'Registered firm:' : 'पंजीकृत फर्म:'}{' '}
                <strong className="text-slate-800">{data.registered_firm_name}</strong>
              </p>
              <p className="mt-1 text-sm text-slate-600 flex items-start gap-1.5">
                <MapPin className="h-4 w-4 shrink-0 text-navy-700 mt-0.5" aria-hidden="true" />
                <span>
                  {data.licensed_premises_address} — {data.district}, {data.state} {data.pincode}
                </span>
              </p>
            </div>
            <div className="shrink-0 flex flex-col items-start sm:items-end gap-1.5 text-xs text-slate-600">
              <div className="rounded-md border border-slate-200 bg-slate-50 px-3 py-2">
                <div className="text-[11px] uppercase tracking-wide text-slate-500">
                  {t.publicPage.lastUpdated[lang]}
                </div>
                <div className="font-semibold text-navy-900 text-sm">
                  {formatIST(data.last_stock_published_at)}
                </div>
              </div>
              <Button variant="outline" size="sm" onClick={() => window.print()} className="no-print">
                <Printer className="h-3.5 w-3.5" />
                {lang === 'en' ? 'Print page' : 'पृष्ठ प्रिंट करें'}
              </Button>
            </div>
          </div>
        </div>
      </header>

      <main className="mx-auto max-w-5xl px-4 sm:px-6 py-6 sm:py-8 space-y-6">
        {/* Availability Disclaimer */}
        <Alert variant="warning">
          <strong>{lang === 'en' ? 'Availability notice:' : 'उपलब्धता सूचना:'}</strong>{' '}
          {lang === 'en' ? data.disclaimers.availability_en : data.disclaimers.availability_hi}
        </Alert>

        {/* Drug Licences & Contact Grid */}
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
          <Card className="lg:col-span-2">
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <FileText className="h-4 w-4 text-navy-700" aria-hidden="true" />
                {t.publicPage.licences[lang]}
              </CardTitle>
            </CardHeader>
            <CardContent>
              {data.licences.length === 0 ? (
                <p className="text-sm text-slate-500">No publicly listed licence records yet.</p>
              ) : (
                <TableWrapper>
                  <thead className="bg-slate-50 text-xs uppercase text-slate-600">
                    <tr>
                      <th className="px-3 py-2.5">Form / Type</th>
                      <th className="px-3 py-2.5">Licence No.</th>
                      <th className="px-3 py-2.5">Holder</th>
                      <th className="px-3 py-2.5">Validity / Status</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-slate-100">
                    {data.licences.map((lic) => (
                      <tr key={lic.licence_id}>
                        <td className="px-3 py-2.5 font-medium text-navy-900">{lic.licence_form_type}</td>
                        <td className="px-3 py-2.5 font-mono text-xs">{lic.licence_number}</td>
                        <td className="px-3 py-2.5">{lic.licence_holder_name}</td>
                        <td className="px-3 py-2.5 text-xs">
                          {lic.validity_type === 'perpetual_retention'
                            ? 'Subject to periodic retention'
                            : lic.valid_until
                            ? `Valid until ${formatDateIST(lic.valid_until)}`
                            : lic.renewal_status}
                          <div className="mt-1">
                            <Badge variant="neutral">Platform reviewed</Badge>
                          </div>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </TableWrapper>
              )}
              <p className="mt-3 text-xs text-slate-500">
                {lang === 'en'
                  ? 'Supporting licence documents remain private for reviewer access only. Platform review is not government verification.'
                  : 'सहायक लाइसेंस दस्तावेज़ निजी रखे जाते हैं। प्लेटफ़ॉर्म समीक्षा को सरकारी सत्यापन न मानें।'}
              </p>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <Clock className="h-4 w-4 text-navy-700" aria-hidden="true" />
                {t.publicPage.contactHours[lang]}
              </CardTitle>
            </CardHeader>
            <CardContent className="space-y-3 text-sm">
              {data.public_phone && (
                <div className="flex items-center gap-2">
                  <Phone className="h-4 w-4 text-navy-700 shrink-0" />
                  <a href={`tel:${data.public_phone}`} className="text-navy-900 font-medium hover:underline">
                    {data.public_phone}
                  </a>
                </div>
              )}
              {data.public_email && (
                <div className="flex items-center gap-2">
                  <Mail className="h-4 w-4 text-navy-700 shrink-0" />
                  <span className="break-all text-slate-700">{data.public_email}</span>
                </div>
              )}
              <div className="pt-2 border-t border-slate-100">
                <div className="text-xs font-medium text-slate-500 mb-1">
                  {lang === 'en' ? 'Opening hours' : 'खुलने का समय'}
                </div>
                <p className="text-slate-800">
                  {(lang === 'hi' && data.opening_hours_note_hi) ||
                    data.opening_hours_note ||
                    'Please call to confirm current hours.'}
                </p>
                {(data.holiday_note || data.holiday_note_hi) && (
                  <p className="mt-1 text-xs text-slate-500">
                    {(lang === 'hi' && data.holiday_note_hi) || data.holiday_note}
                  </p>
                )}
              </div>
              <div className="pt-2 border-t border-slate-100 text-xs text-slate-500">
                <strong>{lang === 'en' ? 'Licence holder:' : 'लाइसेंस धारक:'}</strong>{' '}
                {data.licence_holder_name}
              </div>
            </CardContent>
          </Card>
        </div>

        {/* Registered Pharmacists */}
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <UserCheck className="h-4 w-4 text-navy-700" aria-hidden="true" />
              {t.publicPage.pharmacists[lang]}
            </CardTitle>
          </CardHeader>
          <CardContent>
            {data.pharmacists.length === 0 ? (
              <p className="text-sm text-slate-500">No published pharmacist records available.</p>
            ) : (
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {data.pharmacists.map((ph) => (
                  <div
                    key={ph.pharmacist_id}
                    className="rounded-md border border-slate-200 p-4 flex items-start gap-4 bg-slate-50/50"
                  >
                    <div className="h-14 w-14 rounded-md border border-slate-200 bg-white flex items-center justify-center shrink-0 text-navy-700">
                      <UserCheck className="h-6 w-6" aria-hidden="true" />
                    </div>
                    <div className="min-w-0 text-sm space-y-1">
                      <div className="font-semibold text-navy-900">{ph.full_name}</div>
                      {ph.qualification && (
                        <div className="text-xs text-slate-600">{ph.qualification}</div>
                      )}
                      <div className="text-xs text-slate-700">
                        <span className="font-medium">{ph.state_pharmacy_council}:</span>{' '}
                        <span className="font-mono">{ph.registration_number}</span>
                      </div>
                      {ph.shift_note && (
                        <div className="text-xs text-slate-500">{ph.shift_note}</div>
                      )}
                      {!ph.consented_public_photo_path && (
                        <div className="text-[11px] text-slate-400">
                          {t.publicPage.noPhotoConsent[lang]}
                        </div>
                      )}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>

        {/* Medicine Availability List (NO ordering/cart, NO exact private quantities) */}
        <Card>
          <CardHeader className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
            <div>
              <CardTitle className="flex items-center gap-2">
                <Building2 className="h-4 w-4 text-navy-700" aria-hidden="true" />
                {t.publicPage.availability[lang]}
              </CardTitle>
              <p className="text-xs text-slate-500 mt-1">
                {t.publicPage.lastUpdated[lang]}: <strong>{formatIST(data.last_stock_published_at)}</strong>
                {' · '}
                {lang === 'en' ? 'Exact quantities are not published.' : 'सटीक मात्रा सार्वजनिक नहीं की जाती।'}
              </p>
            </div>
            <div className="flex flex-col sm:flex-row gap-2 w-full sm:w-auto">
              <div className="relative flex-1 sm:w-64">
                <Search className="h-4 w-4 text-slate-400 absolute left-3 top-3" />
                <Input
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  placeholder={t.publicPage.searchPlaceholder[lang]}
                  className="pl-9"
                  aria-label="Search medicines"
                />
              </div>
              <Select
                value={availFilter}
                onChange={(e) => setAvailFilter(e.target.value)}
                className="sm:w-48"
                aria-label="Filter by availability"
              >
                <option value="all">{lang === 'en' ? 'All statuses' : 'सभी स्थिति'}</option>
                <option value="in_stock">{availabilityLabel('in_stock', lang)}</option>
                <option value="temporarily_unavailable">
                  {availabilityLabel('temporarily_unavailable', lang)}
                </option>
                <option value="out_of_stock">{availabilityLabel('out_of_stock', lang)}</option>
              </Select>
            </div>
          </CardHeader>
          <CardContent>
            {filteredInventory.length === 0 ? (
              <p className="text-sm text-slate-500 py-4 text-center">
                No published medicines match your search.
              </p>
            ) : (
              <TableWrapper>
                <thead className="bg-slate-50 text-xs uppercase text-slate-600">
                  <tr>
                    <th className="px-3 py-2.5">Medicine / Brand</th>
                    <th className="px-3 py-2.5">Generic / Composition</th>
                    <th className="px-3 py-2.5">Form / Pack</th>
                    <th className="px-3 py-2.5">Availability</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {filteredInventory.map((item) => (
                    <tr key={item.inventory_id}>
                      <td className="px-3 py-2.5">
                        <div className="font-medium text-navy-900">{item.medicine_name}</div>
                        {item.brand_name && (
                          <div className="text-xs text-slate-500">
                            {item.brand_name}
                            {item.manufacturer ? ` · ${item.manufacturer}` : ''}
                          </div>
                        )}
                      </td>
                      <td className="px-3 py-2.5 text-xs text-slate-700">
                        <div>{item.generic_name || '—'}</div>
                        {item.composition && (
                          <div className="text-slate-500">{item.composition}</div>
                        )}
                      </td>
                      <td className="px-3 py-2.5 text-xs text-slate-600">
                        {[item.dosage_form, item.strength, item.pack_size]
                          .filter(Boolean)
                          .join(' · ') || '—'}
                      </td>
                      <td className="px-3 py-2.5">
                        <Badge variant={availBadgeVariant(item.availability_status)}>
                          {availabilityLabel(item.availability_status, lang)}
                        </Badge>
                        {item.mrp_amount && (
                          <div className="text-[11px] text-slate-500 mt-1">
                            MRP: {formatCurrencyINR(item.mrp_amount)}
                          </div>
                        )}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </TableWrapper>
            )}
          </CardContent>
        </Card>

        {/* Conditional Hospital / In-Patient PTR & PTC Pricing Table */}
        {data.pricing_disclosure_enabled && (
          <Card>
            <CardHeader>
              <CardTitle>{t.publicPage.conditionalPricing[lang]}</CardTitle>
              <p className="text-xs text-slate-500 mt-1">
                {lang === 'en'
                  ? 'Displayed only for applicable hospital/in-patient pharmacy categories. Values are owner-submitted and never fabricated by the platform. Invoices remain private.'
                  : 'केवल लागू अस्पताल/इन-पेशेंट फार्मेसी श्रेणी के लिए प्रदर्शित। मूल्य स्वामी द्वारा दर्ज किए जाते हैं; चालान निजी रहते हैं।'}
              </p>
            </CardHeader>
            <CardContent>
              {data.hospital_prices.length === 0 ? (
                <p className="text-sm text-slate-500">No published pricing rows yet.</p>
              ) : (
                <TableWrapper>
                  <thead className="bg-slate-50 text-xs uppercase text-slate-600">
                    <tr>
                      <th className="px-3 py-2.5">Brand & Manufacturer</th>
                      <th className="px-3 py-2.5">Generic / Composition</th>
                      <th className="px-3 py-2.5">PTR</th>
                      <th className="px-3 py-2.5">PTC</th>
                      <th className="px-3 py-2.5">MRP</th>
                      <th className="px-3 py-2.5">Effective</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-slate-100">
                    {data.hospital_prices.map((pr) => (
                      <tr key={pr.price_id}>
                        <td className="px-3 py-2.5">
                          <div className="font-medium text-navy-900">{pr.brand_name}</div>
                          <div className="text-xs text-slate-500">{pr.manufacturer}</div>
                        </td>
                        <td className="px-3 py-2.5 text-xs">
                          <div>{pr.generic_composition}</div>
                          <div className="text-slate-500">
                            {[pr.strength, pr.pack_size].filter(Boolean).join(' · ')}
                          </div>
                        </td>
                        <td className="px-3 py-2.5 font-mono text-xs">{formatCurrencyINR(pr.ptr_amount)}</td>
                        <td className="px-3 py-2.5 font-mono text-xs">{formatCurrencyINR(pr.ptc_amount)}</td>
                        <td className="px-3 py-2.5 font-mono text-xs">{formatCurrencyINR(pr.mrp_amount)}</td>
                        <td className="px-3 py-2.5 text-xs text-slate-600">
                          {formatDateIST(pr.effective_date)}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </TableWrapper>
              )}
            </CardContent>
          </Card>
        )}

        {/* Public Information QR Block */}
        <Card className="print-poster">
          <CardContent className="flex flex-col sm:flex-row items-center gap-6 py-6">
            <div className="rounded-lg border-2 border-navy-900 p-3 bg-white shrink-0">
              <QRCodeSVG value={data.public_url} size={136} fgColor="#0B2545" bgColor="#FFFFFF" level="M" />
            </div>
            <div className="text-center sm:text-left space-y-1.5">
              <div className="inline-flex items-center gap-1.5 text-xs font-semibold uppercase tracking-wider text-trust-700">
                <QrCode className="h-4 w-4" />
                {t.publicPage.infoQrNote[lang]}
              </div>
              <h2 className="text-lg font-bold text-navy-900">{data.public_display_name}</h2>
              <p className="text-sm text-slate-600">
                {lang === 'en'
                  ? 'Scan with any smartphone camera to reopen this public pharmacy information page. This QR does not accept payments.'
                  : 'इस सार्वजनिक सूचना पृष्ठ को खोलने के लिए किसी भी फोन कैमरे से स्कैन करें। यह QR भुगतान स्वीकार नहीं करता।'}
              </p>
              <p className="font-mono text-xs text-navy-700 break-all">{data.public_url}</p>
            </div>
          </CardContent>
        </Card>
      </main>

      <footer className="border-t border-slate-200 bg-white py-6 px-4 text-center text-xs text-slate-500">
        <p>{lang === 'en' ? data.disclaimers.platform_en : data.disclaimers.platform_hi}</p>
        <p className="mt-1">
          Powered by <strong>PharmaConnect UP</strong> · Information disclosure only (no medicine ordering or patient records).
        </p>
      </footer>
    </div>
  );
}
