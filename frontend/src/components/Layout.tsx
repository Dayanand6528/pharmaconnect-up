import React, { useState } from 'react';
import { Link, useLocation } from 'react-router-dom';
import { Globe, Menu, X } from 'lucide-react';
import { BrandLogo } from './BrandLogo';
import { DisclaimerBanner } from './DisclaimerBanner';
import { Button } from './ui/primitives';
import { useI18n } from '@/i18n';
import { useAuth } from '@/lib/auth';

export function Layout({ children }: { children: React.ReactNode }) {
  const { lang, toggleLang, t } = useI18n();
  const { user, isAdmin, logout } = useAuth();
  const location = useLocation();
  const [menuOpen, setMenuOpen] = useState(false);

  const navLinks = [
    { to: '/', label: t.nav.home[lang] },
    { to: '/how-it-works', label: t.nav.howItWorks[lang] },
    { to: '/features', label: t.nav.features[lang] },
    { to: '/directory', label: t.nav.directory[lang] },
    { to: '/faq', label: t.nav.faq[lang] },
    { to: '/contact', label: t.nav.contact[lang] },
  ];

  return (
    <div className="min-h-screen flex flex-col bg-slate-50">
      <DisclaimerBanner />
      <header className="sticky top-0 z-30 border-b border-slate-200 bg-white">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 h-16 flex items-center justify-between gap-4">
          <Link to="/" className="shrink-0">
            <BrandLogo />
          </Link>

          <nav className="hidden lg:flex items-center gap-1" aria-label="Main navigation">
            {navLinks.map((l) => (
              <Link
                key={l.to}
                to={l.to}
                className={`px-3 py-2 rounded-md text-sm font-medium ${
                  location.pathname === l.to
                    ? 'bg-navy-50 text-navy-900'
                    : 'text-slate-600 hover:bg-slate-100 hover:text-navy-900'
                }`}
              >
                {l.label}
              </Link>
            ))}
          </nav>

          <div className="hidden lg:flex items-center gap-2">
            <Button variant="ghost" size="sm" onClick={toggleLang} aria-label="Switch language">
              <Globe className="h-4 w-4" />
              {lang === 'en' ? 'हिंदी' : 'English'}
            </Button>
            {user ? (
              <>
                <Link to={isAdmin ? '/admin' : '/dashboard'}>
                  <Button variant="outline" size="sm">
                    {isAdmin ? t.nav.admin[lang] : t.nav.dashboard[lang]}
                  </Button>
                </Link>
                <Button variant="ghost" size="sm" onClick={logout}>
                  Logout
                </Button>
              </>
            ) : (
              <>
                <Link to="/login">
                  <Button variant="outline" size="sm">
                    {t.nav.login[lang]}
                  </Button>
                </Link>
                <Link to="/register">
                  <Button size="sm">{t.nav.register[lang]}</Button>
                </Link>
              </>
            )}
          </div>

          <div className="flex lg:hidden items-center gap-2">
            <Button variant="ghost" size="sm" onClick={toggleLang}>
              {lang === 'en' ? 'हिंदी' : 'EN'}
            </Button>
            <button
              className="p-2 rounded-md border border-slate-200 text-navy-900"
              onClick={() => setMenuOpen((v) => !v)}
              aria-label="Toggle menu"
            >
              {menuOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
            </button>
          </div>
        </div>

        {menuOpen && (
          <div className="lg:hidden border-t border-slate-200 bg-white px-4 py-3 space-y-1">
            {navLinks.map((l) => (
              <Link
                key={l.to}
                to={l.to}
                onClick={() => setMenuOpen(false)}
                className="block px-3 py-2.5 rounded-md text-sm font-medium text-slate-800 hover:bg-slate-100"
              >
                {l.label}
              </Link>
            ))}
            <div className="pt-2 border-t border-slate-100 flex flex-col gap-2">
              {user ? (
                <Link to={isAdmin ? '/admin' : '/dashboard'} onClick={() => setMenuOpen(false)}>
                  <Button className="w-full">{isAdmin ? t.nav.admin[lang] : t.nav.dashboard[lang]}</Button>
                </Link>
              ) : (
                <>
                  <Link to="/login" onClick={() => setMenuOpen(false)}>
                    <Button variant="outline" className="w-full">
                      {t.nav.login[lang]}
                    </Button>
                  </Link>
                  <Link to="/register" onClick={() => setMenuOpen(false)}>
                    <Button className="w-full">{t.nav.register[lang]}</Button>
                  </Link>
                </>
              )}
            </div>
          </div>
        )}
      </header>

      <main className="flex-1">{children}</main>

      <footer className="border-t border-slate-200 bg-white text-sm text-slate-600 no-print">
        <div className="mx-auto max-w-7xl px-4 sm:px-6 py-10 grid grid-cols-1 md:grid-cols-3 gap-8">
          <div>
            <BrandLogo />
            <p className="mt-3 text-xs leading-relaxed text-slate-500">
              {t.nonGovBanner[lang]}
            </p>
            <p className="mt-2 text-xs text-slate-400">
              Root domain placeholder: <code>PLATFORM_ROOT_DOMAIN</code>
            </p>
          </div>
          <div>
            <h4 className="font-semibold text-navy-900 mb-3">Platform</h4>
            <ul className="space-y-2 text-xs">
              <li><Link to="/for-owners" className="hover:underline">For pharmacy owners</Link></li>
              <li><Link to="/directory" className="hover:underline">Published pharmacy directory</Link></li>
              <li><Link to="/how-it-works" className="hover:underline">How subdomain hosting works</Link></li>
              <li><Link to="/faq" className="hover:underline">Frequently asked questions</Link></li>
              <li><Link to="/contact" className="hover:underline">Contact support</Link></li>
            </ul>
          </div>
          <div>
            <h4 className="font-semibold text-navy-900 mb-3">Policies & Safeguards</h4>
            <ul className="space-y-2 text-xs">
              <li><Link to="/regulatory-disclaimer" className="hover:underline">Regulatory disclaimer</Link></li>
              <li><Link to="/privacy" className="hover:underline">Privacy policy</Link></li>
              <li><Link to="/terms" className="hover:underline">Terms of service</Link></li>
            </ul>
            <p className="mt-3 text-xs text-slate-500">
              No medicine ordering, no payments, no patient medical records.
            </p>
          </div>
        </div>
        <div className="border-t border-slate-100 py-4 text-center text-xs text-slate-500">
          © {new Date().getFullYear()} PharmaConnect UP — Information Transparency SaaS. Pre-launch assumptions require legal review.
        </div>
      </footer>
    </div>
  );
}
