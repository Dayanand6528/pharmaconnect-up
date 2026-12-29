import { Link } from 'react-router-dom';
import {
  AlertTriangle,
  Building2,
  Calendar,
  ExternalLink,
  FileCheck2,
  Globe,
  Lock,
  Newspaper,
  PhoneCall,
  QrCode,
  RefreshCw,
  ShieldCheck,
} from 'lucide-react';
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

  const licensingGroups = [
    {
      title: isHi ? 'दवा लाइसेंस विवरण (Drug Licences)' : 'Drug Licence Disclosures',
      items: isHi
        ? [
            'लाइसेंस फॉर्म प्रकार (जैसे Form 20, Form 21, 20B / 21B — जो भी लागू हो)',
            'दवा लाइसेंस संख्या और लाइसेंस धारक का नाम',
            'जारी करने वाला प्राधिकरण और जारी करने की तिथि',
            'वैधता प्रकार (निश्चित तिथि या प्रतिधारण/निरंतर) व नवीनीकरण स्थिति',
            'मूल लाइसेंस PDF/फ़ोटो सार्वजनिक नहीं होते — केवल समीक्षा हेतु निजी रहते हैं',
          ]
        : [
            'Applicable licence form type (e.g., Form 20, Form 21, 20B / 21B)',
            'Drug licence number and registered licence-holder name',
            'Issuing authority and licence issue date',
            'Validity type (date-bound or retention/perpetual) and renewal status',
            'Uploaded licence scans/PDFs stay private for authorized review only',
          ],
    },
    {
      title: isHi ? 'फार्मेसी पहचान और परिसर' : 'Firm Identity & Licensed Premises',
      items: isHi
        ? [
            'पंजीकृत फर्म का नाम और सार्वजनिक प्रदर्शन नाम',
            'श्रेणी (स्टैंडअलोन रिटेल, अस्पताल/इन-पेशेंट, या नर्सिंग होम)',
            'लाइसेंस प्राप्त परिसर का पूरा पता, शहर, ज़िला, राज्य और पिनकोड',
            'वैकल्पिक सार्वजनिक फ़ोन, ईमेल और खुलने/छुट्टी का समय (हिंदी व अंग्रेज़ी)',
          ]
        : [
            'Registered firm name and public display name',
            'Pharmacy category (standalone retail, hospital/in-patient, or nursing home)',
            'Full licensed premises address, city/town, district, state, and PIN code',
            'Optional public phone, email, and bilingual opening hours / holiday notes',
          ],
    },
    {
      title: isHi ? 'पंजीकृत फार्मासिस्ट और सहमति' : 'Registered Pharmacist Records',
      items: isHi
        ? [
            'नियुक्त पंजीकृत फार्मासिस्ट का पूरा नाम और योग्यता',
            'राज्य फार्मेसी परिषद (जैसे UP Pharmacy Council) व पंजीकरण संख्या',
            'शिफ्ट समय नोट (यदि लागू हो)',
            'फ़ोटोग्राफ़ केवल स्पष्ट, वापस लेने योग्य लिखित सहमति दर्ज होने पर ही सार्वजनिक होता है',
          ]
        : [
            'Appointed pharmacist full name and qualification',
            'State Pharmacy Council (e.g., UP Pharmacy Council) and registration number',
            'Shift timing note (where applicable)',
            'Photograph is displayed only when explicit, withdrawable consent is recorded',
          ],
    },
    {
      title: isHi ? 'साप्ताहिक स्टॉक और सशर्त मूल्य' : 'Weekly Stock & Conditional PTR/PTC',
      items: isHi
        ? [
            'दवा का नाम, ब्रांड, जेनेरिक/रचना, स्ट्रेंथ, डोज़ेज फॉर्म, पैक और निर्माता',
            'उपलब्धता स्थिति और दृश्यमान “अंतिम अपडेट” तिथि (IST, डिफ़ॉल्ट 7 दिन)',
            'ड्राफ़्ट सहेजने से “अंतिम अपडेट” नहीं बदलता; केवल प्रकाशन पर बदलता है',
            'अस्पताल/इन-पेशेंट फार्मेसियों के लिए चालान-आधारित PTR/PTC (रिटेल के लिए जिला ड्रग इंस्पेक्टर से पुष्टि करें)',
          ]
        : [
            'Medicine name, brand, generic/composition, strength, dosage form, pack, manufacturer',
            'Availability status and visible “Last Updated” timestamp (IST, default 7-day cadence)',
            'Draft saves never reset “Last Updated”; only publishing updates the public timestamp',
            'Invoice-backed PTR/PTC for hospital/in-patient categories (confirm retail scope locally)',
          ],
    },
  ];

  const noticeFacts = [
    {
      label: isHi ? 'प्राधिकरण (रिपोर्टेड)' : 'Authority (Reported)',
      value: isHi
        ? 'UP खाद्य सुरक्षा एवं औषधि प्रशासन (UPFSDA), आयुक्त डॉ. रोशन जैकब'
        : 'UP Food Safety & Drug Administration (UPFSDA), Commissioner Dr. Roshan Jacob',
    },
    {
      label: isHi ? 'रिपोर्टेड परिपत्र संदर्भ' : 'Reported Circular Ref.',
      value: isHi
        ? 'FSDA/OC/2026-27/3208 (एक स्रोत में FSDA/26-27/838 का भी उल्लेख)'
        : 'FSDA/OC/2026-27/3208 (one source also notes FSDA/26-27/838)',
    },
    {
      label: isHi ? 'आदेश / लागू होने की तिथि' : 'Reported Order / Effective Date',
      value: isHi
        ? '1 अक्टूबर 2026 (आदेश) · 1 नवंबर 2026 से लागू'
        : '1 October 2026 (order) · Reported in force from 1 November 2026',
    },
    {
      label: isHi ? 'दायरा' : 'Scope & Purpose',
      value: isHi
        ? 'केवल उत्तर प्रदेश · रिटेल व अस्पताल फार्मेसी (ऑनलाइन बिक्री अनिवार्य नहीं)'
        : 'Uttar Pradesh only · Retail & hospital pharmacies (disclosure-only, not e-commerce)',
    },
  ];

  const timelineItems = [
    {
      date: isHi ? '1 अक्टूबर 2026' : '1 Oct 2026',
      text: isHi
        ? 'प्रेस रिपोर्टों के अनुसार UPFSDA ने राज्य की रिटेल मेडिकल दुकानों और अस्पताल फार्मेसियों को लाइसेंस, फार्मासिस्ट और स्टॉक विवरण वाली सार्वजनिक वेबसाइट व काउंटर QR रखने का निर्देश दिया (कुछ स्रोतों में परिपत्र तिथि 6 अक्टूबर भी दर्ज है)।'
        : 'Press reports state UPFSDA issued directions asking retail medical stores and hospital pharmacies across UP to maintain a public disclosure website and billing-counter QR code (some sources also cite 6 October for circular 3208).',
    },
    {
      date: isHi ? '1 नवंबर 2026' : '1 Nov 2026',
      text: isHi
        ? 'समाचार व अनुपालन सारांशों के अनुसार वेबसाइट पर लाइसेंस, फार्मासिस्ट, साप्ताहिक स्टॉक और काउंटर QR प्रदर्शित करने की प्रभावी तिथि।'
        : 'Reported implementation date for publishing licence details, pharmacist credentials, weekly medicine stock, and a counter-display URL/QR code.',
    },
    {
      date: isHi ? '24–27 नवंबर 2026' : '24–27 Nov 2026',
      text: isHi
        ? 'UPFSDA ने अस्पताल फार्मेसियों के लिए विशेष निरीक्षण अभियान चलाया। UNI India (27 नवंबर) के अनुसार लखनऊ में 13 अस्पताल फार्मेसियों पर कार्रवाई हुई और 9 के लाइसेंस निलंबित किए गए।'
        : 'UPFSDA launched a special inspection drive for hospital pharmacies. UNI India (27 Nov 2026) reported action against 13 hospital pharmacies in Lucknow, with 9 licences suspended.',
    },
    {
      date: isHi ? 'दिसंबर 2026' : 'Early Dec 2026',
      text: isHi
        ? 'ज़िला-स्तरीय रिपोर्टों में बिजनौर (10 अस्पताल/स्टोर), अमरोहा (निजी अस्पतालों के 34 स्टोर — QR कोड न होने पर नोटिस) और सोनभद्र में अस्पताल मेडिकल स्टोरों को वेबसाइट व मूल्य सूची बनाने के निर्देश की जानकारी सामने आई।'
        : 'District-level press summaries reported notices in Bijnor (10 hospitals/stores), Amroha (34 private-hospital stores over missing counter QR codes), and Sonbhadra (directions to hospital stores for websites and price lists).',
    },
  ];

  const sourceLinks = [
    {
      title: isHi ? 'UNI India (27 नव. 2026) — लखनऊ में 9 अस्पताल फार्मेसी लाइसेंस निलंबित' : 'UNI India (27 Nov 2026) — 9 Lucknow hospital pharmacy licences suspended',
      url: 'https://www.uniindia.com/north-india/admin-lucknow-pharma-licences-suspended/259177',
    },
    {
      title: isHi ? 'GKToday (5 अक्टू. 2026) — UP फार्मेसी ऑनलाइन प्रकटीकरण आदेश' : 'GKToday (5 Oct 2026) — UP orders online disclosure by pharmacies',
      url: 'https://www.gktoday.in/uttar-pradesh-orders-online-disclosure-by-pharmacies/',
    },
    {
      title: isHi ? 'Vyapar (3 नव. 2026) — UP FSDA वेबसाइट नियम एवं चेकलिस्ट सारांश' : 'Vyapar (3 Nov 2026) — UP FSDA website rule & checklist summary',
      url: 'https://vyaparapp.in/blog/up-fsda-pharmacy-website-rule/',
    },
    {
      title: isHi ? 'CliniExperts (20 नव. 2025) — अलग CDSCO ADR/PvPI QR व 1800-180-3024 निर्देश' : 'CliniExperts (20 Nov 2025) — Separate CDSCO PvPI ADR QR & 1800-180-3024 directive',
      url: 'https://cliniexperts.com/regulatory-update/display-of-qr-code-at-retail-wholesale-pharmacies-across-the-country-to-report-adverse-drug-reactions-to-pvpi/',
    },
  ];

  return (
    <div>
      {/* Hero */}
      <section className="bg-gradient-to-b from-navy-50/70 via-white to-white border-b border-slate-200/80">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 py-12 sm:py-20 grid grid-cols-1 lg:grid-cols-12 gap-10 items-center">
          <div className="lg:col-span-7 space-y-5 min-w-0">
            <span className="inline-block rounded-full border border-navy-200/80 bg-white px-3.5 py-1 text-xs font-semibold text-navy-800 shadow-[0_1px_2px_rgba(11,51,60,0.05)]">
              {isHi
                ? 'उत्तर प्रदेश के लिए बहु-किरायेदार फार्मेसी पारदर्शिता मंच'
                : 'Multi-Tenant Pharmacy Transparency SaaS · Uttar Pradesh'}
            </span>
            <h1 className="text-3xl sm:text-4xl lg:text-5xl font-bold tracking-tight text-navy-900 leading-[1.14]">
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
            <div className="flex flex-wrap items-center gap-x-5 gap-y-2 text-xs font-semibold text-navy-700 pt-1">
              <a href="#official-notice" className="underline decoration-navy-200 underline-offset-4 hover:text-navy-900 hover:decoration-navy-600 min-h-[32px] inline-flex items-center">
                {isHi ? 'UP FSDA सूचना समाचार पढ़ें ↓' : 'Read UP FSDA notice summary ↓'}
              </a>
              <a href="#licensing-details" className="underline decoration-navy-200 underline-offset-4 hover:text-navy-900 hover:decoration-navy-600 min-h-[32px] inline-flex items-center">
                {isHi ? 'दिखाए जाने वाले लाइसेंस विवरण ↓' : 'See required licensing details ↓'}
              </a>
            </div>
            <p className="text-xs text-slate-500">
              {isHi
                ? '“प्लेटफ़ॉर्म समीक्षित” को सरकारी प्रमाणन न मानें। लॉन्च से पहले आधिकारिक अधिसूचना की पुष्टि आवश्यक है।'
                : '“Platform reviewed” is not government verification or guaranteed legal compliance. Pre-launch assumptions require legal review.'}
            </p>
          </div>

          <div className="lg:col-span-5 min-w-0">
            <Card className="border-navy-100/90 bg-white overflow-hidden shadow-[0_8px_24px_rgba(11,51,60,0.06)]">
              <CardContent className="p-5 sm:p-6 space-y-4">
                <div className="text-xs font-semibold uppercase tracking-wider text-navy-700">
                  Generic URL Architecture (Placeholders)
                </div>
                <div className="space-y-2 font-mono text-xs">
                  <div className="rounded-lg bg-slate-50 border border-slate-200/80 px-3 py-2 text-navy-900 break-all">
                    https://PLATFORM_ROOT_DOMAIN
                  </div>
                  <div className="rounded-lg bg-slate-50 border border-slate-200/80 px-3 py-2 text-navy-900 break-all">
                    https://PLATFORM_ROOT_DOMAIN/dashboard
                  </div>
                  <div className="rounded-lg bg-slate-50 border border-slate-200/80 px-3 py-2 text-navy-900 break-all">
                    https://PLATFORM_ROOT_DOMAIN/admin
                  </div>
                  <div className="rounded-lg bg-trust-50 border border-trust-100 px-3 py-2 text-trust-700 font-semibold break-all">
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

      {/* Reported Official Notice & News Summary */}
      <section id="official-notice" className="bg-navy-50/45 border-b border-navy-100/80 scroll-mt-16">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 py-12 sm:py-16 space-y-6">
          <div className="flex flex-col sm:flex-row sm:items-start sm:justify-between gap-3">
            <div className="space-y-2 max-w-3xl">
              <span className="inline-flex items-center gap-1.5 rounded-full border border-navy-200 bg-white px-3 py-1 text-xs font-semibold text-navy-800">
                <Newspaper className="h-3.5 w-3.5 shrink-0 text-navy-600" aria-hidden="true" />
                {isHi
                  ? 'आधिकारिक सूचना समाचार सारांश (द्वितीयक स्रोतों पर आधारित)'
                  : 'Official Notice News Summary (Based on Press Reports)'}
              </span>
              <h2 className="text-2xl sm:text-3xl font-bold text-navy-900 tracking-tight">
                {isHi
                  ? 'UP FSDA वेबसाइट व काउंटर QR निर्देश (2026) — समाचार अपडेट'
                  : 'UP FSDA Pharmacy Website & QR Notice (2026) — Reported Update'}
              </h2>
              <p className="text-sm text-slate-700 leading-relaxed">
                {isHi
                  ? 'प्रमुख समाचार रिपोर्टों और अनुपालन बुलेटिनों के अनुसार उत्तर प्रदेश खाद्य सुरक्षा एवं औषधि प्रशासन (UPFSDA) ने राज्य की रिटेल मेडिकल दुकानों और अस्पताल फार्मेसियों को लाइसेंस, फार्मासिस्ट और साप्ताहिक स्टॉक विवरण वाली सार्वजनिक वेबसाइट व काउंटर QR कोड रखने का निर्देश दिया है। यह केवल सूचना-प्रकटीकरण नियम है, ऑनलाइन दवा बिक्री का आदेश नहीं।'
                  : 'According to published news and compliance reports, UP Food Safety and Drug Administration (UPFSDA) directed retail medical stores and hospital pharmacies across Uttar Pradesh to maintain a public website showing drug licence details, pharmacist records, and weekly stock, plus a counter-display QR code. It is a disclosure requirement—not a mandate to sell medicines online.'}
              </p>
            </div>
          </div>

          {/* Key Facts Grid */}
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3.5">
            {noticeFacts.map((fact) => (
              <Card key={fact.label} className="border-navy-100/90 bg-white">
                <CardContent className="p-4 space-y-1">
                  <div className="text-[11px] font-semibold uppercase tracking-wide text-navy-700">
                    {fact.label}
                  </div>
                  <div className="text-sm font-medium text-slate-900 leading-snug break-words">
                    {fact.value}
                  </div>
                </CardContent>
              </Card>
            ))}
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-12 gap-5">
            {/* Timeline */}
            <Card className="lg:col-span-7 border-slate-200/90 bg-white">
              <CardContent className="p-5 sm:p-6 space-y-4">
                <h3 className="text-base font-semibold text-navy-900 flex items-center gap-2">
                  <Calendar className="h-4 w-4 text-navy-600 shrink-0" aria-hidden="true" />
                  {isHi ? 'प्रमुख तिथियाँ और रिपोर्ट की गई कार्रवाई' : 'Reported Timeline & Enforcement Activity'}
                </h3>
                <ol className="space-y-3.5 border-l-2 border-navy-100 pl-4">
                  {timelineItems.map((item) => (
                    <li key={item.date} className="space-y-0.5">
                      <div className="text-xs font-bold text-navy-700">{item.date}</div>
                      <p className="text-sm text-slate-700 leading-relaxed">{item.text}</p>
                    </li>
                  ))}
                </ol>
              </CardContent>
            </Card>

            {/* Sources & Verification Disclaimer */}
            <div className="lg:col-span-5 space-y-4">
              <Card className="border-slate-200/90 bg-white">
                <CardContent className="p-5 sm:p-6 space-y-3">
                  <h3 className="text-base font-semibold text-navy-900">
                    {isHi ? 'समाचार और संदर्भ स्रोत' : 'Press & Reference Sources'}
                  </h3>
                  <ul className="space-y-2">
                    {sourceLinks.map((src) => (
                      <li key={src.url}>
                        <a
                          href={src.url}
                          target="_blank"
                          rel="noopener noreferrer"
                          className="group flex items-start justify-between gap-2 rounded-lg border border-slate-200/90 px-3 py-2.5 text-xs font-medium text-navy-800 hover:bg-navy-50 hover:border-navy-200 transition-colors min-h-[44px]"
                        >
                          <span className="leading-snug">{src.title}</span>
                          <ExternalLink className="h-3.5 w-3.5 shrink-0 text-slate-400 group-hover:text-navy-700 mt-0.5" aria-hidden="true" />
                        </a>
                      </li>
                    ))}
                  </ul>
                </CardContent>
              </Card>

              <div className="rounded-xl border border-navy-200/80 bg-white p-4 flex items-start gap-2.5 text-xs text-slate-700 leading-relaxed shadow-[0_1px_2px_rgba(11,51,60,0.03)]">
                <AlertTriangle className="h-4 w-4 shrink-0 text-navy-600 mt-0.5" aria-hidden="true" />
                <p>
                  {isHi ? (
                    <>
                      <strong className="text-navy-900">स्वतंत्र मंच अस्वीकरण:</strong> यह सरकारी पोर्टल नहीं है और UPFSDA से संबद्ध नहीं है। यहाँ दिया गया सारांश समाचार रिपोर्टों पर आधारित है — हस्ताक्षरित मूल परिपत्र PDF यहाँ स्वतंत्र रूप से सत्यापित नहीं किया गया है। किसी भी अंतिम निर्णय से पहले अपने <strong>ज़िला ड्रग इंस्पेक्टर</strong> या विधिक सलाहकार से पुष्टि करें।
                    </>
                  ) : (
                    <>
                      <strong className="text-navy-900">Independent Platform Notice:</strong> PharmaConnect UP is a private software platform, not a government portal or UPFSDA website. This summary is compiled from press reports—the original signed circular PDF has not been independently verified here. Always confirm exact requirements with your <strong>District Drug Inspector</strong> or legal counsel.
                    </>
                  )}
                </p>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Licensing & Disclosure Details */}
      <section id="licensing-details" className="bg-white border-b border-slate-200 scroll-mt-16">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 py-12 sm:py-14 space-y-8">
          <div className="max-w-3xl space-y-2">
            <span className="inline-flex items-center gap-1.5 rounded-full border border-trust-100 bg-trust-50 px-3 py-1 text-xs font-semibold text-trust-800">
              <ShieldCheck className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
              {isHi ? 'लाइसेंसिंग और सार्वजनिक प्रकटीकरण मानक' : 'Licensing & Disclosure Framework'}
            </span>
            <h2 className="text-2xl font-bold text-navy-900">
              {isHi
                ? 'सरकारी लाइसेंसिंग विवरण जो प्रत्येक फार्मेसी पृष्ठ पर दिखते हैं'
                : 'Licensing & regulatory details displayed on pharmacy pages'}
            </h2>
            <p className="text-sm text-slate-600 leading-relaxed">
              {isHi
                ? 'प्रत्येक प्रकाशित सबडोमेन केवल अनुमत (allowlisted) सार्वजनिक फ़ील्ड दिखाता है। संवेदनशील दस्तावेज़ और निजी डेटा कभी सार्वजनिक नहीं होते।'
                : 'Every published pharmacy subdomain projects only allowlisted public fields. Supporting evidence documents and sensitive operational records remain strictly private.'}
            </p>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 gap-5">
            {licensingGroups.map((group) => (
              <Card key={group.title} className="border-slate-200">
                <CardContent className="p-5 space-y-3">
                  <h3 className="text-base font-semibold text-navy-900">{group.title}</h3>
                  <ul className="space-y-2 text-sm text-slate-700">
                    {group.items.map((line) => (
                      <li key={line} className="flex items-start gap-2">
                        <span className="mt-1.5 h-1.5 w-1.5 rounded-full bg-trust-600 shrink-0" aria-hidden="true" />
                        <span className="leading-relaxed">{line}</span>
                      </li>
                    ))}
                  </ul>
                </CardContent>
              </Card>
            ))}
          </div>

          {/* Privacy boundary + separate CDSCO ADR QR notice */}
          <div className="grid grid-cols-1 lg:grid-cols-12 gap-5">
            <Card className="lg:col-span-7 border-slate-200 bg-slate-50">
              <CardContent className="p-5 space-y-3">
                <h3 className="text-sm font-semibold uppercase tracking-wide text-slate-700">
                  {isHi ? 'निजी और वर्जित डेटा सीमा' : 'Privacy & Never-Collected Boundary'}
                </h3>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 text-xs leading-relaxed">
                  <div>
                    <div className="font-semibold text-navy-900 mb-1">
                      {isHi ? 'केवल निजी संग्रहण में सुरक्षित' : 'Kept Strictly Private'}
                    </div>
                    <p className="text-slate-600">
                      {isHi
                        ? 'दवा लाइसेंस PDF/छवियाँ, सहमति प्रमाण, खरीद चालान, सटीक स्टॉक मात्रा, बैच संख्या, एक्सपायरी तिथि और ऑडिट लॉग।'
                        : 'Drug licence scans/PDFs, consent evidence, procurement invoices, exact stock quantities, batch numbers, expiry dates, and audit logs.'}
                    </p>
                  </div>
                  <div>
                    <div className="font-semibold text-navy-900 mb-1">
                      {isHi ? 'कभी एकत्र नहीं किया जाता' : 'Never Collected by This Platform'}
                    </div>
                    <p className="text-slate-600">
                      {isHi
                        ? 'आधार, पैन, निजी घरेलू पता, बैंक विवरण, UPI आईडी, रोगी खाते, पर्चियाँ या चिकित्सा रिकॉर्ड।'
                        : 'Aadhaar, PAN, private home addresses, bank details, UPI IDs, patient accounts, prescriptions, or medical records.'}
                    </p>
                  </div>
                </div>
              </CardContent>
            </Card>

            <Card className="lg:col-span-5 border-navy-200 bg-navy-50/60">
              <CardContent className="p-5 space-y-2">
                <div className="flex items-center gap-2 text-sm font-semibold text-navy-900">
                  <PhoneCall className="h-4 w-4 text-navy-700 shrink-0" aria-hidden="true" />
                  {isHi ? 'अलग CDSCO PvPI ADR QR निर्देश' : 'Separate CDSCO ADR / PvPI QR Notice'}
                </div>
                <p className="text-xs text-slate-700 leading-relaxed">
                  {isHi
                    ? 'UP वेबसाइट QR के अतिरिक्त, CDSCO ने देशभर की रिटेल व थोक फार्मेसियों को प्रतिकूल दवा प्रतिक्रिया (ADR) रिपोर्टिंग हेतु अलग PvPI QR कोड और टोल-फ़्री हेल्पलाइन 1800-180-3024 प्रदर्शित करने का निर्देश दिया है। इसे अपने फार्मेसी सूचना QR या UPI QR के साथ न मिलाएं।'
                    : 'Separate from UP’s website QR, CDSCO has directed retail and wholesale pharmacies nationwide to display a designated PvPI Adverse Drug Reaction (ADR) reporting QR code alongside toll-free helpline 1800-180-3024. Keep it separate from both your disclosure QR and UPI/payment QRs.'}
                </p>
              </CardContent>
            </Card>
          </div>
        </div>
      </section>

      {/* Capabilities */}
      <section className="mx-auto max-w-7xl px-4 sm:px-6 py-12 sm:py-14">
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
