"""Self-hosted OpenAI-compatible vLLM client for Tier 3A (7B text) and Tier 3B (Qwen2.5-VL)."""

from __future__ import annotations

import base64
import json
from decimal import Decimal, InvalidOperation
from typing import Any
from urllib.parse import urlparse

import httpx

from worker_ai.ocr import render_document_to_png_pages
from worker_ai.schemas import ExtractionResult

_FORBIDDEN_CLOUD_HOSTS = (
    "api.openai.com",
    "api.anthropic.com",
    "generativelanguage.googleapis.com",
    "api.mistral.ai",
    "api.cohere.ai",
    "api.groq.com",
    "openrouter.ai",
)


def _ensure_self_hosted_url(url: str) -> str:
    parsed = urlparse(url)
    host = (parsed.hostname or "").lower()
    if not host or any(host == forbidden or host.endswith(f".{forbidden}") for forbidden in _FORBIDDEN_CLOUD_HOSTS):
        raise ValueError(
            f"Refusing non-self-hosted AI endpoint '{url}'. Muhasip worker-ai permits local vLLM endpoints only."
        )
    return url.rstrip("/")


def _parse_json_object(raw_content: str) -> dict[str, Any]:
    text = raw_content.strip()
    if text.startswith("```"):
        lines = text.splitlines()
        if lines and lines[0].startswith("```"):
            lines = lines[1:]
        if lines and lines[-1].strip() == "```":
            lines = lines[:-1]
        text = "\n".join(lines).strip()
    parsed = json.loads(text)
    if not isinstance(parsed, dict):
        raise ValueError("vLLM response JSON must be an object")
    return parsed


def _clamp_confidence(raw: Any, fallback: Decimal) -> Decimal:
    try:
        val = Decimal(str(raw))
    except (InvalidOperation, ValueError):
        return fallback
    if val < Decimal("0"):
        return Decimal("0")
    if val > Decimal("1"):
        return Decimal("1")
    return val


