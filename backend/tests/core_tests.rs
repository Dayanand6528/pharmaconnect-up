use pharmaconnect_api::{
    cache::TenantCache,
    qr::{generate_counter_poster_pdf, generate_qr_png, generate_qr_svg},
    routes::import::{parse_csv_rows, validate_stock_matrix},
    storage::{generate_signed_token, verify_signed_token},
    tenant::{classify_host, normalize_hostname, validate_slug_format, HostClassification},
    validation::{is_valid_email, is_valid_pincode, normalize_availability, validate_file_magic, validate_safe_filename},
};
use uuid::Uuid;

#[test]
fn test_hostname_normalization_and_injection_defense() {
    assert_eq!(
        normalize_hostname("Gomti-Medical.PLATFORM_ROOT_DOMAIN:443.").unwrap(),
        "gomti-medical.platform_root_domain"
    );
    // Reject injection / multi-host / path traversal / schemes
    assert!(normalize_hostname("evil.example/path").is_err());
    assert!(normalize_hostname("a.com,b.com").is_err());
    assert!(normalize_hostname("user@host.com").is_err());
    assert!(normalize_hostname("host.com?x=1").is_err());
    assert!(normalize_hostname("-bad.platform_root_domain").is_err());
    assert!(normalize_hostname("bad-.platform_root_domain").is_err());
    assert!(normalize_hostname("").is_err());
}

#[test]
fn test_host_classification_and_reserved_slugs() {
    let root = "PLATFORM_ROOT_DOMAIN";
    assert_eq!(
        classify_host("PLATFORM_ROOT_DOMAIN", root, false),
        HostClassification::PlatformRoot
    );
    assert_eq!(
        classify_host("www.PLATFORM_ROOT_DOMAIN", root, false),
        HostClassification::PlatformRoot
    );
    assert_eq!(
        classify_host("gomti-medical-lucknow.PLATFORM_ROOT_DOMAIN", root, false),
        HostClassification::Subdomain {
            normalized_host: "gomti-medical-lucknow.platform_root_domain".to_string(),
            slug: "gomti-medical-lucknow".to_string()
        }
    );
    // Reserved subdomains must NEVER resolve as a tenant
    for reserved in &["admin", "api", "dashboard", "auth", "mail", "upfsda", "fsda", "www", "support"] {
        let host = format!("{}.PLATFORM_ROOT_DOMAIN", reserved);
        assert!(
            matches!(classify_host(&host, root, false), HostClassification::Invalid { .. } | HostClassification::PlatformRoot),
            "Reserved host {} must not classify as tenant subdomain",
            host
        );
    }
    // Nested subdomain rejected
    assert!(matches!(
        classify_host("a.b.PLATFORM_ROOT_DOMAIN", root, false),
        HostClassification::Invalid { .. }
    ));
    // Dev localhost wildcard tenant
    assert_eq!(
        classify_host("gomti-medical-lucknow.localhost:5173", root, true),
        HostClassification::Subdomain {
            normalized_host: "gomti-medical-lucknow.localhost".to_string(),
            slug: "gomti-medical-lucknow".to_string()
        }
    );
    // External custom domain classified cleanly for exact DB check
    assert!(matches!(
        classify_host("pharmacy.CUSTOM_DOMAIN", root, false),
        HostClassification::CustomDomain { .. }
    ));
}

#[test]
fn test_slug_validation_rules() {
    assert!(validate_slug_format("gomti-medical-lucknow", 3, 48).is_ok());
    assert!(validate_slug_format("ab", 3, 48).is_err());
    assert!(validate_slug_format("-leading", 3, 48).is_err());
    assert!(validate_slug_format("trailing-", 3, 48).is_err());
    assert!(validate_slug_format("double--hyphen", 3, 48).is_err());
    assert!(validate_slug_format("UpperCase", 3, 48).is_err());
    assert!(validate_slug_format("upfsda-official", 3, 48).is_err());
    assert!(validate_slug_format("admin", 3, 48).is_err());
}

