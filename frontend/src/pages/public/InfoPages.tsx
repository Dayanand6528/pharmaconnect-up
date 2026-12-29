import { useState } from 'react';
import { apiRequest } from '@/lib/api';
import { Alert, Button, Card, CardContent, CardHeader, CardTitle, Input, Label, Textarea } from '@/components/ui/primitives';

export function HowItWorksPage() {
  const steps = [
    ['1. Register & Create Draft', 'Pharmacy owner creates an account, selects pharmacy category, and saves firm details and licensed premises address.'],
    ['2. Add Licences & Pharmacists', 'Record multiple drug licence forms and registered pharmacist details. Upload supporting evidence privately.'],
    ['3. Explicit Photo Consent', 'Pharmacist photographs are never published without recorded, withdrawable consent. Withdrawal immediately removes the public photo.'],
    ['4. Stock & Conditional Pricing', 'Enter medicine availability manually or import CSV/XLSX. Hospital/in-patient PTR/PTC pricing unlocks only when applicable rules require it.'],
    ['5. Platform Review', 'A platform administrator reviews completeness and approves, requests corrections, or rejects with a written reason.'],
    ['6. Publish Subdomain & QR', 'Approved tenants go live at TENANT_SUBDOMAIN.PLATFORM_ROOT_DOMAIN with a stable information QR and counter poster.'],
  ];
  return (
    <div className="mx-auto max-w-5xl px-4 sm:px-6 py-12 space-y-8">
      <div>
        <h1 className="text-3xl font-bold text-navy-900">How It Works</h1>
        <p className="mt-2 text-slate-600">
          One shared frontend deployment, one Rust Axum API, and one isolated multi-tenant database serve every published pharmacy subdomain.
        </p>
      </div>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {steps.map(([title, desc]) => (
          <Card key={title}>
            <CardContent className="p-5 space-y-1.5">
              <h2 className="font-semibold text-navy-900">{title}</h2>
              <p className="text-sm text-slate-600 leading-relaxed">{desc}</p>
            </CardContent>
          </Card>
        ))}
      </div>
    </div>
  );
}