class LocalVllmClient:
    """Talks exclusively to local self-hosted vLLM servers (Tier 3A text + Tier 3B vision)."""

    def __init__(
        self,
        text_base_url: str,
        text_model: str,
        vision_base_url: str,
        vision_model: str,
        api_key: str = "local-vllm",
        timeout_seconds: float = 120.0,
    ) -> None:
        self._text_base_url = _ensure_self_hosted_url(text_base_url)
        self._vision_base_url = _ensure_self_hosted_url(vision_base_url)
        self._text_model = text_model
        self._vision_model = vision_model
        self._headers = {
            "Authorization": f"Bearer {api_key}",
            "Content-Type": "application/json",
        }
        self._http = httpx.Client(timeout=timeout_seconds)

    def close(self) -> None:
        self._http.close()

    def extract_from_ocr_text(
        self,
        ocr_text: str,
        company_nace: str,
        ocr_confidence: Decimal,
    ) -> ExtractionResult:
        """Tier 3A: Extracts structured Turkish accounting fields from PaddleOCR text via 7B vLLM."""
        system_prompt = (
            "Sen bir Türk SMMM (Serbest Muhasebeci Mali Müşavir) belge ayrıştırma asistanısın. "
            "Sadece geçerli JSON döndür. Para tutarlarını ve güven skorunu (0-1 arası) string olarak ver. "
            "Alanlar: vendor_vkn, vendor_name, document_date (YYYY-MM-DD), document_number, "
            "currency, total_net, total_vat, total_payable, confidence, lines "
            "([{description, quantity, net_amount, vat_rate, vat_amount, suggested_tdhp_account}])."
        )
        user_prompt = (
            f"Şirket NACE Kodu: {company_nace}\n"
            f"PaddleOCR Ortalama Güven: {ocr_confidence}\n"
            f"OCR Metni:\n{ocr_text}"
        )

        body = {
            "model": self._text_model,
            "temperature": 0.0,
            "response_format": {"type": "json_object"},
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt},
            ],
        }

        resp = self._http.post(
            f"{self._text_base_url}/chat/completions",
            headers=self._headers,
            json=body,
        )
        resp.raise_for_status()
        content = resp.json()["choices"][0]["message"]["content"]
        parsed = _parse_json_object(content)

        model_conf = _clamp_confidence(parsed.get("confidence"), ocr_confidence)
        effective_conf = min(model_conf, ocr_confidence)
        parsed["tier_used"] = "tier3a_paddle_vllm"
        parsed["confidence"] = str(effective_conf)
        parsed["raw_ocr_text"] = ocr_text
        return ExtractionResult.model_validate(parsed)

    def extract_from_document_image(
        self,
        raw_bytes: bytes,
        filename: str,
        company_nace: str,
        ocr_hint: str = "",
    ) -> ExtractionResult:
        """Tier 3B fallback: Sends rendered document page image(s) to local Qwen2.5-VL endpoint."""
        pages = render_document_to_png_pages(raw_bytes, filename)
        content_parts: list[dict[str, Any]] = [
            {
                "type": "text",
                "text": (
                    "Bu Türk fatura/fiş görselinden muhasebe alanlarını çıkar ve SADECE JSON döndür. "
                    f"Şirket NACE Kodu: {company_nace}. "
                    "Alanlar: vendor_vkn, vendor_name, document_date, document_number, currency, "
                    "total_net, total_vat, total_payable, confidence, lines."
                ),
            }
        ]
        if ocr_hint.strip():
            content_parts.append({"type": "text", "text": f"Düşük güvenli OCR ipucu:\n{ocr_hint}"})

        for page_png in pages[:3]:
            b64 = base64.b64encode(page_png).decode("ascii")
            content_parts.append(
                {
                    "type": "image_url",
                    "image_url": {"url": f"data:image/png;base64,{b64}"},
                }
            )

        body = {
            "model": self._vision_model,
            "temperature": 0.0,
            "messages": [{"role": "user", "content": content_parts}],
        }

        resp = self._http.post(
            f"{self._vision_base_url}/chat/completions",
            headers=self._headers,
            json=body,
        )
        resp.raise_for_status()
        content = resp.json()["choices"][0]["message"]["content"]
        parsed = _parse_json_object(content)

        parsed["tier_used"] = "tier3b_qwen_vl"
        parsed["confidence"] = str(_clamp_confidence(parsed.get("confidence"), Decimal("0.80")))
        if ocr_hint:
            parsed.setdefault("raw_ocr_text", ocr_hint)
        return ExtractionResult.model_validate(parsed)

    def classify_line_items(
        self,
        payload: dict[str, Any],
        company_nace: str,
    ) -> ExtractionResult:
        """Classifies ambiguous UBL-TR invoice lines into Turkish TDHP account codes via 7B vLLM."""
        system_prompt = (
            "Sen bir Türk SMMM hesap planı (TDHP) sınıflandırma uzmanısın. "
            "Verilen fatura satırları için uygun 3 haneli TDHP hesap kodlarını belirle ve SADECE JSON döndür. "
            "Alanlar: confidence, lines ([{description, quantity, net_amount, vat_rate, vat_amount, suggested_tdhp_account}]), notes."
        )
        user_prompt = (
            f"Şirket NACE Kodu: {company_nace}\n"
            f"Sınıflandırılacak Veri:\n{json.dumps(payload, ensure_ascii=False)}"
        )

        body = {
            "model": self._text_model,
            "temperature": 0.0,
            "response_format": {"type": "json_object"},
            "messages": [
                {"role": "system", "content": system_prompt},
                {"role": "user", "content": user_prompt},
            ],
        }

        resp = self._http.post(
            f"{self._text_base_url}/chat/completions",
            headers=self._headers,
            json=body,
        )
        resp.raise_for_status()
        content = resp.json()["choices"][0]["message"]["content"]
        parsed = _parse_json_object(content)
        parsed["tier_used"] = "tier3a_paddle_vllm"
        parsed["confidence"] = str(_clamp_confidence(parsed.get("confidence"), Decimal("0.85")))
        return ExtractionResult.model_validate(parsed)
