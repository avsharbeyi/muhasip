"""Main polling loop for the self-hosted Muhasip AI worker.

Security boundary:
- Communicates EXCLUSIVELY with `muhasip-api` via `X-Worker-Token`.
- NEVER receives PostgreSQL or MinIO/S3 credentials.
- Runs 2-tier self-hosted AI: Tier 3A (PaddleOCR + local 7B vLLM) with automatic fallback to
  Tier 3B (local Qwen2.5-VL) ONLY when confidence < CONFIDENCE_THRESHOLD.
"""

from __future__ import annotations

import logging
import os
import socket
import time
from dataclasses import dataclass
from decimal import Decimal

import httpx

from worker_ai.ocr import PaddleOcrEngine
from worker_ai.schemas import CompleteJobRequest, ExtractionResult, LeasedJob, LeaseJobRequest
from worker_ai.vlm import LocalVllmClient

logger = logging.getLogger("muhasip.worker_ai")


@dataclass(frozen=True)
class WorkerConfig:
    api_base_url: str
    worker_token: str
    worker_id: str
    vllm_text_base_url: str
    vllm_text_model: str
    vllm_vision_base_url: str
    vllm_vision_model: str
    vllm_api_key: str
    confidence_threshold: Decimal
    lease_seconds: int
    poll_interval_seconds: float
    use_gpu_ocr: bool

    @classmethod
    def from_env(cls) -> WorkerConfig:
        worker_token = os.environ.get(
            "WORKER_TOKEN", "muhasip-dev-worker-token-change-in-prod"
        )
        return cls(
            api_base_url=os.environ.get("MUHASIP_API_URL", "http://muhasip-api:8080").rstrip("/"),
            worker_token=worker_token,
            worker_id=os.environ.get("WORKER_ID", f"worker-{socket.gethostname()}"),
            vllm_text_base_url=os.environ.get("VLLM_TEXT_BASE_URL", "http://vllm-text:8000/v1"),
            vllm_text_model=os.environ.get("VLLM_TEXT_MODEL", "Qwen/Qwen2.5-7B-Instruct-AWQ"),
            vllm_vision_base_url=os.environ.get(
                "VLLM_VISION_BASE_URL", "http://vllm-vision:8000/v1"
            ),
            vllm_vision_model=os.environ.get(
                "VLLM_VISION_MODEL", "Qwen/Qwen2.5-VL-7B-Instruct-AWQ"
            ),
            vllm_api_key=os.environ.get("VLLM_API_KEY", "local-vllm"),
            confidence_threshold=Decimal(os.environ.get("CONFIDENCE_THRESHOLD", "0.85")),
            lease_seconds=int(os.environ.get("LEASE_SECONDS", "300")),
            poll_interval_seconds=float(os.environ.get("POLL_INTERVAL_SECONDS", "2.0")),
            use_gpu_ocr=os.environ.get("PADDLE_USE_GPU", "false").lower() in ("1", "true", "yes"),
        )


class MuhasipApiClient:
    """Thin HTTP client for the lease-fenced `/internal/jobs/*` API."""

    def __init__(self, base_url: str, worker_token: str, timeout_seconds: float = 60.0) -> None:
        self._base_url = base_url.rstrip("/")
        self._headers = {"X-Worker-Token": worker_token}
        self._http = httpx.Client(timeout=timeout_seconds)

    def close(self) -> None:
        self._http.close()

    def lease_next(self, worker_id: str, lease_seconds: int) -> LeasedJob | None:
        payload = LeaseJobRequest(worker_id=worker_id, lease_seconds=lease_seconds).model_dump()
        resp = self._http.post(
            f"{self._base_url}/internal/jobs/lease",
            headers=self._headers,
            json=payload,
        )
        if resp.status_code == 204:
            return None
        resp.raise_for_status()
        return LeasedJob.model_validate(resp.json())

    def download_blob(self, download_path: str) -> bytes:
        url = (
            download_path
            if download_path.startswith("http://") or download_path.startswith("https://")
            else f"{self._base_url}{download_path}"
        )
        resp = self._http.get(url, headers=self._headers)
        resp.raise_for_status()
        return resp.content

    def complete_job(self, job_id: str, req: CompleteJobRequest) -> bool:
        """Returns True if accepted (200), False if fenced out by a newer lease (409)."""
        resp = self._http.post(
            f"{self._base_url}/internal/jobs/{job_id}/complete",
            headers=self._headers,
            json=req.model_dump(mode="json"),
        )
        if resp.status_code == 409:
            logger.warning("Job %s lease fenced (409 Conflict); discarding stale result.", job_id)
            return False
        resp.raise_for_status()
        return True


