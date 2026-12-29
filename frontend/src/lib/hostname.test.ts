import { describe, it, expect } from 'vitest';
import { parseHostHint } from './hostname';

describe('parseHostHint', () => {
  it('detects platform root hostnames correctly', () => {
    expect(parseHostHint('PLATFORM_ROOT_DOMAIN', 'PLATFORM_ROOT_DOMAIN').isTenantHost).toBe(false);
    expect(parseHostHint('www.PLATFORM_ROOT_DOMAIN', 'PLATFORM_ROOT_DOMAIN').isTenantHost).toBe(false);
    expect(parseHostHint('localhost', 'PLATFORM_ROOT_DOMAIN').isTenantHost).toBe(false);
  });

  it('detects tenant subdomain slugs', () => {
    const res = parseHostHint('gomti-medical-lucknow.PLATFORM_ROOT_DOMAIN', 'PLATFORM_ROOT_DOMAIN');
    expect(res.isTenantHost).toBe(true);
    expect(res.slug).toBe('gomti-medical-lucknow');
  });

  it('never routes reserved subdomains as tenants', () => {
    expect(parseHostHint('admin.PLATFORM_ROOT_DOMAIN', 'PLATFORM_ROOT_DOMAIN').isTenantHost).toBe(false);
    expect(parseHostHint('api.PLATFORM_ROOT_DOMAIN', 'PLATFORM_ROOT_DOMAIN').isTenantHost).toBe(false);
    expect(parseHostHint('upfsda.PLATFORM_ROOT_DOMAIN', 'PLATFORM_ROOT_DOMAIN').isTenantHost).toBe(false);
  });

  it('supports dev preview query parameter on localhost', () => {
    const res = parseHostHint('localhost', 'PLATFORM_ROOT_DOMAIN', '?preview_tenant=awadh-hospital-pharmacy');
    expect(res.isTenantHost).toBe(true);
    expect(res.slug).toBe('awadh-hospital-pharmacy');
  });

  it('treats unknown custom domains as tenant candidates for server validation', () => {
    const res = parseHostHint('pharmacy.CUSTOM_DOMAIN', 'PLATFORM_ROOT_DOMAIN');
    expect(res.isTenantHost).toBe(true);
    expect(res.slug).toBeNull();
  });

  it('keeps default *.vercel.app host on the main platform site when root domain is placeholder', () => {
    expect(parseHostHint('frontend-1gso.vercel.app', 'PLATFORM_ROOT_DOMAIN').isTenantHost).toBe(false);
    expect(parseHostHint('pharmacy.CUSTOM_DOMAIN', 'myplatform.example').isTenantHost).toBe(true);
  });
});
