use std::path::PathBuf;

use chrono::{TimeZone, Utc};
use muhasip_api::{
    sign_sigv4_headers, ApiError, ObjectStorage, S3MinioConfig, S3MinioStorage, StorageError,
};

#[test]
fn sigv4_produces_valid_authorization_header_and_amz_headers() {
    let ts = Utc
        .with_ymd_and_hms(2026, 4, 15, 10, 30, 0)
        .single()
        .expect("valid UTC timestamp");
    let payload = b"<Invoice><ID>GIB2026000000001</ID></Invoice>";

    let headers_a = sign_sigv4_headers(
        "PUT",
        "minio:9000",
        "/muhasip-documents/tenant-1/invoice.xml",
        payload,
        "tr-local-1",
        "muhasip_minio",
        "change_me_minio_password",
        ts,
    );
    let headers_b = sign_sigv4_headers(
        "PUT",
        "minio:9000",
        "/muhasip-documents/tenant-1/invoice.xml",
        payload,
        "tr-local-1",
        "muhasip_minio",
        "change_me_minio_password",
        ts,
    );

    assert_eq!(headers_a, headers_b, "SigV4 signing must be deterministic");
    assert_eq!(headers_a.host, "minio:9000");
    assert_eq!(headers_a.x_amz_date, "20260415T103000Z");
    assert_eq!(headers_a.x_amz_content_sha256.len(), 64);
    assert!(
        headers_a
            .x_amz_content_sha256
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "x-amz-content-sha256 must be lowercase hex"
    );

    assert!(
        headers_a
            .authorization
            .starts_with("AWS4-HMAC-SHA256 Credential=muhasip_minio/20260415/tr-local-1/s3/aws4_request, "),
        "unexpected Authorization prefix: {}",
        headers_a.authorization
    );
    assert!(
        headers_a
            .authorization
            .contains("SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature="),
        "unexpected SignedHeaders: {}",
        headers_a.authorization
    );

    let sig = headers_a
        .authorization
        .split("Signature=")
        .nth(1)
        .expect("Signature= segment missing");
    assert_eq!(sig.len(), 64, "SigV4 signature must be 64 hex chars");
    assert!(
        sig.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "SigV4 signature must be lowercase hex: {sig}"
    );
}

#[test]
fn s3_minio_storage_rejects_path_traversal_keys() {
    let storage = S3MinioStorage::new(S3MinioConfig {
        endpoint: "http://minio:9000".to_string(),
        bucket: "muhasip-documents".to_string(),
        region: "tr-local-1".to_string(),
        access_key: "muhasip_minio".to_string(),
        secret_key: "change_me_minio_password".to_string(),
    })
    .expect("valid S3MinioConfig");

    let put_err = storage
        .put_object("../escape.xml", b"evil")
        .expect_err("path traversal key must be rejected on put_object");
    assert!(matches!(put_err, StorageError::InvalidKey(_)));
    let put_api_err: ApiError = put_err.into();
    assert!(
        matches!(put_api_err, ApiError::BadRequest(_)),
        "expected ApiError::BadRequest, got {put_api_err:?}"
    );

    let get_err = storage
        .get_object("../escape.xml")
        .expect_err("path traversal key must be rejected on get_object");
    assert!(matches!(get_err, StorageError::InvalidKey(_)));
    let get_api_err: ApiError = get_err.into();
    assert!(
        matches!(get_api_err, ApiError::BadRequest(_)),
        "expected ApiError::BadRequest, got {get_api_err:?}"
    );

    let backslash_put_err = storage
        .put_object("tenant-1\\escape.xml", b"evil")
        .expect_err("backslash in key must be rejected on put_object");
    assert!(matches!(backslash_put_err, StorageError::InvalidKey(_)));

    let backslash_get_err = storage
        .get_object("tenant-1\\nested\\doc.pdf")
        .expect_err("backslash in key must be rejected on get_object");
    assert!(matches!(backslash_get_err, StorageError::InvalidKey(_)));
}

