import { useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import { useAuth } from '@/lib/auth';
import { Alert, Button, Card, CardContent, CardHeader, CardTitle, Input, Label, Select } from '@/components/ui/primitives';

export function LoginPage() {
  const { login } = useAuth();
  const navigate = useNavigate();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const onSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      const user = await login(email, password);
      if (user.roles.includes('super_admin') || user.roles.includes('support_admin')) {
        navigate('/admin');
      } else {
        navigate('/dashboard');
      }
    } catch (err: any) {
      setError(err.message || 'Sign in failed.');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="mx-auto max-w-md px-4 py-14">
      <Card>
        <CardHeader>
          <CardTitle>Sign in to PharmaConnect UP</CardTitle>
          <p className="text-xs text-slate-500 mt-1">
            For pharmacy owners, staff, and platform reviewers. Public visitors do not need an account.
          </p>
        </CardHeader>
        <CardContent>
          <form onSubmit={onSubmit} className="space-y-4">
            {error && <Alert variant="error">{error}</Alert>}
            <div>
              <Label htmlFor="email">Email</Label>
              <Input
                id="email"
                type="email"
                required
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="owner@PLATFORM_ROOT_DOMAIN"
              />
            </div>
            <div>
              <Label htmlFor="password">Password</Label>
              <Input
                id="password"
                type="password"
                required
                value={password}
                onChange={(e) => setPassword(e.target.value)}
              />
            </div>
            <Button type="submit" className="w-full" disabled={loading}>
              {loading ? 'Signing in...' : 'Sign in'}
            </Button>
            <p className="text-xs text-center text-slate-600">
              New pharmacy?{' '}
              <Link to="/register" className="text-navy-800 font-medium hover:underline">
                Create an owner account
              </Link>
            </p>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}

export function RegisterPage() {
  const { register } = useAuth();
  const navigate = useNavigate();
  const [fullName, setFullName] = useState('');
  const [email, setEmail] = useState('');
  const [phone, setPhone] = useState('');
  const [password, setPassword] = useState('');
  const [lang, setLang] = useState<'en' | 'hi'>('en');
  const [accept, setAccept] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const onSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!accept) {
      setError('Please accept the platform terms and privacy notice.');
      return;
    }
    setLoading(true);
    setError(null);
    try {
      await register({
        full_name: fullName,
        email,
        phone: phone || undefined,
        password,
        preferred_lang: lang,
        accept_terms: accept,
      });
      navigate('/dashboard/onboarding');
    } catch (err: any) {
      setError(err.message || 'Registration failed.');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="mx-auto max-w-md px-4 py-12">
      <Card>
        <CardHeader>
          <CardTitle>Register Pharmacy Owner Account</CardTitle>
          <p className="text-xs text-slate-500 mt-1">
            After registering, you can save drafts and complete the onboarding wizard before submitting for platform review.
          </p>
        </CardHeader>
        <CardContent>
          <form onSubmit={onSubmit} className="space-y-4">
            {error && <Alert variant="error">{error}</Alert>}
            <div>
              <Label htmlFor="r-name">Full Name</Label>
              <Input id="r-name" required value={fullName} onChange={(e) => setFullName(e.target.value)} />
            </div>
            <div>
              <Label htmlFor="r-email">Email Address</Label>
              <Input id="r-email" type="email" required value={email} onChange={(e) => setEmail(e.target.value)} />
            </div>
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <Label htmlFor="r-phone">Mobile (optional)</Label>
                <Input id="r-phone" value={phone} onChange={(e) => setPhone(e.target.value)} />
              </div>
              <div>
                <Label htmlFor="r-lang">Preferred Language</Label>
                <Select id="r-lang" value={lang} onChange={(e) => setLang(e.target.value as 'en' | 'hi')}>
                  <option value="en">English</option>
                  <option value="hi">हिंदी (Hindi)</option>
                </Select>
              </div>
            </div>
            <div>
              <Label htmlFor="r-pass">Password (min 8 chars)</Label>
              <Input id="r-pass" type="password" minLength={8} required value={password} onChange={(e) => setPassword(e.target.value)} />
            </div>
            <label className="flex items-start gap-2 text-xs text-slate-600 cursor-pointer">
              <input
                type="checkbox"
                checked={accept}
                onChange={(e) => setAccept(e.target.checked)}
                className="mt-0.5"
              />
              <span>
                I understand this is a transparency information platform (not a government portal or online pharmacy) and accept the terms and privacy policy.
              </span>
            </label>
            <Button type="submit" className="w-full" disabled={loading}>
              {loading ? 'Creating account...' : 'Create account & start onboarding'}
            </Button>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}
