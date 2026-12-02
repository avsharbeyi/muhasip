"use client";

import React, { useMemo, useRef, useState } from "react";
import {
  AlertCircle,
  AlertTriangle,
  Check,
  CheckCircle2,
  Download,
  FileSpreadsheet,
  FileUp,
  RotateCcw,
  Sparkles,
  UploadCloud,
} from "lucide-react";
import {
  ApiClientError,
  ApprovalStatus,
  approveVoucher,
  buildSampleFuelUblXml,
  canApproveOrExport,
  CompanyAccount,
  CompanyRecord,
  exportLuca,
  formatKurusTr,
  formatTry,
  JournalEntry,
  PreFlightIssueDto,
  reopenVoucher,
  Role,
  sumTryKurus,
  uploadDocument,
  UploadDocumentResponse,
} from "@/lib/api";

interface VoucherReviewPanelProps {
  token: string;
  role: Role;
  company: CompanyRecord;
  accounts: CompanyAccount[];
  vouchers: JournalEntry[];
  loading: boolean;
  onOpenLucaModal: () => void;
  onDataChanged: () => Promise<void>;
}

type StatusFilter = "ALL" | ApprovalStatus;

export default function VoucherReviewPanel({
  token,
  role,
  company,
  accounts,
  vouchers,
  loading,
  onOpenLucaModal,
  onDataChanged,
}: VoucherReviewPanelProps) {
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [filter, setFilter] = useState<StatusFilter>("ALL");
  const [busyAction, setBusyAction] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [preFlightIssues, setPreFlightIssues] = useState<PreFlightIssueDto[]>(
    []
  );
  const [uploadResult, setUploadResult] =
    useState<UploadDocumentResponse | null>(null);
  const [exportNotice, setExportNotice] = useState<string | null>(null);

  const canApprove = canApproveOrExport(role);
  const canUpload = role !== "ClientReadOnly";

  const counts = useMemo(() => {
    let draft = 0;
    let approved = 0;
    let exported = 0;
    for (const v of vouchers) {
      if (v.approval_status === "Draft") draft += 1;
      else if (v.approval_status === "Approved") approved += 1;
      else if (v.approval_status === "Exported") exported += 1;
    }
    return { all: vouchers.length, draft, approved, exported };
  }, [vouchers]);

  const filteredVouchers = useMemo(() => {
    const list =
      filter === "ALL"
        ? vouchers
        : vouchers.filter((v) => v.approval_status === filter);
    return [...list].reverse();
  }, [vouchers, filter]);

  async function handleFileUpload(files: FileList | null) {
    if (!files || files.length === 0) return;
    setError(null);
    setPreFlightIssues([]);
    setExportNotice(null);
    setUploadResult(null);
    setBusyAction("upload");

    try {
      const file = files[0];
      const buffer = await file.arrayBuffer();
      const res = await uploadDocument(token, company.id, file.name, buffer);
      setUploadResult(res);
      await onDataChanged();
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Evrak yüklenirken hata oluştu."
      );
    } finally {
      setBusyAction(null);
      if (fileInputRef.current) fileInputRef.current.value = "";
    }
  }

  async function handleUploadSampleFuelXml() {
    const taxId = company.profile.vkn ?? company.profile.tckn;
    if (!taxId) {
      setError("Mükellefin VKN/TCKN bilgisi eksik.");
      return;
    }

    setError(null);
    setPreFlightIssues([]);
    setExportNotice(null);
    setUploadResult(null);
    setBusyAction("sample-xml");

    try {
      const { filename, xml } = buildSampleFuelUblXml(taxId, company.title);
      const res = await uploadDocument(token, company.id, filename, xml);
      setUploadResult(res);
      await onDataChanged();
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Örnek UBL-TR faturası yüklenirken hata oluştu."
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function handleApprove(voucherId: string) {
    setError(null);
    setPreFlightIssues([]);
    setExportNotice(null);
    setBusyAction(`approve:${voucherId}`);
    try {
      await approveVoucher(token, company.id, voucherId);
      await onDataChanged();
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : "Onay işlemi başarısız."
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function handleReopen(voucherId: string) {
    setError(null);
    setPreFlightIssues([]);
    setExportNotice(null);
    setBusyAction(`reopen:${voucherId}`);
    try {
      await reopenVoucher(token, company.id, voucherId);
      await onDataChanged();
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Taslağa geri alma başarısız."
      );
    } finally {
      setBusyAction(null);
    }
  }

  async function handleExport(format: "xlsx" | "csv") {
    setError(null);
    setPreFlightIssues([]);
    setExportNotice(null);
    setBusyAction(`export:${format}`);

    try {
      const { blob, filename } = await exportLuca(token, company.id, format);
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = filename;
      document.body.appendChild(a);
      a.click();
      a.remove();
      URL.revokeObjectURL(url);
      setExportNotice(`Luca aktarım dosyası indirildi: ${filename}`);
      await onDataChanged();
    } catch (err) {
      if (err instanceof ApiClientError) {
        if (err.status === 409) {
          setError(
            "Aktarılacak yeni veya güncellenmiş onaylı fiş bulunmuyor."
          );
        } else {
          setError(err.message);
        }
        if (err.issues && err.issues.length > 0) {
          setPreFlightIssues(err.issues);
        }
      } else {
        setError("Luca dışa aktarımı sırasında hata oluştu.");
      }
    } finally {
      setBusyAction(null);
    }
  }

  return (
    <div className="space-y-5">
      {/* Company Executive Header */}
      <div className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-5">
        <div className="flex flex-col lg:flex-row lg:items-center lg:justify-between gap-4">
          <div>
            <div className="flex flex-wrap items-center gap-2.5">
              <h2 className="text-xl font-semibold text-[#0F1E36] tracking-tight">
                {company.title}
              </h2>
              <span className="inline-flex items-center rounded-md bg-slate-100 border border-slate-200 px-2 py-0.5 font-mono text-xs text-slate-700">
                {company.profile.vkn
                  ? `VKN: ${company.profile.vkn}`
                  : `TCKN: ${company.profile.tckn}`}
              </span>
              <span className="inline-flex items-center rounded-md bg-teal-50 border border-teal-200 px-2 py-0.5 font-mono text-xs text-[#0F766E]">
                NACE: {company.profile.primary_nace}
              </span>
              {company.profile.is_edefter_subject && (
                <span className="inline-flex items-center rounded-md bg-navy-50 border border-navy-200 px-2 py-0.5 text-xs font-medium text-[#0F1E36]">
                  e-Defter
                </span>
              )}
            </div>
            <div className="mt-1.5 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-slate-500">
              <span>Vergi Dairesi: {company.tax_office}</span>
              <span>
                Defter:{" "}
                {company.profile.book_type === "Bilanco"
                  ? "Bilanço"
                  : company.profile.book_type === "Isletme"
                    ? "İşletme"
                    : "Serbest Meslek"}
              </span>
              <span>
                Filo:{" "}
                {company.profile.fleet_type === "PassengerOnly"
                  ? "Binek Araç (%70/%30)"
                  : company.profile.fleet_type === "CommercialOnly"
                    ? "Ticari Filo"
                    : company.profile.fleet_type === "Mixed"
                      ? "Karma Filo"
                      : "Araç Yok"}
              </span>
              <span>
                Luca Hesap Planı:{" "}
                <strong
                  className={
                    accounts.length > 0 ? "text-[#0F766E]" : "text-amber-600"
                  }
                >
                  {accounts.length} hesap
                </strong>
              </span>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={onOpenLucaModal}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white hover:bg-slate-50 px-3.5 py-2 text-xs font-semibold text-[#0F1E36] transition-colors"
            >
              <FileSpreadsheet className="h-4 w-4 text-[#0D9488]" />
              Luca Hesap Planı ({accounts.length})
            </button>

            <button
              type="button"
              disabled={!canApprove || busyAction !== null}
              onClick={() => handleExport("xlsx")}
              className="inline-flex items-center gap-1.5 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-4 py-2 text-xs font-semibold text-white transition-colors shadow-sm"
            >
              <Download className="h-4 w-4" />
              {busyAction === "export:xlsx"
                ? "Hazırlanıyor..."
                : "Luca Excel İndir"}
            </button>

            <button
              type="button"
              disabled={!canApprove || busyAction !== null}
              onClick={() => handleExport("csv")}
              className="inline-flex items-center gap-1.5 rounded-xl bg-[#0F1E36] hover:bg-[#142645] disabled:opacity-50 px-3.5 py-2 text-xs font-semibold text-white transition-colors"
            >
              <Download className="h-4 w-4" />
              {busyAction === "export:csv" ? "Hazırlanıyor..." : "Luca CSV"}
            </button>
          </div>
        </div>
      </div>

      {/* Document Upload Bar */}
      <div className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-5">
        <div className="flex flex-col md:flex-row md:items-center md:justify-between gap-4">
          <div className="flex items-start gap-3">
            <div className="h-10 w-10 rounded-xl bg-teal-50 border border-teal-200/80 flex items-center justify-center shrink-0">
              <UploadCloud className="h-5 w-5 text-[#0D9488]" />
            </div>
            <div>
              <h3 className="text-sm font-semibold text-[#0F1E36]">
                Evrak Yükle (XML/ZIP/PDF)
              </h3>
              <p className="text-xs text-slate-500 mt-0.5">
                UBL-TR e-Fatura XML ve ZIP paketleri anında TDHP fişine
                dönüşür; PDF/JPG evraklar OCR iş kuyruğuna alınır.
              </p>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2.5">
            <input
              ref={fileInputRef}
              type="file"
              accept=".xml,.zip,.pdf,.jpg,.jpeg,.png"
              onChange={(e) => handleFileUpload(e.target.files)}
              className="hidden"
            />
            <button
              type="button"
              disabled={!canUpload || busyAction !== null}
              onClick={() => fileInputRef.current?.click()}
              className="inline-flex items-center gap-2 rounded-xl border border-slate-300 bg-white hover:bg-slate-50 disabled:opacity-50 px-4 py-2 text-xs font-semibold text-[#0F1E36] transition-colors"
            >
              <FileUp className="h-4 w-4 text-slate-600" />
              {busyAction === "upload" ? "Yükleniyor..." : "Dosya Seç"}
            </button>

            <button
              type="button"
              disabled={!canUpload || busyAction !== null}
              onClick={handleUploadSampleFuelXml}
              className="inline-flex items-center gap-2 rounded-xl bg-teal-50 hover:bg-teal-100 border border-teal-200 disabled:opacity-50 px-4 py-2 text-xs font-semibold text-[#0F766E] transition-colors"
            >
              <Sparkles className="h-4 w-4" />
              {busyAction === "sample-xml"
                ? "İşleniyor..."
                : "Örnek Akaryakıt e-Faturası Yükle (XML)"}
            </button>
          </div>
        </div>

        {/* Feedback Banners */}
        {uploadResult && (
          <div className="mt-4 rounded-xl bg-teal-50 border border-teal-200 px-4 py-3 text-xs text-[#0F766E] flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <CheckCircle2 className="h-4 w-4 text-[#0D9488] shrink-0" />
              <span>
                <strong>{uploadResult.documents_created}</strong> evrak işlendi,{" "}
                <strong>{uploadResult.vouchers_created}</strong> TDHP fişi
                oluşturuldu, <strong>{uploadResult.jobs_queued}</strong> iş AI/OCR
                kuyruğuna alındı.
              </span>
            </div>
            {uploadResult.warnings.length > 0 && (
              <div className="w-full mt-1 text-amber-800">
                Uyarılar: {uploadResult.warnings.join(" | ")}
              </div>
            )}
          </div>
        )}

        {exportNotice && (
          <div className="mt-4 rounded-xl bg-emerald-50 border border-emerald-200 px-4 py-3 text-xs text-emerald-800 flex items-center gap-2">
            <CheckCircle2 className="h-4 w-4 text-emerald-600 shrink-0" />
            <span>{exportNotice}</span>
          </div>
        )}

        {error && (
          <div className="mt-4 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-xs text-red-800 space-y-2">
            <div className="flex items-start gap-2">
              <AlertCircle className="h-4 w-4 text-red-600 shrink-0 mt-0.5" />
              <span className="font-medium">{error}</span>
            </div>
            {preFlightIssues.length > 0 && (
              <div className="pl-6 space-y-1.5 pt-1 border-t border-red-200/80">
                <div className="font-semibold text-red-900">
                  Pre-Flight Doğrulama Bulguları ({preFlightIssues.length}):
                </div>
                {preFlightIssues.map((issue, idx) => (
                  <div
                    key={`${issue.entry_id}-${idx}`}
                    className="flex items-start gap-2 text-[11px]"
                  >
                    <AlertTriangle className="h-3.5 w-3.5 text-red-600 shrink-0 mt-0.5" />
                    <span>
                      <code className="font-mono font-semibold">
                        [{issue.code}]
                      </code>{" "}
                      {issue.message}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}
      </div>

      {/* SMMM Approval Queue Header & Filter Tabs */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
        <div>
          <h3 className="text-base font-semibold text-[#0F1E36] tracking-tight">
            SMMM Onay Kuyruğu
          </h3>
          <p className="text-xs text-slate-500">
            VUK md. 215 uyumlu TL Borç/Alacak ve 950/951 Nazım Hesap önizlemesi
          </p>
        </div>

        <div className="inline-flex items-center rounded-xl bg-white border border-slate-200 p-1 shadow-sm">
          {(
            [
              ["ALL", `Tümü (${counts.all})`],
              ["Draft", `Taslak (${counts.draft})`],
              ["Approved", `Onaylandı (${counts.approved})`],
              ["Exported", `Aktarıldı (${counts.exported})`],
            ] as const
          ).map(([key, label]) => (
            <button
              key={key}
              type="button"
              onClick={() => setFilter(key)}
              className={`px-3 py-1.5 rounded-lg text-xs font-medium transition-colors ${
                filter === key
                  ? "bg-[#0F1E36] text-white"
                  : "text-slate-600 hover:text-[#0F1E36]"
              }`}
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      {/* Voucher Cards */}
      {loading ? (
        <div className="bg-white rounded-2xl border border-slate-200 p-10 text-center text-sm text-slate-500">
          Fişler yükleniyor...
        </div>
      ) : filteredVouchers.length === 0 ? (
        <div className="bg-white rounded-2xl border border-dashed border-slate-300 p-10 text-center">
          <p className="text-sm font-medium text-[#0F1E36]">
            Bu görünümde henüz muhasebe fişi bulunmuyor.
          </p>
          <p className="mt-1 text-xs text-slate-500">
            Yukarıdaki &ldquo;Örnek Akaryakıt e-Faturası Yükle (XML)&rdquo;
            butonuyla 1 tıkla %70/%30 KKEG ve 950/951 nazım fişi üretebilirsiniz.
          </p>
        </div>
      ) : (
        <div className="space-y-4">
          {filteredVouchers.map((voucher) => {
            const realLines = voucher.lines.filter((l) => !l.is_memo_account);
            const memoLines = voucher.lines.filter((l) => l.is_memo_account);
            const realDebit = sumTryKurus(realLines.map((l) => l.debit_try));
            const realCredit = sumTryKurus(realLines.map((l) => l.credit_try));
            const memoDebit = sumTryKurus(memoLines.map((l) => l.debit_try));
            const memoCredit = sumTryKurus(memoLines.map((l) => l.credit_try));
            const isBalanced =
              realDebit === realCredit &&
              realDebit > 0n &&
              memoDebit === memoCredit;

            return (
              <div
                key={voucher.id}
                className="bg-white rounded-2xl border border-slate-200/90 shadow-sm overflow-hidden"
              >
                {/* Voucher Header */}
                <div className="px-5 py-3.5 bg-slate-50/80 border-b border-slate-200 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
                  <div className="space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <StatusBadge status={voucher.approval_status} />
                      <span className="font-mono text-xs text-slate-500">
                        v{voucher.entry_version}
                      </span>
                      <span className="text-sm font-semibold text-[#0F1E36]">
                        {voucher.description}
                      </span>
                    </div>
                    <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-slate-500">
                      <span>
                        Belge Tarihi:{" "}
                        <strong className="font-mono text-slate-700">
                          {voucher.document_date}
                        </strong>
                      </span>
                      <span>
                        Kayıt Tarihi:{" "}
                        <strong className="font-mono text-slate-700">
                          {voucher.posting_date}
                        </strong>
                      </span>
                      <span className="font-mono text-[11px] text-slate-400">
                        #{voucher.id.slice(0, 8)}
                      </span>
                    </div>
                  </div>

                  <div className="flex items-center gap-2">
                    {voucher.approval_status === "Draft" && (
                      <button
                        type="button"
                        disabled={!canApprove || busyAction !== null}
                        onClick={() => handleApprove(voucher.id)}
                        className="inline-flex items-center gap-1.5 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-3.5 py-1.5 text-xs font-semibold text-white transition-colors"
                      >
                        <Check className="h-3.5 w-3.5" />
                        {busyAction === `approve:${voucher.id}`
                          ? "Onaylanıyor..."
                          : "Onayla"}
                      </button>
                    )}

                    {(voucher.approval_status === "Approved" ||
                      voucher.approval_status === "Exported") && (
                      <button
                        type="button"
                        disabled={!canApprove || busyAction !== null}
                        onClick={() => handleReopen(voucher.id)}
                        className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white hover:bg-slate-50 disabled:opacity-50 px-3.5 py-1.5 text-xs font-semibold text-slate-700 transition-colors"
                      >
                        <RotateCcw className="h-3.5 w-3.5" />
                        {busyAction === `reopen:${voucher.id}`
                          ? "Açılıyor..."
                          : "Taslağa Geri Al"}
                      </button>
                    )}
                  </div>
                </div>

                {/* Journal Lines Table */}
                <div className="overflow-x-auto">
                  <table className="w-full text-left border-collapse">
                    <thead>
                      <tr className="border-b border-slate-200 bg-white text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                        <th className="py-2.5 pl-5 pr-3 w-32">Hesap Kodu</th>
                        <th className="py-2.5 px-3">Açıklama</th>
                        <th className="py-2.5 px-3 w-32">Tür</th>
                        <th className="py-2.5 px-3 text-right w-36">
                          Borç (TL)
                        </th>
                        <th className="py-2.5 pl-3 pr-5 text-right w-36">
                          Alacak (TL)
                        </th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100 text-xs">
                      {voucher.lines.map((line, idx) => {
                        const isDebit = line.debit_try !== "0" && line.debit_try !== "0.00";
                        const isCredit = line.credit_try !== "0" && line.credit_try !== "0.00";
                        return (
                          <tr
                            key={`${voucher.id}-line-${idx}`}
                            className={
                              line.is_memo_account
                                ? "bg-teal-50/40"
                                : "hover:bg-slate-50/70"
                            }
                          >
                            <td className="py-2.5 pl-5 pr-3 font-mono font-semibold text-[#0F1E36]">
                              {line.account_code}
                            </td>
                            <td className="py-2.5 px-3 text-slate-700">
                              {line.description}
                            </td>
                            <td className="py-2.5 px-3">
                              {line.is_memo_account ? (
                                <span className="inline-flex items-center rounded-md bg-teal-100/80 border border-teal-200 px-2 py-0.5 text-[11px] font-medium text-[#0F766E]">
                                  Nazım (950/951)
                                </span>
                              ) : (
                                <span className="inline-flex items-center rounded-md bg-slate-100 px-2 py-0.5 text-[11px] font-medium text-slate-600">
                                  TDHP Gerçek
                                </span>
                              )}
                            </td>
                            <td className="py-2.5 px-3 text-right font-mono tabular-nums font-medium text-[#0F1E36]">
                              {isDebit ? formatTry(line.debit_try) : "—"}
                            </td>
                            <td className="py-2.5 pl-3 pr-5 text-right font-mono tabular-nums font-medium text-[#0F1E36]">
                              {isCredit ? formatTry(line.credit_try) : "—"}
                            </td>
                          </tr>
                        );
                      })}
                    </tbody>
                    <tfoot className="border-t-2 border-slate-200 bg-slate-50/70 text-xs">
                      <tr>
                        <td
                          colSpan={3}
                          className="py-2.5 pl-5 pr-3 font-semibold text-[#0F1E36]"
                        >
                          <div className="flex items-center gap-2">
                            <span>Gerçek Fiş Toplamı</span>
                            {isBalanced && (
                              <span className="inline-flex items-center gap-1 rounded-full bg-emerald-50 border border-emerald-200 px-2 py-0.5 text-[11px] font-medium text-emerald-700">
                                <CheckCircle2 className="h-3 w-3" />
                                Denk (Borç = Alacak)
                              </span>
                            )}
                          </div>
                        </td>
                        <td className="py-2.5 px-3 text-right font-mono tabular-nums font-semibold text-[#0F1E36]">
                          {formatKurusTr(realDebit)}
                        </td>
                        <td className="py-2.5 pl-3 pr-5 text-right font-mono tabular-nums font-semibold text-[#0F1E36]">
                          {formatKurusTr(realCredit)}
                        </td>
                      </tr>
                      {memoLines.length > 0 && (
                        <tr className="border-t border-slate-200/80 bg-teal-50/40">
                          <td
                            colSpan={3}
                            className="py-2 pl-5 pr-3 font-semibold text-[#0F766E]"
                          >
                            Nazım (950/951) Toplamı
                          </td>
                          <td className="py-2 px-3 text-right font-mono tabular-nums font-semibold text-[#0F766E]">
                            {formatKurusTr(memoDebit)}
                          </td>
                          <td className="py-2 pl-3 pr-5 text-right font-mono tabular-nums font-semibold text-[#0F766E]">
                            {formatKurusTr(memoCredit)}
                          </td>
                        </tr>
                      )}
                    </tfoot>
                  </table>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}

function StatusBadge({ status }: { status: ApprovalStatus }) {
  if (status === "Draft") {
    return (
      <span className="inline-flex items-center rounded-full bg-amber-50 border border-amber-200 px-2.5 py-0.5 text-[11px] font-semibold text-amber-800">
        Taslak
      </span>
    );
  }
  if (status === "Approved") {
    return (
      <span className="inline-flex items-center rounded-full bg-teal-50 border border-teal-200 px-2.5 py-0.5 text-[11px] font-semibold text-[#0F766E]">
        Onaylandı
      </span>
    );
  }
  return (
    <span className="inline-flex items-center rounded-full bg-navy-50 border border-navy-200 px-2.5 py-0.5 text-[11px] font-semibold text-[#0F1E36]">
      Luca&apos;ya Aktarıldı
    </span>
  );
}
