import { useEffect, useState } from 'react';
import { Link } from 'react-router-dom';
import { ExternalLink, MapPin, Search } from 'lucide-react';
import { apiRequest } from '@/lib/api';
import { categoryLabel, formatIST } from '@/lib/utils';
import { Alert, Badge, Button, Card, CardContent, Input, Select } from '@/components/ui/primitives';
import { useI18n } from '@/i18n';

interface DirectoryItem {
  pharmacy_id: string;
  website_slug: string;
  public_url: string;
  registered_firm_name: string;
  public_display_name: string;
  pharmacy_category: string;
  district: string;
  state: string;
  pincode: string;
  pricing_disclosure_enabled: boolean;
  last_stock_published_at?: string | null;
}

export function DirectoryPage() {
  const { lang } = useI18n();
  const [items, setItems] = useState<DirectoryItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [q, setQ] = useState('');
  const [category, setCategory] = useState('all');

  const load = () => {
    setLoading(true);
    setError(null);
    const params = new URLSearchParams();
    if (q.trim()) params.set('q', q.trim());
    if (category !== 'all') params.set('category', category);
    apiRequest<{ items: DirectoryItem[] }>(`/api/v1/public/directory?${params.toString()}`)
      .then((res) => {
        if (!res || typeof res !== 'object' || !Array.isArray(res.items)) {
          setError('Public API backend is not connected yet. Deploy the Rust API and set VITE_API_BASE_URL in Vercel.');
          return;
        }
        setItems(res.items);
      })
      .catch((e) => setError(e.message || 'Unable to load directory (ensure Rust API and DB are running).'))
      .finally(() => setLoading(false));
  };

  useEffect(() => {
    load();
  }, [category]);

  return (
    <div className="mx-auto max-w-6xl px-4 sm:px-6 py-10 space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-navy-900">
          {lang === 'en' ? 'Published Pharmacy Information Directory' : 'प्रकाशित फार्मेसी सूचना सूची'}
        </h1>
        <p className="text-sm text-slate-600 mt-1">
          {lang === 'en'
            ? 'Browse approved and published pharmacy disclosure pages. Draft, pending, and suspended records are never listed here.'
            : 'स्वीकृत और प्रकाशित फार्मेसी सूचना पृष्ठ देखें। ड्राफ्ट, लंबित और निलंबित रिकॉर्ड यहाँ नहीं दिखते।'}
        </p>
      </div>

      <div className="flex flex-col sm:flex-row gap-3">
        <div className="relative flex-1">
          <Search className="h-4 w-4 text-slate-400 absolute left-3 top-3" />
          <Input
            value={q}
            onChange={(e) => setQ(e.target.value)}
            placeholder="Search by pharmacy name or district..."
            className="pl-9"
          />
        </div>
        <Select value={category} onChange={(e) => setCategory(e.target.value)} className="sm:w-64">
          <option value="all">All pharmacy categories</option>
          <option value="standalone_retail">Standalone Retail Pharmacy</option>
          <option value="hospital_inpatient">Hospital / In-Patient Pharmacy</option>
          <option value="nursing_home">Nursing Home Pharmacy</option>
        </Select>
        <Button onClick={load}>Search</Button>
      </div>

      {error && <Alert variant="warning">{error}</Alert>}

      {loading ? (
        <p className="text-sm text-slate-500">Loading directory...</p>
      ) : items.length === 0 ? (
        <Card>
          <CardContent className="py-10 text-center text-sm text-slate-500">
            No published pharmacies matched your filter.
          </CardContent>
        </Card>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {items.map((item) => (
            <Card key={item.pharmacy_id}>
              <CardContent className="p-5 space-y-3">
                <div className="flex flex-wrap gap-2">
                  <Badge variant="blue">{categoryLabel(item.pharmacy_category, lang)}</Badge>
                  {item.pricing_disclosure_enabled && <Badge variant="green">PTR/PTC Enabled</Badge>}
                </div>
                <div>
                  <h2 className="font-semibold text-navy-900">{item.public_display_name}</h2>
                  <p className="text-xs text-slate-500">{item.registered_firm_name}</p>
                </div>
                <div className="text-xs text-slate-600 flex items-center gap-1.5">
                  <MapPin className="h-3.5 w-3.5 text-navy-700" />
                  {item.district}, {item.state} {item.pincode}
                </div>
                <div className="text-xs text-slate-500">
                  Last Updated: <strong>{formatIST(item.last_stock_published_at)}</strong>
                </div>
                <div className="pt-2 border-t border-slate-100 flex items-center justify-between">
                  <Link
                    to={`/?preview_tenant=${encodeURIComponent(item.website_slug)}`}
                    className="inline-flex items-center gap-1.5 text-sm font-medium text-navy-700 hover:underline"
                  >
                    Open public page <ExternalLink className="h-3.5 w-3.5" />
                  </Link>
                </div>
              </CardContent>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
