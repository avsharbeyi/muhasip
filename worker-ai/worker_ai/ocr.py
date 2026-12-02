"""Tier 3A local OCR engine backed by PaddleOCR (Turkish/Latin support, zero cloud calls)."""

from __future__ import annotations

import io
from dataclasses import dataclass
from decimal import Decimal, ROUND_HALF_UP
from typing import Any


@dataclass(frozen=True)
class OcrOutput:
    text: str
    mean_confidence: Decimal
    line_count: int
    page_count: int


def render_document_to_png_pages(raw_bytes: bytes, filename: str) -> list[bytes]:
    """Converts a PDF or image byte payload into PNG page byte buffers."""
    lower = filename.lower()
    if lower.endswith(".pdf") or raw_bytes.startswith(b"%PDF"):
        import pypdfium2 as pdfium  # type: ignore[import-untyped]

        pdf = pdfium.PdfDocument(raw_bytes)
        pages: list[bytes] = []
        for idx in range(len(pdf)):
            page = pdf[idx]
            bitmap = page.render(scale=2.0)
            pil_image = bitmap.to_pil()
            buf = io.BytesIO()
            pil_image.save(buf, format="PNG")
            pages.append(buf.getvalue())
        return pages

    # Already an image (PNG, JPEG, WEBP, TIFF, etc.)
    from PIL import Image

    with Image.open(io.BytesIO(raw_bytes)) as img:
        buf = io.BytesIO()
        img.convert("RGB").save(buf, format="PNG")
        return [buf.getvalue()]


class PaddleOcrEngine:
    """Lazy-initialized self-hosted PaddleOCR wrapper for Turkish receipts and invoices."""

    def __init__(self, lang: str = "tr", use_gpu: bool = False) -> None:
        self._lang = lang
        self._use_gpu = use_gpu
        self._ocr: Any | None = None

    def _get_engine(self) -> Any:
        if self._ocr is None:
            from paddleocr import PaddleOCR  # type: ignore[import-untyped]

            self._ocr = PaddleOCR(
                use_angle_cls=True,
                lang=self._lang,
                use_gpu=self._use_gpu,
                show_log=False,
            )
        return self._ocr

    def extract(self, raw_bytes: bytes, filename: str) -> OcrOutput:
        """Runs PaddleOCR over all rendered pages and computes an exact Decimal mean confidence."""
        import numpy as np  # type: ignore[import-untyped]
        from PIL import Image

        pages = render_document_to_png_pages(raw_bytes, filename)
        engine = self._get_engine()

        lines: list[str] = []
        confidences: list[Decimal] = []

        for page_bytes in pages:
            with Image.open(io.BytesIO(page_bytes)) as img:
                rgb_array = np.array(img.convert("RGB"))

            result = engine.ocr(rgb_array, cls=True)
            if not result:
                continue

            for block in result:
                if not block:
                    continue
                for entry in block:
                    if len(entry) < 2:
                        continue
                    text_part, score = entry[1]
                    cleaned = str(text_part).strip()
                    if cleaned:
                        lines.append(cleaned)
                        confidences.append(Decimal(str(score)))

        if not confidences:
            return OcrOutput(
                text="",
                mean_confidence=Decimal("0.00"),
                line_count=0,
                page_count=len(pages),
            )

        mean_conf = (sum(confidences, Decimal("0")) / Decimal(len(confidences))).quantize(
            Decimal("0.0001"), rounding=ROUND_HALF_UP
        )
        return OcrOutput(
            text="\n".join(lines),
            mean_confidence=mean_conf,
            line_count=len(lines),
            page_count=len(pages),
        )
