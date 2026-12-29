import { useEffect, useState } from 'react';
import { Link, useLocation } from 'react-router-dom';
import {
  Building2,
  ClipboardCheck,
  FileText,
  Globe,
  Headphones,
  LayoutDashboard,
  Scale,
} from 'lucide-react';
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
  TableWrapper,
} from '@/components/ui/primitives';
import { apiRequest } from '@/lib/api';
import { formatDateIST, formatIST, statusLabel } from '@/lib/utils';

export function AdminDashboard() {
  const location = useLocation();
  const section = location.pathname.replace(/^\/admin\/?/, '') || 'overview';

  const [metrics, setMetrics] = useState<any>({});
  const [tenants, setTenants] = useState<any[]>([]);
  const [apps, setApps] = useState<any[]>([]);
  const [rules, setRules] = useState<any[]>([]);
  const [reserved, setReserved] = useState<any[]>([]);
  const [audits, setAudits] = useState<any[]>([]);
  const [cases, setCases] = useState<any[]>([]);
  const [reason, setReason] = useState('Reviewed by platform administrator.');
  const [newSlug, setNewSlug] = useState('');
  const [msg, setMsg] = useState<{ type: 'success' | 'error'; text: string } | null>(null);

  const loadAll = async () => {
    try {
      const [m, t, a, r, rs, c] = await Promise.all([
        apiRequest('/api/v1/admin/overview'),
        apiRequest('/api/v1/admin/tenants'),
        apiRequest('/api/v1/admin/applications'),
        apiRequest('/api/v1/admin/rules'),
        apiRequest('/api/v1/admin/reserved-slugs'),
        apiRequest('/api/v1/admin/support-cases'),
      ]);
      setMetrics(m.metrics || {});
      setTenants(t.items || []);
      setApps(a.items || []);
      setRules(r.items || []);
      setReserved(rs.items || []);
      setCases(c.items || []);
      if (section === 'audit') {
        const al = await apiRequest('/api/v1/admin/audit-logs');
        setAudits(al.items || []);
      }
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  useEffect(() => {
    loadAll();
  }, [section]);

  const decide = async (pharmacyId: string, decision: string) => {
    try {
      await apiRequest(`/api/v1/admin/tenants/${pharmacyId}/decision`, {
        method: 'POST',
        body: JSON.stringify({ decision, reason }),
      });
      setMsg({ type: 'success', text: `Platform decision '${decision}' recorded and audited.` });
      await loadAll();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  const addReserved = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      await apiRequest('/api/v1/admin/reserved-slugs', {
        method: 'POST',
        body: JSON.stringify({ slug: newSlug, reason: 'Added by platform admin' }),
      });
      setNewSlug('');
      setMsg({ type: 'success', text: 'Reserved slug saved.' });
      await loadAll();
    } catch (e: any) {
      setMsg({ type: 'error', text: e.message });
    }
  };

  const navItems = [
    { to: '/admin', label: 'Overview', icon: <LayoutDashboard className="h-4 w-4" /> },
    { to: '/admin/applications', label: 'Applications', icon: <ClipboardCheck className="h-4 w-4" /> },
    { to: '/admin/tenants', label: 'Tenants', icon: <Building2 className="h-4 w-4" /> },
    { to: '/admin/rules', label: 'Regulatory Rules', icon: <Scale className="h-4 w-4" /> },
    { to: '/admin/domains', label: 'Reserved Slugs', icon: <Globe className="h-4 w-4" /> },
    { to: '/admin/support', label: 'Support Cases', icon: <Headphones className="h-4 w-4" /> },
    { to: '/admin/audit', label: 'Audit Logs', icon: <FileText className="h-4 w-4" /> },
  ];

  return (
    <DashboardLayout title="Platform Admin Console" items={navItems}>
      <div className="space-y-6">
        <Alert variant="info">
          Platform decisions are distinct from government decisions. Never claim government certification or UP FSDA verification.
        </Alert>
        {msg && <Alert variant={msg.type}>{msg.text}</Alert>}

        {section === 'overview' && (
          <div className="grid grid-cols-2 lg:grid-cols-5 gap-4">
            {[
              ['Total Tenants', metrics.total_pharmacies ?? 0],
              ['Published', metrics.published_pharmacies ?? 0],
              ['Pending Review', metrics.pending_applications ?? 0],
              ['Stock Overdue', metrics.stock_updates_overdue ?? 0],
              ['Open Cases', metrics.open_support_cases ?? 0],
            ].map(([label, val]) => (
              <Card key={String(label)}>
                <CardContent className="p-4">
                  <div className="text-xs text-slate-500">{label}</div>
                  <div className="mt-1 text-2xl font-bold text-navy-900">{val}</div>
                </CardContent>
              </Card>
            ))}
          </div>
        )}

        {(section === 'applications' || section === 'overview') && (
          <Card>
            <CardHeader className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
              <CardTitle>Review Applications Queue</CardTitle>
              <Input
                value={reason}
                onChange={(e) => setReason(e.target.value)}
                placeholder="Written reason for audit log"
                className="sm:w-80"
              />
            </CardHeader>
            <CardContent>
              <TableWrapper>
                <thead className="bg-slate-50 text-xs uppercase text-slate-600">
                  <tr>
                    <th className="px-3 py-2">Pharmacy</th>
                    <th className="px-3 py-2">Slug</th>
                    <th className="px-3 py-2">Status</th>
                    <th className="px-3 py-2">Actions (Platform Decision)</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {apps.map((a) => (
                    <tr key={a.application_id}>
                      <td className="px-3 py-2">
                        <div className="font-medium text-navy-900">{a.public_display_name}</div>
                        <div className="text-xs text-slate-500">{a.district} · {a.pharmacy_category}</div>
                      </td>
                      <td className="px-3 py-2 font-mono text-xs">{a.website_slug || '—'}</td>
                      <td className="px-3 py-2"><Badge>{statusLabel(a.status)}</Badge></td>
                      <td className="px-3 py-2">
                        <div className="flex flex-wrap gap-1.5">
                          <Button variant="success" size="sm" onClick={() => decide(a.pharmacy_id, 'publish')}>Approve & Publish</Button>
                          <Button variant="outline" size="sm" onClick={() => decide(a.pharmacy_id, 'request_correction')}>Request Correction</Button>
                          <Button variant="danger" size="sm" onClick={() => decide(a.pharmacy_id, 'reject')}>Reject</Button>
                        </div>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </TableWrapper>
            </CardContent>
          </Card>
        )}

        {section === 'tenants' && (
          <Card>
            <CardHeader><CardTitle>Tenant Directory ({tenants.length})</CardTitle></CardHeader>
            <CardContent>
              <TableWrapper>
                <thead className="bg-slate-50 text-xs uppercase text-slate-600">
                  <tr>
                    <th className="px-3 py-2">Pharmacy</th>
                    <th className="px-3 py-2">Slug / Preview</th>
                    <th className="px-3 py-2">Status</th>
                    <th className="px-3 py-2">Last Stock Publish</th>
                    <th className="px-3 py-2">Controls</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {tenants.map((t) => (
                    <tr key={t.pharmacy_id}>
                      <td className="px-3 py-2">
                        <div className="font-medium text-navy-900">{t.public_display_name}</div>
                        <div className="text-xs text-slate-500">{t.owner_email}</div>
                      </td>
                      <td className="px-3 py-2 text-xs">
                        {t.website_slug ? (
                          <Link className="text-navy-700 hover:underline font-mono" to={`/?preview_tenant=${t.website_slug}`}>
                            {t.website_slug}
                          </Link>
                        ) : '—'}
                      </td>
                      <td className="px-3 py-2"><Badge>{statusLabel(t.publication_status)}</Badge></td>
                      <td className="px-3 py-2 text-xs">{formatIST(t.last_stock_published_at)}</td>
                      <td className="px-3 py-2">
                        <div className="flex gap-1.5">
                          {t.publication_status === 'published' ? (
                            <Button variant="danger" size="sm" onClick={() => decide(t.pharmacy_id, 'suspend')}>Suspend</Button>
                          ) : (
                            <Button variant="outline" size="sm" onClick={() => decide(t.pharmacy_id, 'restore')}>Restore</Button>
                          )}
                        </div>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </TableWrapper>
            </CardContent>
          </Card>
        )}

        {section === 'rules' && (
          <Card>
            <CardHeader>
              <CardTitle>Configurable Regulatory Rules & Versions</CardTitle>
              <p className="text-xs text-slate-500 mt-1">All rules marked unverified until confirmed against official UP FSDA notification and legal review.</p>
            </CardHeader>
            <CardContent>
              <TableWrapper>
                <thead className="bg-slate-50 text-xs uppercase text-slate-600">
                  <tr><th className="px-3 py-2">Code</th><th className="px-3 py-2">Title</th><th className="px-3 py-2">Ver.</th><th className="px-3 py-2">Effective</th><th className="px-3 py-2">Source Status</th></tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {rules.map((r) => (
                    <tr key={r.rule_id}>
                      <td className="px-3 py-2 font-mono text-xs">{r.rule_code}</td>
                      <td className="px-3 py-2">
                        <div className="font-medium">{r.title_en}</div>
                        <div className="text-xs text-slate-500">{r.title_hi}</div>
                      </td>
                      <td className="px-3 py-2 text-xs">v{r.version_number ?? 1}</td>
                      <td className="px-3 py-2 text-xs">{formatDateIST(r.effective_from)}</td>
                      <td className="px-3 py-2"><Badge variant="amber">{String(r.source_status || '').replace(/_/g, ' ')}</Badge></td>
                    </tr>
                  ))}
                </tbody>
              </TableWrapper>
            </CardContent>
          </Card>
        )}

        {section === 'domains' && (
          <Card>
            <CardHeader><CardTitle>Reserved Subdomain Slugs</CardTitle></CardHeader>
            <CardContent className="space-y-4">
              <form onSubmit={addReserved} className="flex gap-2 max-w-md">
                <Input required value={newSlug} onChange={(e) => setNewSlug(e.target.value.toLowerCase())} placeholder="new-reserved-slug" />
                <Button type="submit">Reserve</Button>
              </form>
              <div className="flex flex-wrap gap-2">
                {reserved.map((r) => (
                  <Badge key={r.slug} variant="neutral">{r.slug}</Badge>
                ))}
              </div>
            </CardContent>
          </Card>
        )}

        {section === 'support' && (
          <Card>
            <CardHeader><CardTitle>Support Cases ({cases.length})</CardTitle></CardHeader>
            <CardContent>
              {cases.length === 0 ? (
                <p className="text-sm text-slate-500">No support cases open.</p>
              ) : (
                <div className="space-y-2">
                  {cases.map((c) => (
                    <div key={c.case_id} className="rounded border border-slate-200 p-3 text-sm">
                      <div className="font-semibold">{c.subject}</div>
                      <div className="text-xs text-slate-600">{c.description}</div>
                    </div>
                  ))}
                </div>
              )}
            </CardContent>
          </Card>
        )}

        {section === 'audit' && (
          <Card>
            <CardHeader><CardTitle>Immutable Audit Log (Super Admin)</CardTitle></CardHeader>
            <CardContent>
              <TableWrapper>
                <thead className="bg-slate-50 text-xs uppercase text-slate-600">
                  <tr><th className="px-3 py-2">Timestamp (IST)</th><th className="px-3 py-2">Action</th><th className="px-3 py-2">Role</th><th className="px-3 py-2">Entity</th><th className="px-3 py-2">Reason</th></tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {audits.map((a) => (
                    <tr key={a.audit_id}>
                      <td className="px-3 py-2 text-xs">{formatIST(a.created_at)}</td>
                      <td className="px-3 py-2 font-mono text-xs">{a.action}</td>
                      <td className="px-3 py-2 text-xs">{a.actor_role || '—'}</td>
                      <td className="px-3 py-2 text-xs">{a.entity_type}</td>
                      <td className="px-3 py-2 text-xs">{a.reason || '—'}</td>
                    </tr>
                  ))}
                </tbody>
              </TableWrapper>
            </CardContent>
          </Card>
        )}
      </div>
    </DashboardLayout>
  );
}