#[test]
fn test_stock_csv_validation_duplicates_and_errors() {
    let csv_ok = b"medicine_name,availability_status,mrp,quantity\nParacetamol 500mg,in_stock,24.50,100\nORS Sachet,out_of_stock,21.00,0\n";
    let rows = parse_csv_rows(csv_ok).unwrap();
    let headers: Vec<String> = rows[0].iter().map(|s| s.to_lowercase()).collect();
    let (valid, errors, dups) = validate_stock_matrix(&headers, &rows[1..]);
    assert_eq!(valid.len(), 2);
    assert!(errors.is_empty());
    assert_eq!(dups, 0);

    // Bad import: duplicate medicine + negative MRP + invalid availability
    let csv_bad = b"medicine_name,availability_status,mrp,quantity\nParacetamol 500mg,in_stock,24.50,10\nParacetamol 500mg,in_stock,24.50,5\nBadMed,in_stock,-10,5\nBadStatus,maybe,10,5\n";
    let rows2 = parse_csv_rows(csv_bad).unwrap();
    let (valid2, errors2, dups2) = validate_stock_matrix(&headers, &rows2[1..]);
    assert_eq!(valid2.len(), 1);
    assert_eq!(dups2, 1);
    assert_eq!(errors2.len(), 3);
}

#[test]
fn test_input_and_upload_validators() {
    assert!(is_valid_pincode("226010"));
    assert!(!is_valid_pincode("026010"));
    assert!(!is_valid_pincode("22601"));
    assert!(is_valid_email("owner@example.invalid"));
    assert!(!is_valid_email("not-an-email"));
    assert_eq!(normalize_availability("In Stock").unwrap(), "in_stock");
    assert_eq!(normalize_availability("temporarily unavailable").unwrap(), "temporarily_unavailable");
    assert!(normalize_availability("free_delivery").is_err());

    assert_eq!(validate_safe_filename("../../secret.pdf").unwrap(), "pdf");
    assert!(validate_safe_filename("malware.exe").is_err());
    assert!(validate_file_magic("pdf", b"%PDF-1.7 sample"));
    assert!(!validate_file_magic("pdf", b"not a pdf"));
    assert!(validate_file_magic("png", &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A]));
}

#[test]
fn test_signed_private_file_urls() {
    let secret = "unit-test-secret-key-2026";
    let key = "private/tenant-1/licences/sample.pdf";
    let (sig, exp) = generate_signed_token(key, secret, 300);
    assert!(verify_signed_token(key, exp, &sig, secret));
    // Tampering key fails
    assert!(!verify_signed_token("private/tenant-2/licences/sample.pdf", exp, &sig, secret));
    // Tampering expiry fails
    assert!(!verify_signed_token(key, exp + 100, &sig, secret));
    // Wrong secret fails
    assert!(!verify_signed_token(key, exp, &sig, "wrong-secret"));
    // Already expired fails
    assert!(!verify_signed_token(key, 1000, &sig, secret));
}

#[test]
fn test_qr_and_poster_pdf_generation() {
    let url = "https://gomti-medical-lucknow.PLATFORM_ROOT_DOMAIN";
    let svg = generate_qr_svg(url).unwrap();
    assert!(svg.contains("<svg"));
    assert!(svg.contains("#0B2545"));

    let png = generate_qr_png(url, 8).unwrap();
    assert!(png.starts_with(&[0x89, 0x50, 0x4E, 0x47]));

    let pdf = generate_counter_poster_pdf(
        "Gomti Medical Store",
        "Lucknow",
        url,
        "28 Dec 2026, 09:00 PM IST",
    )
    .unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(pdf.len() > 1500);
}

#[tokio::test]
async fn test_tenant_cache_isolation_and_invalidation() {
    let cache = TenantCache::new(60);
    let tenant_a = Uuid::new_v4();
    let tenant_b = Uuid::new_v4();

    let key_a = TenantCache::key_for_host("alpha.platform_root_domain");
    let key_b = TenantCache::key_for_host("beta.platform_root_domain");

    cache.set(key_a.clone(), tenant_a, "{\"name\":\"Alpha\"}".to_string()).await;
    cache.set(key_b.clone(), tenant_b, "{\"name\":\"Beta\"}".to_string()).await;

    assert_eq!(cache.get(&key_a).await.unwrap(), "{\"name\":\"Alpha\"}");
    assert_eq!(cache.get(&key_b).await.unwrap(), "{\"name\":\"Beta\"}");

    // Invalidate ONLY tenant A — tenant B must remain intact
    cache.invalidate_pharmacy(tenant_a).await;
    assert!(cache.get(&key_a).await.is_none());
    assert_eq!(cache.get(&key_b).await.unwrap(), "{\"name\":\"Beta\"}");
}
