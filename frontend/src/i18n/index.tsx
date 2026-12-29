import React, { createContext, useContext, useState } from 'react';

export type Lang = 'en' | 'hi';

const dict = {
  brand: { en: 'PharmaConnect UP', hi: 'फार्माकनेक्ट यूपी' },
  tagline: {
    en: 'Public Pharmacy Information & Transparency Platform',
    hi: 'सार्वजनिक फार्मेसी सूचना और पारदर्शिता मंच',
  },
  nonGovBanner: {
    en: 'Information platform only — NOT an online pharmacy, NOT a government portal. “Platform reviewed” does not imply government certification.',
    hi: 'यह केवल सूचना मंच है — यह ऑनलाइन फार्मेसी या सरकारी पोर्टल नहीं है। “प्लेटफ़ॉर्म समीक्षित” का अर्थ सरकारी प्रमाणन नहीं है।',
  },
  availabilityDisclaimer: {
    en: 'Availability can change. Please contact the pharmacy to confirm before visiting.',
    hi: 'उपलब्धता बदल सकती है। कृपया आने से पहले पुष्टि के लिए फार्मेसी से संपर्क करें।',
  },
  nav: {
    home: { en: 'Home', hi: 'होम' },
    howItWorks: { en: 'How it works', hi: 'यह कैसे काम करता है' },
    features: { en: 'Features', hi: 'सुविधाएँ' },
    forOwners: { en: 'For owners', hi: 'फार्मेसी मालिकों के लिए' },
    directory: { en: 'Directory', hi: 'फार्मेसी सूची' },
    faq: { en: 'FAQ', hi: 'सामान्य प्रश्न' },
    contact: { en: 'Contact', hi: 'संपर्क' },
    login: { en: 'Login', hi: 'लॉगिन' },
    register: { en: 'Register pharmacy', hi: 'फार्मेसी पंजीकृत करें' },
    dashboard: { en: 'Dashboard', hi: 'डैशबोर्ड' },
    admin: { en: 'Admin', hi: 'प्रशासन' },
  },
  publicPage: {
    overview: { en: 'Pharmacy Overview', hi: 'फार्मेसी विवरण' },
    licences: { en: 'Drug Licences', hi: 'दवा लाइसेंस विवरण' },
    pharmacists: { en: 'Registered Pharmacists', hi: 'पंजीकृत फार्मासिस्ट' },
    availability: { en: 'Medicine Availability', hi: 'दवा उपलब्धता सूची' },
    lastUpdated: { en: 'Last Updated', hi: 'अंतिम अपडेट' },
    conditionalPricing: { en: 'Conditional Hospital / In-Patient Pricing (PTR / PTC)', hi: 'सशर्त अस्पताल / इन-पेशेंट मूल्य सूची (PTR / PTC)' },
    contactHours: { en: 'Contact & Opening Hours', hi: 'संपर्क और खुलने का समय' },
    infoQrNote: {
      en: 'Information QR Code — Not a UPI / Payment QR',
      hi: 'सूचना QR कोड — यह UPI / भुगतान QR नहीं है',
    },
    noPhotoConsent: {
      en: 'No public photo displayed (consent not active)',
      hi: 'सार्वजनिक फोटो प्रदर्शित नहीं (सहमति सक्रिय नहीं)',
    },
    searchPlaceholder: {
      en: 'Search by medicine, brand, generic, or composition...',
      hi: 'दवा, ब्रांड, जेनेरिक या साल्ट से खोजें...',
    },
  },
};

interface I18nContextValue {
  lang: Lang;
  setLang: (l: Lang) => void;
  toggleLang: () => void;
  t: typeof dict;
}

const I18nContext = createContext<I18nContextValue | null>(null);

export function I18nProvider({ children }: { children: React.ReactNode }) {
  const defaultLang: Lang = import.meta.env.VITE_DEFAULT_LANGUAGE === 'hi' ? 'hi' : 'en';
  const [lang, setLangState] = useState<Lang>(() => {
    try {
      const saved = localStorage.getItem('pc_up_lang');
      return saved === 'hi' || saved === 'en' ? saved : defaultLang;
    } catch {
      return defaultLang;
    }
  });

  const setLang = (l: Lang) => {
    setLangState(l);
    try {
      localStorage.setItem('pc_up_lang', l);
    } catch {
      // ignore
    }
  };

  const toggleLang = () => setLang(lang === 'en' ? 'hi' : 'en');

  return (
    <I18nContext.Provider value={{ lang, setLang, toggleLang, t: dict }}>
      {children}
    </I18nContext.Provider>
  );
}

export function useI18n() {
  const ctx = useContext(I18nContext);
  if (!ctx) throw new Error('useI18n must be used inside I18nProvider');
  return ctx;
}
