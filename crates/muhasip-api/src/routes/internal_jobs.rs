use axum::extract::{Path, Query, Request, State};
use axum::http::{header, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Json;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::state::{ApiError, AppState, CompletedJobSummary};
use crate::storage::StorageError;

const DEFAULT_LEASE_SECONDS: u64 = 300;

#[derive(Debug, Deserialize)]
pub struct LeaseJobRequest {
    pub worker_id: String,
    pub lease_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct BlobQuery {
    pub lease_token: String,
}

#[derive(Debug, Deserialize)]
pub struct CompleteJobRequest {
    pub lease_token: String,
    pub confidence: Decimal,
    pub result: Value,
}

/// Constant-time byte comparison to avoid timing leaks on `X-Worker-Token`.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Auth middleware protecting `/internal/jobs/*` routes via `X-Worker-Token`.
pub async fn require_worker_token(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let provided = req
        .headers()
        .get("x-worker-token")
        .and_then(|v| v.to_str().ok());

    match provided {
        Some(token) if constant_time_eq(token.as_bytes(), state.worker_token.as_bytes()) => {
            next.run(req).await
        }
        _ => ApiError::Unauthorized("missing or invalid X-Worker-Token".to_string())
            .into_response(),
    }
}

/// `POST /internal/jobs/lease`
///
/// Leases the next queued or lease-expired job, returning `204 No Content` if none are available.
pub async fn lease_job(
    State(state): State<AppState>,
    Json(req): Json<LeaseJobRequest>,
) -> Result<Response, ApiError> {
    let worker_id = req.worker_id.trim();
    if worker_id.is_empty() {
        return Err(ApiError::BadRequest(
            "worker_id cannot be empty".to_string(),
        ));
    }

    let lease_seconds = req.lease_seconds.unwrap_or(DEFAULT_LEASE_SECONDS);
    match state.lease_next_job(worker_id, lease_seconds) {
        Some(leased) => Ok((StatusCode::OK, Json(leased)).into_response()),
        None => Ok(StatusCode::NO_CONTENT.into_response()),
    }
}

/// `GET /internal/jobs/{job_id}/blob?lease_token=...`
///
/// Streams the raw uploaded document bytes from `ObjectStorage` if and only if
/// `(job_id, lease_token)` matches the active lease.
pub async fn download_job_blob(
    State(state): State<AppState>,
    Path(job_id): Path<Uuid>,
    Query(query): Query<BlobQuery>,
) -> Result<Response, ApiError> {
    let storage_key = state.resolve_leased_blob_key(job_id, &query.lease_token)?;
    let bytes = state.storage.get_object(&storage_key).map_err(|err| match err {
        StorageError::NotFound(k) => ApiError::NotFound(format!("blob not found: {k}")),
        other => ApiError::Internal(format!("failed to read job blob: {other}")),
    })?;

    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/octet-stream")],
        bytes,
    )
        .into_response())
}

/// `POST /internal/jobs/{job_id}/complete`
///
/// Verifies lease fencing on `(job_id, lease_token)`, marks the job completed, moves
/// the backing document status to `needs_review`, and automatically generates a balanced
/// Draft voucher (or single-entry record) when the result contains extracted receipt lines.
pub async fn complete_job(
    State(state): State<AppState>,
    Path(job_id): Path<Uuid>,
    Json(req): Json<CompleteJobRequest>,
) -> Result<Json<CompletedJobSummary>, ApiError> {
    let summary = state.complete_job_and_generate_voucher(
        job_id,
        &req.lease_token,
        req.confidence,
        req.result,
    )?;
    Ok(Json(summary))
}
