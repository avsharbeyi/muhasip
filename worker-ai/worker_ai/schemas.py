"""Pydantic contracts for the Muhasip internal job-lease API and AI extraction results."""

from __future__ import annotations

from decimal import Decimal
from typing import Any, Literal

from pydantic import BaseModel, ConfigDict, Field, field_serializer


JobType = Literal["ocr_extract", "classify_items"]
AiTier = Literal["tier3a_paddle_vllm", "tier3b_qwen_vl"]


class LeaseJobRequest(BaseModel):
    worker_id: str = Field(min_length=1)
    lease_seconds: int = Field(default=300, ge=1, le=3600)


class LeasedJob(BaseModel):
    job_id: str
    lease_token: str
    job_type: JobType
    company_nace: str = ""
    payload: dict[str, Any] = Field(default_factory=dict)
    download_path: str


class ExtractedLineItem(BaseModel):
    model_config = ConfigDict(extra="allow")

    description: str
    quantity: Decimal = Decimal("1")
    net_amount: Decimal = Decimal("0.00")
    vat_rate: Decimal = Decimal("0.20")
    vat_amount: Decimal = Decimal("0.00")
    suggested_tdhp_account: str | None = None

    @field_serializer("quantity", "net_amount", "vat_rate", "vat_amount")
    def _serialize_decimal(self, value: Decimal) -> str:
        return str(value)


class ExtractionResult(BaseModel):
    model_config = ConfigDict(extra="allow")

    tier_used: AiTier
    confidence: Decimal = Field(ge=Decimal("0"), le=Decimal("1"))
    vendor_vkn: str | None = None
    vendor_name: str | None = None
    document_date: str | None = None
    document_number: str | None = None
    currency: str = "TRY"
    total_net: Decimal | None = None
    total_vat: Decimal | None = None
    total_payable: Decimal | None = None
    lines: list[ExtractedLineItem] = Field(default_factory=list)
    raw_ocr_text: str | None = None
    notes: str | None = None

    @field_serializer("confidence", "total_net", "total_vat", "total_payable")
    def _serialize_decimal(self, value: Decimal | None) -> str | None:
        return None if value is None else str(value)


class CompleteJobRequest(BaseModel):
    lease_token: str
    confidence: Decimal = Field(ge=Decimal("0"), le=Decimal("1"))
    result: dict[str, Any]

    @field_serializer("confidence")
    def _serialize_confidence(self, value: Decimal) -> str:
        return str(value)
