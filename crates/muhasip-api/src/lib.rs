pub mod auth;
pub mod db;
pub mod ollama_ocr;
pub mod routes;
pub mod state;
pub mod storage;
pub mod vault;

pub use auth::{AuthContext, JwtService, Role};
pub use db::{DbError, PgLeasedJob, TenantDb};
pub use ollama_ocr::{
    call_ollama_extract, extracted_to_normalized_document, parse_ollama_json_payload,
    spawn_ollama_worker, ExtractedLineJson, ExtractedReceiptJson, OllamaOcrConfig,
};
pub use routes::build_router;
pub use state::{ApiError, AppState, CompanyRecord, TenantRecord, TenantStore, UserRecord};
pub use storage::{
    sign_sigv4_headers, InMemoryStorage, LocalFsStorage, ObjectStorage, S3MinioConfig,
    S3MinioStorage, SigV4Headers, StorageError, StoredObject,
};
