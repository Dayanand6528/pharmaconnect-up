import React, { useState } from 'react';
import { Link, useLocation, useNavigate } from 'react-router-dom';
import { Globe, LogOut, Menu, X } from 'lucide-react';
import { BrandLogo } from './BrandLogo';
import { DisclaimerBanner } from './DisclaimerBanner';
import { Button } from './ui/primitives';
import { useAuth } from '@/lib/auth';
import { useI18n } from '@/i18n';

interface NavItem {
  to: string;
  label: string;
  icon: React.ReactNode;
}

export function DashboardLayout({
  title,
  items,
  children,
}: {
  title: string;
  items: NavItem[];
  children: React.ReactNode;
}) {
  const { user, logout } = useAuth();
  const { lang, toggleLang } = useI18n();
  const location = useLocation();
  const navigate = useNavigate();
  const [drawerOpen, setDrawerOpen] = useState(false);

  const handleLogout = () => {
    logout();
    navigate('/login');
  };

  return (
    <div className="min-h-screen flex flex-col bg-slate-50">
      <DisclaimerBanner />
      <div className="flex flex-1">
        {/* Desktop Sidebar */}
        <aside className="hidden lg:flex w-64 shrink-0 flex-col border-r border-slate-200 bg-white no-print">
          <div className="p-4 border-b border-slate-100">
            <Link to="/">
              <BrandLogo />
            </Link>
            <p className="mt-2 text-xs font-medium text-slate-500 uppercase tracking-wider">
              {title}
            </p>
          </div>
          <nav className="flex-1 p-3 space-y-1">
            {items.map((item) => {
              const active = location.pathname === item.to;
              return (
                <Link
                  key={item.to}
                  to={item.to}
                  className={`flex items-center gap-2.5 rounded-md px-3 py-2.5 text-sm font-medium ${
                    active
                      ? 'bg-navy-900 text-white'
                      : 'text-slate-700 hover:bg-slate-100 hover:text-navy-900'
                  }`}
                >
                  {item.icon}
                  <span>{item.label}</span>
                </Link>
              );
            })}
          </nav>
          <div className="p-4 border-t border-slate-100 space-y-2 text-xs">
            <div className="font-medium text-slate-800 truncate">{user?.full_name}</div>
            <div className="text-slate-500 truncate">{user?.email}</div>
            <div className="flex gap-2 pt-2">
              <Button variant="outline" size="sm" onClick={toggleLang} className="flex-1">
                <Globe className="h-3.5 w-3.5" />
                {lang === 'en' ? 'हिंदी' : 'EN'}
              </Button>
              <Button variant="ghost" size="sm" onClick={handleLogout} aria-label="Sign out">
                <LogOut className="h-4 w-4" />
              </Button>
            </div>
          </div>
        </aside>

        {/* Mobile Drawer */}
        {drawerOpen && (
          <div className="fixed inset-0 z-40 lg:hidden flex">
            <div className="fixed inset-0 bg-black/40" onClick={() => setDrawerOpen(false)} />
            <div className="relative z-50 w-72 max-w-[85vw] bg-white flex flex-col h-full shadow-xl">
              <div className="p-4 border-b border-slate-100 flex items-center justify-between">
                <BrandLogo compact />
                <button onClick={() => setDrawerOpen(false)} aria-label="Close navigation">
                  <X className="h-5 w-5" />
                </button>
              </div>
              <nav className="flex-1 p-3 space-y-1 overflow-y-auto">
                {items.map((item) => (
                  <Link
                    key={item.to}
                    to={item.to}
                    onClick={() => setDrawerOpen(false)}
                    className={`flex items-center gap-2.5 rounded-md px-3 py-2.5 text-sm font-medium ${
                      location.pathname === item.to
                        ? 'bg-navy-900 text-white'
                        : 'text-slate-700 hover:bg-slate-100'
                    }`}
                  >
                    {item.icon}
                    <span>{item.label}</span>
                  </Link>
                ))}
              </nav>
              <div className="p-4 border-t border-slate-100">
                <Button variant="outline" className="w-full" onClick={handleLogout}>
                  <LogOut className="h-4 w-4" /> Sign out
                </Button>
              </div>
            </div>
          </div>
        )}

        <div className="flex-1 flex flex-col min-w-0">
          <header className="lg:hidden h-14 border-b border-slate-200 bg-white px-4 flex items-center justify-between no-print">
            <button onClick={() => setDrawerOpen(true)} className="p-1.5" aria-label="Open menu">
              <Menu className="h-5 w-5 text-navy-900" />
            </button>
            <span className="font-semibold text-sm text-navy-900">{title}</span>
            <Button variant="ghost" size="sm" onClick={toggleLang}>
              {lang === 'en' ? 'हिंदी' : 'EN'}
            </Button>
          </header>

          <main className="flex-1 p-4 sm:p-6 lg:p-8 max-w-6xl w-full mx-auto">{children}</main>
        </div>
      </div>
    </div>
  );
}
