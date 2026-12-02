FROM python:3.11-slim

ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PIP_NO_CACHE_DIR=1

# System dependencies for PaddleOCR, OpenCV headless, and PDF rendering
RUN apt-get update && apt-get install -y --no-install-recommends \
    libgl1 \
    libglib2.0-0 \
    libgomp1 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY pyproject.toml ./
COPY worker_ai ./worker_ai

# Install worker package (override INSTALL_EXTRAS=gpu in GPU deployments)
ARG INSTALL_EXTRAS=cpu
RUN pip install --upgrade pip && pip install ".[${INSTALL_EXTRAS}]"

# Worker ONLY talks to muhasip-api via X-Worker-Token and local vLLM endpoints.
# Never pass PostgreSQL or MinIO credentials to this container.
ENV MUHASIP_API_URL="http://muhasip-api:8080" \
    VLLM_TEXT_BASE_URL="http://vllm-text:8000/v1" \
    VLLM_VISION_BASE_URL="http://vllm-vision:8000/v1" \
    VLLM_TEXT_MODEL="Qwen/Qwen2.5-7B-Instruct-AWQ" \
    VLLM_VISION_MODEL="Qwen/Qwen2.5-VL-7B-Instruct-AWQ" \
    CONFIDENCE_THRESHOLD="0.85" \
    LEASE_SECONDS="300" \
    POLL_INTERVAL_SECONDS="2.0"

CMD ["muhasip-worker-ai"]