#[test]
fn production_dockerfiles_and_compose_wire_all_5_services() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("repo root")
        .to_path_buf();

    let api_dockerfile = std::fs::read_to_string(repo_root.join("Dockerfile"))
        .expect("root Dockerfile for muhasip-api must exist");
    assert!(
        api_dockerfile.contains("muhasip-api")
            && api_dockerfile.contains("tax-data")
            && api_dockerfile.contains("migrations"),
        "root Dockerfile must build muhasip-api and bundle tax-data/ and migrations/"
    );

    let web_dockerfile = std::fs::read_to_string(repo_root.join("web/Dockerfile"))
        .expect("web/Dockerfile for Next.js production build must exist");
    assert!(
        web_dockerfile.contains("node:22") && web_dockerfile.contains("standalone"),
        "web/Dockerfile must use Node 22 and Next.js standalone output"
    );

    let compose = std::fs::read_to_string(repo_root.join("docker-compose.yml"))
        .expect("docker-compose.yml must exist");
    for service in ["postgres:", "minio:", "muhasip-api:", "web:", "worker-ai:"] {
        assert!(
            compose.contains(service),
            "docker-compose.yml missing service definition `{service}`"
        );
    }
    assert!(
        compose.contains("dockerfile: Dockerfile"),
        "muhasip-api in docker-compose.yml must reference root Dockerfile"
    );
    assert!(
        compose.contains("muhasip-api:8080"),
        "web service in docker-compose.yml must point to muhasip-api:8080"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn s3_minio_storage_put_and_get_roundtrip_over_path_style_http() {
    use std::collections::HashMap;
    use std::sync::{Arc, RwLock};

    use axum::body::Bytes;
    use axum::extract::{Path, State};
    use axum::http::{HeaderMap, StatusCode};
    use axum::routing::put;
    use axum::Router;
    use tokio::net::TcpListener;

    type MockBucket = Arc<RwLock<HashMap<String, Vec<u8>>>>;
    let store: MockBucket = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route(
            "/{bucket}/{*key}",
            put(
                |State(store): State<MockBucket>,
                 Path((bucket, key)): Path<(String, String)>,
                 headers: HeaderMap,
                 body: Bytes| async move {
                    let auth = headers
                        .get("authorization")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("");
                    if !auth.starts_with("AWS4-HMAC-SHA256 ")
                        || !headers.contains_key("x-amz-date")
                        || !headers.contains_key("x-amz-content-sha256")
                    {
                        return StatusCode::FORBIDDEN;
                    }
                    store
                        .write()
                        .unwrap()
                        .insert(format!("{bucket}/{key}"), body.to_vec());
                    StatusCode::OK
                },
            )
            .get(
                |State(store): State<MockBucket>,
                 Path((bucket, key)): Path<(String, String)>,
                 headers: HeaderMap| async move {
                    let auth = headers
                        .get("authorization")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("");
                    if !auth.starts_with("AWS4-HMAC-SHA256 ") {
                        return (StatusCode::FORBIDDEN, Vec::new());
                    }
                    match store.read().unwrap().get(&format!("{bucket}/{key}")).cloned() {
                        Some(bytes) => (StatusCode::OK, bytes),
                        None => (StatusCode::NOT_FOUND, Vec::new()),
                    }
                },
            ),
        )
        .with_state(store);

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind mock minio listener");
    let addr = listener.local_addr().expect("local addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let storage = S3MinioStorage::new(S3MinioConfig {
        endpoint: format!("http://{addr}"),
        bucket: "muhasip-documents".to_string(),
        region: "tr-local-1".to_string(),
        access_key: "muhasip_minio".to_string(),
        secret_key: "change_me_minio_password".to_string(),
    })
    .expect("valid S3MinioStorage");

    let payload = b"self-hosted minio sigv4 payload";
    let stored = storage
        .put_object("tenant-42/2026/inv-001.xml", payload)
        .expect("put_object should succeed against mock MinIO");
    assert_eq!(stored.key, "tenant-42/2026/inv-001.xml");
    assert_eq!(stored.size_bytes, payload.len());
    assert_eq!(stored.sha256.len(), 64);

    let fetched = storage
        .get_object("tenant-42/2026/inv-001.xml")
        .expect("get_object should return uploaded bytes");
    assert_eq!(fetched, payload);

    let missing = storage
        .get_object("tenant-42/2026/does-not-exist.xml")
        .expect_err("missing object should return NotFound");
    assert!(matches!(missing, StorageError::NotFound(_)));
}
