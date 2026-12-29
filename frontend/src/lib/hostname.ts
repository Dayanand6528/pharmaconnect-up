/**
 * Client-side hostname hint parser.
 * NOTE: Authoritative tenant resolution and isolation ALWAYS happens server-side in the Rust API.
 */
const RESERVED_SUBDOMAINS = new Set([
  'www', 'admin', 'app', 'api', 'dashboard', 'auth', 'mail', 'support', 'help',
  'billing', 'status', 'static', 'assets', 'cdn', 'docs', 'legal', 'privacy', 'terms',
  'upfsda', 'fsda', 'gov', 'india', 'pharmaconnect',
]);

export interface HostRouteHint {
  isTenantHost: boolean;
  tenantHost: string | null;
  slug: string | null;
}

export function parseHostHint(
  hostname: string,
  configuredRootDomain: string = 'PLATFORM_ROOT_DOMAIN',
  search: string = ''
): HostRouteHint {
  // Dev convenience: `?preview_tenant=<slug>` lets developers test tenant view on localhost without editing hosts file
  const params = new URLSearchParams(search);
  const previewSlug = params.get('preview_tenant')?.trim().toLowerCase();
  if (previewSlug && /^[a-z0-9][a-z0-9-]*[a-z0-9]$/.test(previewSlug) && !RESERVED_SUBDOMAINS.has(previewSlug)) {
    return {
      isTenantHost: true,
      tenantHost: `${previewSlug}.${configuredRootDomain.toLowerCase()}`,
      slug: previewSlug,
    };
  }

  const host = hostname.trim().toLowerCase().replace(/\.$/, '');
  const root = configuredRootDomain.trim().toLowerCase().replace(/\.$/, '');

  if (
    !host ||
    host === root ||
    host === `www.${root}` ||
    host === 'localhost' ||
    host === '127.0.0.1' ||
    (root === 'platform_root_domain' && host.endsWith('.vercel.app'))
  ) {
    return { isTenantHost: false, tenantHost: null, slug: null };
  }

  if (host.endsWith('.localhost')) {
    const sub = host.slice(0, -'.localhost'.length);
    if (!sub.includes('.') && !RESERVED_SUBDOMAINS.has(sub)) {
      return { isTenantHost: true, tenantHost: host, slug: sub };
    }
    return { isTenantHost: false, tenantHost: null, slug: null };
  }

  const suffix = `.${root}`;
  if (host.endsWith(suffix)) {
    const sub = host.slice(0, -suffix.length);
    if (sub && !sub.includes('.') && !RESERVED_SUBDOMAINS.has(sub)) {
      return { isTenantHost: true, tenantHost: host, slug: sub };
    }
    return { isTenantHost: false, tenantHost: null, slug: null };
  }

  // External custom domain candidate — let server verify exact mapping
  return { isTenantHost: true, tenantHost: host, slug: null };
}
