import { Link } from 'react-router-dom';
import { Building2, FileCheck2, Globe, Lock, QrCode, RefreshCw } from 'lucide-react';
import { Button, Card, CardContent } from '@/components/ui/primitives';
import { useI18n } from '@/i18n';

export function HomePage() {
  const { lang } = useI18n();
  const isHi = lang === 'hi';

  const pillars = [
    {
      icon: <Globe className="h-5 w-5 text-navy-700" />,
      title: isHi ? 'अलग सबडोमेन वेबसाइट' : 'Dedicated Subdomain Page',
      desc: isHi
        ? 'प्रत्येक स्वीकृत फार्मेसी को TENANT_SUBDOMAIN.PLATFORM_ROOT_DOMAIN पर एक स्वतंत्र, मोबाइल-फ़र्स्ट सार्वजनिक सूचना पृष्ठ मिलता है।'
        : 'Each approved pharmacy receives an independent, mobile-first public page at TENANT_SUBDOMAIN.PLATFORM_ROOT_DOMAIN served via one shared platform.',
    },
    {
      icon: <FileCheck2 className="h-5 w-5 text-navy-700" />,
      title: isHi ? 'लाइसेंस और फार्मासिस्ट विवरण' : 'Licences & Pharmacist Records',
      desc: isHi
        ? 'कई दवा लाइसेंस और राज्य फार्मेसी परिषद पंजीकरण दिखाएं। फोटो केवल स्पष्ट सहमति से दिखाई जाती है।'
        : 'Display multiple drug licence forms and registered pharmacist details. Photographs appear only with explicit, withdrawable consent.',
    },
    {
      icon: <RefreshCw className="h-5 w-5 text-navy-700" />,
      title: isHi ? 'साप्ताहिक उपलब्धता अपडेट' : 'Weekly Availability & History',
      desc: isHi
        ? 'मैनुअल या CSV/XLSX आयात से स्टॉक अपडेट करें। असफल आयात कभी पिछली प्रकाशित सूची को नहीं हटाते।'
        : 'Update medicine availability manually or via CSV/XLSX import. Failed imports never erase the previous published list.',
    },
    {
      icon: <QrCode className="h-5 w-5 text-navy-700" />,
      title: isHi ? 'काउंटर सूचना QR पोस्टर' : 'Counter Information QR Poster',
      desc: isHi
        ? 'एक स्थिर सूचना QR और प्रिंट करने योग्य द्विभाषी पोस्टर डाउनलोड करें (भुगतान QR से स्पष्ट रूप से अलग)।'
        : 'Download a stable PNG/SVG QR and print-ready bilingual counter poster, clearly distinguished from UPI/payment QR codes.',
    },
    {
      icon: <Lock className="h-5 w-5 text-navy-700" />,
      title: isHi ? 'कठोर गोपनीयता और अलगाव' : 'Strict Tenant Isolation',
      desc: isHi
        ? 'प्रमाण पत्र, चालान, मात्रा और निजी दस्तावेज़ निजी संग्रहण में सुरक्षित रहते हैं। केवल अनुमोदित फ़ील्ड सार्वजनिक होते हैं।'
        : 'Licences evidence, invoices, quantities, and batch records stay private behind Row Level Security and Rust API authorization.',
    },
    {
      icon: <Building2 className="h-5 w-5 text-navy-700" />,
      title: isHi ? 'सशर्त अस्पताल PTR/PTC' : 'Conditional Hospital Pricing',
      desc: isHi
        ? 'PTR/PTC तालिका केवल लागू अस्पताल/इन-पेशेंट श्रेणियों के लिए चालू होती है। मूल्य कभी मन से नहीं बनाए जाते।'
        : 'PTR/PTC pricing disclosure activates only when applicable rules require it for hospital/in-patient categories. Never fabricated.',
    },
  ];

  return (
    <div>
      {/* Hero */}
      <section className="bg-white border-b border-slate-200">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 py-14 sm:py-20 grid grid-cols-1 lg:grid-cols-12 gap-10 items-center">
          <div className="lg:col-span-7 space-y-5">
            <span className="inline-block rounded-full border border-navy-100 bg-navy-50 px-3 py-1 text-xs font-semibold text-navy-800">
              {isHi
                ? 'उत्तर प्रदेश के लिए बहु-किरायेदार फार्मेसी पारदर्शिता मंच'
                : 'Multi-Tenant Pharmacy Transparency SaaS · Uttar Pradesh'}
            </span>
            <h1 className="text-3xl sm:text-4xl lg:text-5xl font-bold tracking-tight text-navy-900 leading-tight">
              {isHi
                ? 'हर फार्मेसी के लिए स्पष्ट, सार्वजनिक और सुरक्षित सूचना वेबसाइट।'
                : 'Independent public disclosure websites for pharmacies in Uttar Pradesh.'}
            </h1>
            <p className="text-base sm:text-lg text-slate-600 leading-relaxed max-w-2xl">
              {isHi
                ? 'दवा लाइसेंस, पंजीकृत फार्मासिस्ट, साप्ताहिक दवा उपलब्धता और काउंटर सूचना QR कोड एक सुरक्षित मंच पर प्रबंधित करें। यह ऑनलाइन दवा दुकान या सरकारी पोर्टल नहीं है।'
                : 'Publish drug licence details, registered pharmacist records, weekly medicine availability, and a counter-display information QR code from one shared platform. Not an online pharmacy and not a government portal.'}
            </p>
            <div className="flex flex-wrap gap-3 pt-2">
              <Link to="/register">
                <Button size="lg">
                  {isHi ? 'फार्मेसी पंजीकृत करें' : 'Start pharmacy onboarding'}
                </Button>
              </Link>
              <Link to="/directory">
                <Button variant="outline" size="lg">
                  {isHi ? 'प्रकाशित उदाहरण देखें' : 'Browse published directory'}
                </Button>
              </Link>
            </div>
            <p className="text-xs text-slate-500">
              {isHi
                ? '“प्लेटफ़ॉर्म समीक्षित” को सरकारी प्रमाणन न मानें। लॉन्च से पहले आधिकारिक अधिसूचना की पुष्टि आवश्यक है।'
                : '“Platform reviewed” is not government verification or guaranteed legal compliance. Pre-launch assumptions require legal review.'}
            </p>
          </div>

          <div className="lg:col-span-5">
            <Card className="border-navy-100 bg-slate-50">
              <CardContent className="p-6 space-y-4">
                <div className="text-xs font-semibold uppercase tracking-wider text-slate-500">
                  Generic URL Architecture (Placeholders)
                </div>
                <div className="space-y-2 font-mono text-xs">
                  <div className="rounded bg-white border border-slate-200 px-3 py-2 text-navy-900">
                    https://PLATFORM_ROOT_DOMAIN
                  </div>
                  <div className="rounded bg-white border border-slate-200 px-3 py-2 text-navy-900">
                    https://PLATFORM_ROOT_DOMAIN/dashboard
                  </div>
                  <div className="rounded bg-white border border-slate-200 px-3 py-2 text-navy-900">
                    https://PLATFORM_ROOT_DOMAIN/admin
                  </div>
                  <div className="rounded bg-trust-50 border border-trust-100 px-3 py-2 text-trust-700 font-semibold">
                    https://TENANT_SUBDOMAIN.PLATFORM_ROOT_DOMAIN
                  </div>
                </div>
                <p className="text-xs text-slate-600 leading-relaxed">
                  Powered by a modular <strong>Rust (Axum + Tokio + SQLx)</strong> API with server-side hostname resolution, allowlisted public DTOs, and PostgreSQL Row Level Security.
                </p>
              </CardContent>
            </Card>
          </div>
        </div>
      </section>

      {/* Capabilities */}
      <section className="mx-auto max-w-7xl px-4 sm:px-6 py-14">
        <h2 className="text-2xl font-bold text-navy-900 mb-2">
          {isHi ? 'पारदर्शिता के लिए निर्मित, बिक्री के लिए नहीं' : 'Built for transparency, not e-commerce'}
        </h2>
        <p className="text-sm text-slate-600 mb-8 max-w-2xl">
          {isHi
            ? 'कोई कार्ट नहीं, कोई चेकआउट नहीं, कोई ऑनलाइन भुगतान या डिलीवरी नहीं, और कोई रोगी चिकित्सा रिकॉर्ड नहीं।'
            : 'Zero medicine ordering, zero carts/checkout, zero online payments or delivery, and zero patient health records.'}
        </p>
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
          {pillars.map((p) => (
            <Card key={p.title}>
              <CardContent className="p-5 space-y-2.5">
                <div className="h-10 w-10 rounded-md bg-navy-50 flex items-center justify-center">
                  {p.icon}
                </div>
                <h3 className="font-semibold text-navy-900">{p.title}</h3>
                <p className="text-sm text-slate-600 leading-relaxed">{p.desc}</p>
              </CardContent>
            </Card>
          ))}
        </div>
      </section>
    </div>
  );
}