export function FeaturesPage() {
  return (
    <div className="mx-auto max-w-5xl px-4 sm:px-6 py-12 space-y-6">
      <h1 className="text-3xl font-bold text-navy-900">Platform Features & Scope</h1>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-5">
        <Card>
          <CardHeader><CardTitle>Included Transparency Features</CardTitle></CardHeader>
          <CardContent className="text-sm text-slate-700 space-y-2">
            <p>• Dedicated pharmacy subdomain routing with strict tenant isolation</p>
            <p>• Bilingual Hindi / English public disclosure pages</p>
            <p>• Multiple drug licences with private evidence & signed reviewer URLs</p>
            <p>• Registered pharmacist registry with explicit, withdrawable photo consent</p>
            <p>• Safe CSV/XLSX stock import with preview, error report & immutable snapshots</p>
            <p>• Weekly update reminders in IST (Asia/Kolkata)</p>
            <p>• Conditional hospital/in-patient PTR/PTC pricing (never fabricated)</p>
            <p>• Stable PNG/SVG QR codes & print-ready counter poster</p>
            <p>• Full platform audit logs & configurable versioned rules</p>
          </CardContent>
        </Card>
        <Card>
          <CardHeader><CardTitle>Intentionally Excluded</CardTitle></CardHeader>
          <CardContent className="text-sm text-slate-700 space-y-2">
            <p>• No medicine ordering or shopping carts</p>
            <p>• No online checkout, payments, or UPI collection</p>
            <p>• No home delivery or marketplace workflows</p>
            <p>• No prescription uploads or teleconsultation</p>
            <p>• No patient accounts or patient medical records</p>
            <p>• No fake live status bars or unverified government seals</p>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

export function ForOwnersPage() {
  return (
    <div className="mx-auto max-w-4xl px-4 sm:px-6 py-12 space-y-5">
      <h1 className="text-3xl font-bold text-navy-900">For Pharmacy Owners</h1>
      <p className="text-slate-600">
        Designed for standalone retail pharmacies, hospital/in-patient pharmacies, and nursing homes in Uttar Pradesh — usable comfortably from low-cost Android phones.
      </p>
      <Alert variant="info">
        Keep private documents strictly private: Aadhaar, PAN, personal home address, bank details, and procurement invoices are never published on your public pharmacy page.
      </Alert>
    </div>
  );
}

export function FaqPage() {
  const faqs = [
    ['Is this a government portal or UP FSDA certified site?', 'No. This is an independent information-hosting SaaS platform. Checks performed by administrators are labelled “Platform reviewed” only — never government certified.'],
    ['Can visitors buy medicines through my subdomain?', 'No. The platform provides read-only public information only, with no ordering, carts, checkout, payments, or delivery.'],
    ['What happens if a CSV/XLSX stock import has errors?', 'The import stops at validation and shows a row-by-row error report. Your previously published stock list and Last Updated date remain untouched.'],
    ['Do standalone retail pharmacies have to publish PTR/PTC?', 'No. PTR/PTC disclosure is disabled by default for standalone retail pharmacies and enabled only when confirmed applicable rules require it for hospital/in-patient categories.'],
    ['Is the counter QR code a payment QR?', 'No. It encodes only your public pharmacy information URL and is clearly labelled as an information QR, not a UPI/payment QR.'],
  ];
  return (
    <div className="mx-auto max-w-4xl px-4 sm:px-6 py-12 space-y-4">
      <h1 className="text-3xl font-bold text-navy-900">Frequently Asked Questions</h1>
      {faqs.map(([q, a]) => (
        <Card key={q}>
          <CardContent className="p-5 space-y-1.5">
            <h2 className="font-semibold text-navy-900">{q}</h2>
            <p className="text-sm text-slate-600">{a}</p>
          </CardContent>
        </Card>
      ))}
    </div>
  );
}

export function ContactPage() {
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [phone, setPhone] = useState('');
  const [message, setMessage] = useState('');
  const [feedback, setFeedback] = useState<{ type: 'success' | 'error'; text: string } | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const onSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setSubmitting(true);
    setFeedback(null);
    try {
      const res = await apiRequest<{ message: string }>('/api/v1/public/contact', {
        method: 'POST',
        body: JSON.stringify({ name, email, phone, message }),
      });
      setFeedback({ type: 'success', text: res.message });
      setName('');
      setEmail('');
      setPhone('');
      setMessage('');
    } catch (err: any) {
      setFeedback({ type: 'error', text: err.message || 'Unable to submit inquiry.' });
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="mx-auto max-w-2xl px-4 sm:px-6 py-12 space-y-6">
      <div>
        <h1 className="text-3xl font-bold text-navy-900">Contact Platform Support</h1>
        <p className="text-sm text-slate-600 mt-1">
          Do not submit patient medical details, prescriptions, Aadhaar, or bank information through this form.
        </p>
      </div>
      <Card>
        <CardContent className="p-6">
          <form onSubmit={onSubmit} className="space-y-4">
            {feedback && <Alert variant={feedback.type}>{feedback.text}</Alert>}
            <div>
              <Label htmlFor="c-name">Full Name</Label>
              <Input id="c-name" required value={name} onChange={(e) => setName(e.target.value)} />
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <Label htmlFor="c-email">Email</Label>
                <Input id="c-email" type="email" required value={email} onChange={(e) => setEmail(e.target.value)} />
              </div>
              <div>
                <Label htmlFor="c-phone">Phone (optional)</Label>
                <Input id="c-phone" value={phone} onChange={(e) => setPhone(e.target.value)} />
              </div>
            </div>
            <div>
              <Label htmlFor="c-msg">Message</Label>
              <Textarea id="c-msg" rows={4} required value={message} onChange={(e) => setMessage(e.target.value)} />
            </div>
            <Button type="submit" disabled={submitting}>
              {submitting ? 'Submitting...' : 'Send inquiry'}
            </Button>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}

export function LegalPage({ title, body }: { title: string; body: string[] }) {
  return (
    <div className="mx-auto max-w-3xl px-4 sm:px-6 py-12 space-y-5">
      <h1 className="text-3xl font-bold text-navy-900">{title}</h1>
      <Card>
        <CardContent className="p-6 space-y-3 text-sm text-slate-700 leading-relaxed">
          {body.map((p, i) => (
            <p key={i}>{p}</p>
          ))}
        </CardContent>
      </Card>
    </div>
  );
}
