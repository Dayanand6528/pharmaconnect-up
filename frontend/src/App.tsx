import { BrowserRouter, Navigate, Route, Routes, useLocation } from 'react-router-dom';
import { AuthProvider, useAuth } from '@/lib/auth';
import { I18nProvider } from '@/i18n';
import { parseHostHint } from '@/lib/hostname';
import { PLATFORM_ROOT_DOMAIN } from '@/lib/utils';
import { Layout } from '@/components/Layout';
import { HomePage } from '@/pages/public/HomePage';
import { DirectoryPage } from '@/pages/public/DirectoryPage';
import {
  ContactPage,
  FaqPage,
  FeaturesPage,
  ForOwnersPage,
  HowItWorksPage,
  LegalPage,
} from '@/pages/public/InfoPages';
import { LoginPage, RegisterPage } from '@/pages/public/AuthPages';
import { TenantPublicPage } from '@/pages/tenant/TenantPublicPage';
import { OwnerDashboard } from '@/pages/owner/OwnerDashboard';
import { AdminDashboard } from '@/pages/admin/AdminDashboard';

function RequireAuth({ children, adminOnly = false }: { children: React.ReactNode; adminOnly?: boolean }) {
  const { user, loading, isAdmin } = useAuth();
  if (loading) {
    return <div className="min-h-screen flex items-center justify-center text-sm text-slate-500">Checking session...</div>;
  }
  if (!user) return <Navigate to="/login" replace />;
  if (adminOnly && !isAdmin) return <Navigate to="/dashboard" replace />;
  return <>{children}</>;
}

function AppRouterInner() {
  const location = useLocation();
  const hostHint = parseHostHint(
    window.location.hostname,
    PLATFORM_ROOT_DOMAIN,
    location.search
  );

  // Subdomain / custom-domain tenant pages render login-free allowlisted view only
  if (hostHint.isTenantHost && hostHint.tenantHost) {
    return <TenantPublicPage tenantHost={hostHint.tenantHost} />;
  }

  return (
    <Routes>
      <Route path="/" element={<Layout><HomePage /></Layout>} />
      <Route path="/how-it-works" element={<Layout><HowItWorksPage /></Layout>} />
      <Route path="/features" element={<Layout><FeaturesPage /></Layout>} />
      <Route path="/for-owners" element={<Layout><ForOwnersPage /></Layout>} />
      <Route path="/directory" element={<Layout><DirectoryPage /></Layout>} />
      <Route path="/faq" element={<Layout><FaqPage /></Layout>} />
      <Route path="/contact" element={<Layout><ContactPage /></Layout>} />
      <Route path="/login" element={<Layout><LoginPage /></Layout>} />
      <Route path="/register" element={<Layout><RegisterPage /></Layout>} />
      <Route
        path="/privacy"
        element={
          <Layout>
            <LegalPage
              title="Privacy Policy"
              body={[
                'PharmaConnect UP collects only pharmacy business disclosures, owner/staff account details, and private compliance evidence supplied by authorized pharmacy representatives.',
                'This platform does not collect patient accounts, prescriptions, medical records, Aadhaar, PAN, private home addresses, or bank details.',
                'Pharmacist photographs are displayed publicly ONLY when explicit, versioned, withdrawable consent is recorded. Withdrawing consent removes the public photo reference promptly.',
                'Private documents (licences, certificates, consent evidence, and procurement invoices) are stored in non-public storage and accessed only through short-lived signed URLs for authorized reviewers.',
              ]}
            />
          </Layout>
        }
      />
      <Route
        path="/terms"
        element={
          <Layout>
            <LegalPage
              title="Terms of Service"
              body={[
                'This platform hosts read-only public information pages for participating pharmacies. It is not an online pharmacy, e-commerce marketplace, delivery service, or government portal.',
                'Pharmacy owners are solely responsible for ensuring submitted licence numbers, pharmacist registrations, medicine availability, and conditional PTR/PTC figures are accurate and lawful.',
                'Platform administrators may suspend or retire tenant pages that violate policy, impersonate official bodies, or contain incomplete/misleading records.',
              ]}
            />
          </Layout>
        }
      />
      <Route
        path="/regulatory-disclaimer"
        element={
          <Layout>
            <LegalPage
              title="Regulatory Disclaimer"
              body={[
                'Configurable fields in this platform reflect unverified product assumptions based on a user-provided summary of a reported UP FSDA disclosure directive (referenced as taking effect 1 November 2026). This is NOT legal advice or confirmation of any government order.',
                'Before commercial launch, verify the original government notification, effective date, pharmacy categories, exemptions, update cadence, licence terminology, and pricing obligations with UP FSDA or the relevant Drug Inspector and obtain Indian legal/privacy review.',
                'Labels such as “Platform reviewed” indicate internal platform review only — never government verification, government certification, or guaranteed legal compliance.',
              ]}
            />
          </Layout>
        }
      />
      <Route path="/dashboard/*" element={<RequireAuth><OwnerDashboard /></RequireAuth>} />
      <Route path="/admin/*" element={<RequireAuth adminOnly><AdminDashboard /></RequireAuth>} />
      <Route path="*" element={<Navigate to="/" replace />} />
    </Routes>
  );
}

export default function App() {
  return (
    <I18nProvider>
      <AuthProvider>
        <BrowserRouter>
          <AppRouterInner />
        </BrowserRouter>
      </AuthProvider>
    </I18nProvider>
  );
}