def execute_job(
    config: WorkerConfig,
    api: MuhasipApiClient,
    ocr: PaddleOcrEngine,
    vllm: LocalVllmClient,
    job: LeasedJob,
) -> ExtractionResult:
    """Executes a single leased job using Tier 3A with conditional Tier 3B vision fallback."""
    if job.job_type == "classify_items":
        return vllm.classify_line_items(job.payload, job.company_nace)

    # ocr_extract: download blob via lease-fenced API endpoint
    raw_bytes = api.download_blob(job.download_path)
    filename = str(job.payload.get("filename", "document.pdf"))

    # Tier 3A: PaddleOCR + local 7B text vLLM
    ocr_out = ocr.extract(raw_bytes, filename)
    tier3a_result = vllm.extract_from_ocr_text(
        ocr_text=ocr_out.text,
        company_nace=job.company_nace,
        ocr_confidence=ocr_out.mean_confidence,
    )

    if tier3a_result.confidence >= config.confidence_threshold:
        return tier3a_result

    # Tier 3B fallback: local Qwen2.5-VL ONLY when Tier 3A confidence < threshold
    logger.info(
        "Job %s Tier 3A confidence %s < %s; escalating to Tier 3B Qwen2.5-VL.",
        job.job_id,
        tier3a_result.confidence,
        config.confidence_threshold,
    )
    return vllm.extract_from_document_image(
        raw_bytes=raw_bytes,
        filename=filename,
        company_nace=job.company_nace,
        ocr_hint=ocr_out.text,
    )


def run_once(
    config: WorkerConfig,
    api: MuhasipApiClient,
    ocr: PaddleOcrEngine,
    vllm: LocalVllmClient,
) -> bool:
    """Attempts to lease and process one job. Returns True if a job was processed."""
    job = api.lease_next(config.worker_id, config.lease_seconds)
    if job is None:
        return False

    logger.info("Leased job %s (%s) for NACE %s", job.job_id, job.job_type, job.company_nace)
    extraction = execute_job(config, api, ocr, vllm, job)
    complete_req = CompleteJobRequest(
        lease_token=job.lease_token,
        confidence=extraction.confidence,
        result=extraction.model_dump(mode="json"),
    )
    api.complete_job(job.job_id, complete_req)
    return True


def run_forever(config: WorkerConfig) -> None:
    api = MuhasipApiClient(config.api_base_url, config.worker_token)
    ocr = PaddleOcrEngine(lang="tr", use_gpu=config.use_gpu_ocr)
    vllm = LocalVllmClient(
        text_base_url=config.vllm_text_base_url,
        text_model=config.vllm_text_model,
        vision_base_url=config.vllm_vision_base_url,
        vision_model=config.vllm_vision_model,
        api_key=config.vllm_api_key,
    )
    try:
        logger.info(
            "Starting Muhasip worker-ai (%s) polling %s",
            config.worker_id,
            config.api_base_url,
        )
        while True:
            try:
                processed = run_once(config, api, ocr, vllm)
                if not processed:
                    time.sleep(config.poll_interval_seconds)
            except KeyboardInterrupt:
                logger.info("Worker shutting down cleanly.")
                break
            except Exception:
                logger.exception("Unhandled error while processing job; backing off.")
                time.sleep(config.poll_interval_seconds)
    finally:
        api.close()
        vllm.close()


def cli() -> None:
    logging.basicConfig(
        level=os.environ.get("LOG_LEVEL", "INFO"),
        format="%(asctime)s %(levelname)s %(name)s - %(message)s",
    )
    run_forever(WorkerConfig.from_env())


if __name__ == "__main__":
    cli()
