"use client";

import React, { useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  FileSpreadsheet,
  FileText,
  Sparkles,
  Upload,
  X,
} from "lucide-react";
import {
  ApiClientError,
  BookType,
  CompanyRecord,
  createCompanyFromVergiLevhasi,
  FleetType,
  importLucaAccounts,
  KkegExpensePolicy,
  SAMPLE_LUCA_CSV,
  SAMPLE_VERGI_LEVHASI,
} from "@/lib/api";

interface CompanyModalProps {
  token: string;
  initialTab?: "vergi" | "luca";
  targetCompany?: CompanyRecord | null;
  onClose: () => void;
  onCompanyCreated: (company: CompanyRecord) => void;
  onLucaImported: (companyId: string, count: number) => void;
}

export default function CompanyModal({
  token,
  initialTab = "vergi",
  targetCompany = null,
  onClose,
  onCompanyCreated,
  onLucaImported,
}: CompanyModalProps) {
  const [activeTab, setActiveTab] = useState<"vergi" | "luca">(initialTab);
  const [createdCompany, setCreatedCompany] = useState<CompanyRecord | null>(
    targetCompany
  );

  // Vergi Levhası state
  const [vergiText, setVergiText] = useState("");
  const [bookType, setBookType] = useState<BookType>("Bilanco");
  const [fleetType, setFleetType] = useState<FleetType>("PassengerOnly");
  const [kkegPolicy, setKkegPolicy] =
    useState<KkegExpensePolicy>("SubAccount770");
  const [isEdefter, setIsEdefter] = useState(false);

  // Luca CSV state
  const [lucaCsv, setLucaCsv] = useState("");

  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [successMsg, setSuccessMsg] = useState<string | null>(null);

  const effectiveCompany = createdCompany ?? targetCompany;

  async function handleCreateCompany(e: React.FormEvent) {
    e.preventDefault();
    if (!vergiText.trim()) {
      setError("Lütfen GİB Vergi Levhası metnini yapıştırın veya örnek doldurun.");
      return;
    }

    setError(null);
    setSuccessMsg(null);
    setSubmitting(true);

    try {
      const company = await createCompanyFromVergiLevhasi(token, {
        text: vergiText,
        book_type: bookType,
        fleet_type: fleetType,
        kkeg_policy: kkegPolicy,
        is_edefter_subject: isEdefter,
      });
      setCreatedCompany(company);
      onCompanyCreated(company);
      setSuccessMsg(
        `${company.title} (${company.profile.vkn ?? company.profile.tckn}) oluşturuldu. Şimdi Luca Hesap Planı yükleyebilirsiniz.`
      );
      setActiveTab("luca");
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Mükellef oluşturulurken hata oluştu."
      );
    } finally {
      setSubmitting(false);
    }
  }

  async function handleImportLuca(e: React.FormEvent) {
    e.preventDefault();
    if (!effectiveCompany) {
      setError("Önce bir mükellef seçin veya Vergi Levhası ile açın.");
      return;
    }
    if (!lucaCsv.trim()) {
      setError("Lütfen Luca Hesap Planı CSV içeriğini girin veya dosya seçin.");
      return;
    }

    setError(null);
    setSuccessMsg(null);
    setSubmitting(true);

    try {
      const res = await importLucaAccounts(token, effectiveCompany.id, lucaCsv);
      onLucaImported(effectiveCompany.id, res.imported_count);
      setSuccessMsg(
        `${res.imported_count} adet Luca hesap kodu başarıyla içe aktarıldı.`
      );
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Luca CSV içe aktarılırken hata oluştu."
      );
    } finally {
      setSubmitting(false);
    }
  }

  function handleCsvFileChange(e: React.ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") {
        setLucaCsv(reader.result);
      }
    };
    reader.readAsText(file, "utf-8");
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-[#0F1E36]/60 backdrop-blur-[2px] p-4">
      <div className="w-full max-w-2xl bg-white rounded-2xl border border-slate-200 shadow-2xl overflow-hidden">
        {/* Header */}
        <div className="bg-[#0F1E36] text-white px-6 py-4 flex items-center justify-between">
          <div>
            <h3 className="text-base font-semibold tracking-tight">
              Mükellef Kurulumu &amp; Luca Hesap Planı
            </h3>
            <p className="text-xs text-slate-300 mt-0.5">
              Vergi Levhası ile deterministik firma açılışı ve TDHP hesap planı
              eşleştirme
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-300 hover:text-white hover:bg-white/10 transition-colors"
            aria-label="Kapat"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        {/* Tabs */}
        <div className="flex border-b border-slate-200 bg-slate-50 px-6">
          <button
            type="button"
            onClick={() => {
              setActiveTab("vergi");
              setError(null);
            }}
            className={`inline-flex items-center gap-2 px-4 py-3 text-sm font-medium border-b-2 transition-colors ${
              activeTab === "vergi"
                ? "border-[#0D9488] text-[#0F1E36]"
                : "border-transparent text-slate-500 hover:text-slate-700"
            }`}
          >
            <FileText className="h-4 w-4" />
            1. Vergi Levhası
          </button>
          <button
            type="button"
            onClick={() => {
              setActiveTab("luca");
              setError(null);
            }}
            className={`inline-flex items-center gap-2 px-4 py-3 text-sm font-medium border-b-2 transition-colors ${
              activeTab === "luca"
                ? "border-[#0D9488] text-[#0F1E36]"
                : "border-transparent text-slate-500 hover:text-slate-700"
            }`}
          >
            <FileSpreadsheet className="h-4 w-4" />
            2. Luca Hesap Planı (CSV)
          </button>
        </div>

        <div className="p-6 max-h-[75vh] overflow-y-auto">
          {error && (
            <div className="mb-4 flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{error}</span>
            </div>
          )}

          {successMsg && (
            <div className="mb-4 flex items-start gap-2.5 rounded-xl bg-teal-50 border border-teal-200 px-4 py-3 text-sm text-[#0F766E]">
              <CheckCircle2 className="h-4 w-4 shrink-0 mt-0.5 text-[#0D9488]" />
              <span>{successMsg}</span>
            </div>
          )}

          {activeTab === "vergi" ? (
            <form onSubmit={handleCreateCompany} className="space-y-4">
              <div className="flex items-center justify-between">
                <label className="text-xs font-semibold uppercase tracking-wider text-slate-600">
                  GİB Vergi Levhası Metni
                </label>
                <button
                  type="button"
                  onClick={() => setVergiText(SAMPLE_VERGI_LEVHASI)}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-teal-50 hover:bg-teal-100 border border-teal-200 px-3 py-1.5 text-xs font-medium text-[#0F766E] transition-colors"
                >
                  <Sparkles className="h-3.5 w-3.5" />
                  Örnek Vergi Levhası Doldur
                </button>
              </div>

              <textarea
                rows={6}
                value={vergiText}
                onChange={(e) => setVergiText(e.target.value)}
                placeholder="VERGİ LEVHASI&#10;VERGİ DAİRESİ: ...&#10;VERGİ KİMLİK NO: ...&#10;TİCARET UNVANI: ...&#10;ANA FAALİYET KODU VE ADI: 62.01.01 ..."
                className="w-full rounded-xl border border-slate-300 bg-slate-50/50 p-3.5 font-mono text-xs text-[#0F1E36] focus:bg-white focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
              />

              <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                <div>
                  <label className="block text-xs font-semibold text-slate-600 mb-1">
                    Defter Türü
                  </label>
                  <select
                    value={bookType}
                    onChange={(e) => setBookType(e.target.value as BookType)}
                    className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="Bilanco">Bilanço (TDHP)</option>
                    <option value="Isletme">İşletme Defteri</option>
                    <option value="SerbestMeslek">Serbest Meslek</option>
                  </select>
                </div>

                <div>
                  <label className="block text-xs font-semibold text-slate-600 mb-1">
                    Araç Filosu (KKEG)
                  </label>
                  <select
                    value={fleetType}
                    onChange={(e) => setFleetType(e.target.value as FleetType)}
                    className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="PassengerOnly">
                      Binek Araç (%70/%30 KKEG)
                    </option>
                    <option value="None">Araç Yok</option>
                    <option value="CommercialOnly">Ticari Araç (%100)</option>
                    <option value="Mixed">Karma Filo</option>
                  </select>
                </div>

                <div>
                  <label className="block text-xs font-semibold text-slate-600 mb-1">
                    KKEG Hesap Politikası
                  </label>
                  <select
                    value={kkegPolicy}
                    onChange={(e) =>
                      setKkegPolicy(e.target.value as KkegExpensePolicy)
                    }
                    className="w-full rounded-lg border border-slate-300 bg-white px-3 py-2 text-sm text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="SubAccount770">770.99 Alt Hesap</option>
                    <option value="SubAccount689">689 Alt Hesap</option>
                  </select>
                </div>
              </div>

              <label className="flex items-center gap-2.5 text-sm text-slate-700 cursor-pointer pt-1">
                <input
                  type="checkbox"
                  checked={isEdefter}
                  onChange={(e) => setIsEdefter(e.target.checked)}
                  className="h-4 w-4 rounded border-slate-300 text-[#0D9488] focus:ring-[#0D9488]"
                />
                <span>
                  e-Defter Mükellefi (Pre-Flight belge/tarih zorunlu kontrolü)
                </span>
              </label>

              <div className="pt-3 flex items-center justify-end gap-2.5 border-t border-slate-100">
                <button
                  type="button"
                  onClick={onClose}
                  className="rounded-xl border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-50"
                >
                  Vazgeç
                </button>
                <button
                  type="submit"
                  disabled={submitting}
                  className="rounded-xl bg-[#0F1E36] hover:bg-[#142645] disabled:opacity-60 px-5 py-2.5 text-sm font-medium text-white transition-colors"
                >
                  {submitting
                    ? "Oluşturuluyor..."
                    : "Vergi Levhasından Mükellef Aç"}
                </button>
              </div>
            </form>
          ) : (
            <form onSubmit={handleImportLuca} className="space-y-4">
              {effectiveCompany ? (
                <div className="rounded-xl bg-slate-50 border border-slate-200 px-4 py-3 flex items-center justify-between">
                  <div>
                    <div className="text-xs text-slate-500">Seçili Mükellef</div>
                    <div className="text-sm font-semibold text-[#0F1E36]">
                      {effectiveCompany.title}
                    </div>
                  </div>
                  <span className="font-mono text-xs bg-white border border-slate-200 px-2.5 py-1 rounded-md text-slate-700">
                    VKN/TCKN:{" "}
                    {effectiveCompany.profile.vkn ??
                      effectiveCompany.profile.tckn}
                  </span>
                </div>
              ) : (
                <div className="rounded-xl bg-amber-50 border border-amber-200 px-4 py-3 text-sm text-amber-800">
                  Luca Hesap Planı yüklemek için önce 1. sekmeden bir mükellef
                  oluşturun.
                </div>
              )}

              <div className="flex flex-wrap items-center justify-between gap-2">
                <label className="text-xs font-semibold uppercase tracking-wider text-slate-600">
                  Luca Hesap Planı CSV (KOD;AD;)
                </label>
                <div className="flex items-center gap-2">
                  <label className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 cursor-pointer">
                    <Upload className="h-3.5 w-3.5" />
                    CSV Dosyası Seç
                    <input
                      type="file"
                      accept=".csv,.txt"
                      onChange={handleCsvFileChange}
                      className="hidden"
                    />
                  </label>
                  <button
                    type="button"
                    onClick={() => setLucaCsv(SAMPLE_LUCA_CSV)}
                    className="inline-flex items-center gap-1.5 rounded-lg bg-teal-50 hover:bg-teal-100 border border-teal-200 px-3 py-1.5 text-xs font-medium text-[#0F766E] transition-colors"
                  >
                    <Sparkles className="h-3.5 w-3.5" />
                    Örnek Luca CSV Doldur
                  </button>
                </div>
              </div>

              <textarea
                rows={7}
                value={lucaCsv}
                onChange={(e) => setLucaCsv(e.target.value)}
                placeholder="KOD;AD;&#10;100.01;KASA TL;&#10;191.20;INDIRILECEK KDV %20;&#10;320.01;SATICILAR;&#10;770;GENEL YONETIM GIDERLERI;"
                className="w-full rounded-xl border border-slate-300 bg-slate-50/50 p-3.5 font-mono text-xs text-[#0F1E36] focus:bg-white focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
              />

              <div className="pt-3 flex items-center justify-end gap-2.5 border-t border-slate-100">
                <button
                  type="button"
                  onClick={onClose}
                  className="rounded-xl border border-slate-300 bg-white px-4 py-2.5 text-sm font-medium text-slate-700 hover:bg-slate-50"
                >
                  Kapat
                </button>
                <button
                  type="submit"
                  disabled={submitting || !effectiveCompany}
                  className="rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-5 py-2.5 text-sm font-medium text-white transition-colors"
                >
                  {submitting
                    ? "Aktarılıyor..."
                    : "Luca Hesap Planını İçe Aktar"}
                </button>
              </div>
            </form>
          )}
        </div>
      </div>
    </div>
  );
}
