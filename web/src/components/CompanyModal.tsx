"use client";

import React, { useMemo, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  FileSpreadsheet,
  FileText,
  Plus,
  Search,
  Settings2,
  Sparkles,
  Trash2,
  Upload,
  X,
} from "lucide-react";
import {
  ApiClientError,
  BookType,
  clearCompanyAccounts,
  CompanyAccount,
  CompanyRecord,
  createCompanyFromVergiLevhasi,
  deleteCompany,
  deleteCompanyAccount,
  FleetType,
  importLucaAccounts,
  KkegExpensePolicy,
  SAMPLE_LUCA_CSV,
  SAMPLE_VERGI_LEVHASI,
  updateCompany,
  upsertCompanyAccount,
} from "@/lib/api";

export type CompanyModalTab = "vergi" | "edit" | "luca";

interface CompanyModalProps {
  token: string;
  initialTab?: CompanyModalTab;
  targetCompany?: CompanyRecord | null;
  accounts?: CompanyAccount[];
  onClose: () => void;
  onCompanyCreated: (company: CompanyRecord) => void;
  onCompanyUpdated?: (company: CompanyRecord) => void;
  onCompanyDeleted?: (companyId: string) => void;
  onLucaImported: (companyId: string, count: number) => Promise<void> | void;
}

export default function CompanyModal({
  token,
  initialTab = "vergi",
  targetCompany = null,
  accounts = [],
  onClose,
  onCompanyCreated,
  onCompanyUpdated,
  onCompanyDeleted,
  onLucaImported,
}: CompanyModalProps) {
  const [activeTab, setActiveTab] = useState<CompanyModalTab>(initialTab);
  const [createdCompany, setCreatedCompany] = useState<CompanyRecord | null>(
    targetCompany
  );

  const effectiveCompany = createdCompany ?? targetCompany;

  // Yeni Mükellef (Vergi Levhası) state
  const [vergiText, setVergiText] = useState("");
  const [bookType, setBookType] = useState<BookType>("Bilanco");
  const [fleetType, setFleetType] = useState<FleetType>("PassengerOnly");
  const [kkegPolicy, setKkegPolicy] =
    useState<KkegExpensePolicy>("SubAccount770");
  const [isEdefter, setIsEdefter] = useState(false);

  // Mükellef Düzenleme state
  const [editTitle, setEditTitle] = useState(effectiveCompany?.title ?? "");
  const [editTaxOffice, setEditTaxOffice] = useState(
    effectiveCompany?.tax_office ?? ""
  );
  const [editNace, setEditNace] = useState(
    effectiveCompany?.profile.primary_nace ?? ""
  );
  const [editBookType, setEditBookType] = useState<BookType>(
    effectiveCompany?.profile.book_type ?? "Bilanco"
  );
  const [editFleetType, setEditFleetType] = useState<FleetType>(
    effectiveCompany?.profile.fleet_type ?? "PassengerOnly"
  );
  const [editKkegPolicy, setEditKkegPolicy] = useState<KkegExpensePolicy>(
    effectiveCompany?.profile.kkeg_policy ?? "SubAccount770"
  );
  const [editEdefter, setEditEdefter] = useState<boolean>(
    effectiveCompany?.profile.is_edefter_subject ?? false
  );
  const [confirmDeleteCompany, setConfirmDeleteCompany] = useState(false);

  // Luca Hesap Planı state
  const [localAccounts, setLocalAccounts] =
    useState<CompanyAccount[]>(accounts);
  const [accountSearch, setAccountSearch] = useState("");
  const [newAccCode, setNewAccCode] = useState("");
  const [newAccName, setNewAccName] = useState("");
  const [showCsvImport, setShowCsvImport] = useState(accounts.length === 0);
  const [lucaCsv, setLucaCsv] = useState("");

  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [successMsg, setSuccessMsg] = useState<string | null>(null);

  const filteredAccounts = useMemo(() => {
    const q = accountSearch.trim().toLowerCase();
    if (!q) return localAccounts;
    return localAccounts.filter(
      (a) =>
        a.account_code.toLowerCase().includes(q) ||
        a.name.toLowerCase().includes(q)
    );
  }, [localAccounts, accountSearch]);

  async function handleCreateCompany(e: React.FormEvent) {
    e.preventDefault();
    if (!vergiText.trim()) {
      setError(
        "Lütfen GİB Vergi Levhası metnini yapıştırın veya örnek doldurun."
      );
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
      setEditTitle(company.title);
      setEditTaxOffice(company.tax_office);
      setEditNace(company.profile.primary_nace);
      setEditBookType(company.profile.book_type);
      setEditFleetType(company.profile.fleet_type);
      setEditKkegPolicy(company.profile.kkeg_policy);
      setEditEdefter(company.profile.is_edefter_subject);
      onCompanyCreated(company);
      setSuccessMsg(
        `${company.title} (${company.profile.vkn ?? company.profile.tckn}) oluşturuldu. İsterseniz şimdi Luca Hesap Planı yükleyebilirsiniz.`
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

  async function handleUpdateCompany(e: React.FormEvent) {
    e.preventDefault();
    if (!effectiveCompany) return;
    if (!editTitle.trim()) {
      setError("Mükellef unvanı boş olamaz.");
      return;
    }

    setError(null);
    setSuccessMsg(null);
    setSubmitting(true);

    try {
      const updated = await updateCompany(token, effectiveCompany.id, {
        title: editTitle.trim(),
        tax_office: editTaxOffice.trim(),
        primary_nace: editNace.trim(),
        book_type: editBookType,
        fleet_type: editFleetType,
        kkeg_policy: editKkegPolicy,
        is_edefter_subject: editEdefter,
      });
      setCreatedCompany(updated);
      onCompanyUpdated?.(updated);
      setSuccessMsg("Mükellef bilgileri güncellendi.");
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Mükellef güncellenirken hata oluştu."
      );
    } finally {
      setSubmitting(false);
    }
  }

  async function handleDeleteCompany() {
    if (!effectiveCompany) return;
    setError(null);
    setSubmitting(true);
    try {
      await deleteCompany(token, effectiveCompany.id);
      onCompanyDeleted?.(effectiveCompany.id);
      onClose();
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Mükellef silinirken hata oluştu."
      );
      setSubmitting(false);
    }
  }

  async function handleAddSingleAccount(e: React.FormEvent) {
    e.preventDefault();
    if (!effectiveCompany) return;
    if (!newAccCode.trim() || !newAccName.trim()) {
      setError("Hesap kodu (ör. 770.05) ve hesap adı zorunludur.");
      return;
    }
    setError(null);
    setSuccessMsg(null);
    setSubmitting(true);
    try {
      const acc = await upsertCompanyAccount(token, effectiveCompany.id, {
        account_code: newAccCode.trim(),
        name: newAccName.trim(),
      });
      setLocalAccounts((prev) => {
        const next = prev.filter((a) => a.account_code !== acc.account_code);
        next.push(acc);
        next.sort((a, b) => a.account_code.localeCompare(b.account_code));
        return next;
      });
      setNewAccCode("");
      setNewAccName("");
      await onLucaImported(effectiveCompany.id, localAccounts.length + 1);
      setSuccessMsg(`${acc.account_code} - ${acc.name} eklendi.`);
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Hesap eklenirken hata oluştu."
      );
    } finally {
      setSubmitting(false);
    }
  }

  async function handleDeleteAccount(code: string) {
    if (!effectiveCompany) return;
    setError(null);
    setSuccessMsg(null);
    setSubmitting(true);
    try {
      await deleteCompanyAccount(token, effectiveCompany.id, code);
      const next = localAccounts.filter((a) => a.account_code !== code);
      setLocalAccounts(next);
      await onLucaImported(effectiveCompany.id, next.length);
      setSuccessMsg(`${code} hesabı silindi.`);
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Hesap silinirken hata oluştu."
      );
    } finally {
      setSubmitting(false);
    }
  }

  async function handleClearAllAccounts() {
    if (!effectiveCompany || localAccounts.length === 0) return;
    setError(null);
    setSuccessMsg(null);
    setSubmitting(true);
    try {
      await clearCompanyAccounts(token, effectiveCompany.id);
      setLocalAccounts([]);
      setShowCsvImport(true);
      await onLucaImported(effectiveCompany.id, 0);
      setSuccessMsg("Tüm hesap planı temizlendi.");
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Hesap planı temizlenirken hata oluştu."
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
      setLocalAccounts(res.accounts);
      setShowCsvImport(false);
      setLucaCsv("");
      await onLucaImported(effectiveCompany.id, res.imported_count);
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
      <div className="w-full max-w-2xl bg-white rounded-2xl border border-slate-200 shadow-2xl overflow-hidden flex flex-col max-h-[90vh]">
        {/* Header */}
        <div className="bg-[#0F1E36] text-white px-6 py-4 flex items-center justify-between shrink-0">
          <div>
            <h3 className="text-base font-semibold tracking-tight">
              {activeTab === "edit" && effectiveCompany
                ? `Mükellef Ayarları — ${effectiveCompany.title}`
                : activeTab === "luca" && effectiveCompany
                  ? `Hesap Planı — ${effectiveCompany.title}`
                  : "Yeni Mükellef Açılışı"}
            </h3>
            <p className="text-xs text-slate-300 mt-0.5">
              Mükellef profili, defter/filo kuralları ve Luca TDHP hesap planı
              yönetimi
            </p>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-300 hover:bg-white/10 hover:text-white transition-colors"
            aria-label="Kapat"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        {/* Tabs */}
        <div className="flex border-b border-slate-200 bg-slate-50 px-6 pt-3 gap-2 shrink-0">
          {effectiveCompany && (
            <button
              type="button"
              onClick={() => {
                setError(null);
                setSuccessMsg(null);
                setActiveTab("edit");
              }}
              className={`inline-flex items-center gap-2 px-4 py-2.5 text-xs font-semibold rounded-t-lg border-b-2 transition-colors ${
                activeTab === "edit"
                  ? "border-[#0D9488] text-[#0F1E36] bg-white"
                  : "border-transparent text-slate-500 hover:text-slate-700"
              }`}
            >
              <Settings2 className="h-3.5 w-3.5" />
              Mükellef Bilgileri
            </button>
          )}
          {effectiveCompany && (
            <button
              type="button"
              onClick={() => {
                setError(null);
                setSuccessMsg(null);
                setActiveTab("luca");
              }}
              className={`inline-flex items-center gap-2 px-4 py-2.5 text-xs font-semibold rounded-t-lg border-b-2 transition-colors ${
                activeTab === "luca"
                  ? "border-[#0D9488] text-[#0F1E36] bg-white"
                  : "border-transparent text-slate-500 hover:text-slate-700"
              }`}
            >
              <FileSpreadsheet className="h-3.5 w-3.5" />
              Hesap Planı ({localAccounts.length})
            </button>
          )}
          <button
            type="button"
            onClick={() => {
              setError(null);
              setSuccessMsg(null);
              setActiveTab("vergi");
            }}
            className={`inline-flex items-center gap-2 px-4 py-2.5 text-xs font-semibold rounded-t-lg border-b-2 transition-colors ${
              activeTab === "vergi"
                ? "border-[#0D9488] text-[#0F1E36] bg-white"
                : "border-transparent text-slate-500 hover:text-slate-700"
            }`}
          >
            <FileText className="h-3.5 w-3.5" />
            Yeni Mükellef (Vergi Levhası)
          </button>
        </div>

        {/* Body */}
        <div className="p-6 space-y-4 overflow-y-auto flex-1">
          {error && (
            <div className="flex items-start gap-2.5 rounded-xl bg-rose-50 border border-rose-200 px-3.5 py-3 text-xs text-rose-800">
              <AlertCircle className="h-4 w-4 text-rose-600 shrink-0 mt-0.5" />
              <span>{error}</span>
            </div>
          )}

          {successMsg && (
            <div className="flex items-start gap-2.5 rounded-xl bg-teal-50 border border-teal-200 px-3.5 py-3 text-xs text-teal-900">
              <CheckCircle2 className="h-4 w-4 text-[#0D9488] shrink-0 mt-0.5" />
              <span>{successMsg}</span>
            </div>
          )}

          {/* TAB 1: EDIT COMPANY */}
          {activeTab === "edit" && effectiveCompany && (
            <form onSubmit={handleUpdateCompany} className="space-y-4">
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
                <div className="sm:col-span-2">
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Ticaret Unvanı
                  </label>
                  <input
                    type="text"
                    value={editTitle}
                    onChange={(e) => setEditTitle(e.target.value)}
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-sm text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                  />
                </div>

                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Vergi Dairesi
                  </label>
                  <input
                    type="text"
                    value={editTaxOffice}
                    onChange={(e) => setEditTaxOffice(e.target.value)}
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  />
                </div>

                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Ana NACE Kodu
                  </label>
                  <input
                    type="text"
                    value={editNace}
                    onChange={(e) => setEditNace(e.target.value)}
                    placeholder="Ör. 62.01.01"
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 font-mono text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  />
                </div>

                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Defter Türü
                  </label>
                  <select
                    value={editBookType}
                    onChange={(e) =>
                      setEditBookType(e.target.value as BookType)
                    }
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="Bilanco">Bilanço (TDHP)</option>
                    <option value="Isletme">İşletme Defteri</option>
                    <option value="SerbestMeslek">Serbest Meslek</option>
                  </select>
                </div>

                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Araç Filosu (GVK 40/5)
                  </label>
                  <select
                    value={editFleetType}
                    onChange={(e) =>
                      setEditFleetType(e.target.value as FleetType)
                    }
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="PassengerOnly">
                      Binek Araç (%70/%30 KKEG + 950)
                    </option>
                    <option value="CommercialOnly">
                      Ticari Filo (%100 Gider, 950 yok)
                    </option>
                    <option value="Mixed">Karma Filo</option>
                    <option value="None">Araç Yok</option>
                  </select>
                </div>

                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    KKEG Gider Hesabı
                  </label>
                  <select
                    value={editKkegPolicy}
                    onChange={(e) =>
                      setEditKkegPolicy(e.target.value as KkegExpensePolicy)
                    }
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="SubAccount770">770.99 Alt Hesap</option>
                    <option value="SubAccount689">689 Diğer Olağandışı</option>
                  </select>
                </div>

                <div className="flex items-end pb-1.5">
                  <label className="inline-flex items-center gap-2 text-xs text-slate-700 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={editEdefter}
                      onChange={(e) => setEditEdefter(e.target.checked)}
                      className="rounded border-slate-300 text-[#0D9488] focus:ring-[#0D9488]"
                    />
                    e-Defter Mükellefi
                  </label>
                </div>
              </div>

              {/* Danger Zone: Delete Company */}
              <div className="rounded-xl border border-rose-200 bg-rose-50/60 p-3.5 flex flex-wrap items-center justify-between gap-3">
                <div>
                  <div className="text-xs font-semibold text-rose-900">
                    Mükellefi Sil
                  </div>
                  <div className="text-[11px] text-rose-700">
                    Bu mükellefe ait tüm fiş, evrak ve hesap planı kalıcı olarak
                    kaldırılır.
                  </div>
                </div>
                {!confirmDeleteCompany ? (
                  <button
                    type="button"
                    onClick={() => setConfirmDeleteCompany(true)}
                    className="inline-flex items-center gap-1.5 rounded-lg border border-rose-300 bg-white hover:bg-rose-100 px-3 py-1.5 text-xs font-semibold text-rose-700 transition-colors"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                    Mükellefi Sil
                  </button>
                ) : (
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={() => setConfirmDeleteCompany(false)}
                      className="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 text-xs font-medium text-slate-600"
                    >
                      Vazgeç
                    </button>
                    <button
                      type="button"
                      disabled={submitting}
                      onClick={handleDeleteCompany}
                      className="rounded-lg bg-rose-600 hover:bg-rose-700 px-3 py-1.5 text-xs font-semibold text-white"
                    >
                      Evet, Kalıcı Sil
                    </button>
                  </div>
                )}
              </div>

              <div className="flex justify-end gap-2.5 pt-2 border-t border-slate-100">
                <button
                  type="button"
                  onClick={onClose}
                  className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
                >
                  Kapat
                </button>
                <button
                  type="submit"
                  disabled={submitting}
                  className="rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-5 py-2 text-xs font-semibold text-white shadow-sm"
                >
                  {submitting ? "Kaydediliyor..." : "Değişiklikleri Kaydet"}
                </button>
              </div>
            </form>
          )}

          {/* TAB 2: LUCA CHART OF ACCOUNTS MANAGER */}
          {activeTab === "luca" && effectiveCompany && (
            <div className="space-y-4">
              {/* Existing Accounts Table */}
              <div className="rounded-xl border border-slate-200 overflow-hidden">
                <div className="bg-slate-50 px-3.5 py-2.5 border-b border-slate-200 flex flex-wrap items-center justify-between gap-2">
                  <div className="relative flex-1 min-w-[180px]">
                    <Search className="h-3.5 w-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2" />
                    <input
                      type="text"
                      value={accountSearch}
                      onChange={(e) => setAccountSearch(e.target.value)}
                      placeholder="Hesap kodu veya adı ara..."
                      className="w-full rounded-lg border border-slate-200 bg-white pl-8 pr-3 py-1.5 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={() => setShowCsvImport((s) => !s)}
                      className="inline-flex items-center gap-1 rounded-lg border border-slate-300 bg-white hover:bg-slate-100 px-2.5 py-1.5 text-[11px] font-semibold text-[#0F1E36]"
                    >
                      <Upload className="h-3.5 w-3.5 text-[#0D9488]" />
                      {showCsvImport ? "CSV Alanını Gizle" : "CSV İçe Aktar"}
                    </button>
                    {localAccounts.length > 0 && (
                      <button
                        type="button"
                        disabled={submitting}
                        onClick={handleClearAllAccounts}
                        className="inline-flex items-center gap-1 rounded-lg border border-rose-200 bg-rose-50 hover:bg-rose-100 px-2.5 py-1.5 text-[11px] font-semibold text-rose-700"
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                        Tümünü Temizle
                      </button>
                    )}
                  </div>
                </div>

                {localAccounts.length === 0 ? (
                  <div className="p-6 text-center text-xs text-slate-500">
                    Henüz özel Luca hesap planı tanımlanmamış. Aşağıdan tek tek
                    hesap ekleyebilir veya CSV yükleyebilirsiniz.
                  </div>
                ) : (
                  <div className="max-h-52 overflow-y-auto divide-y divide-slate-100">
                    {filteredAccounts.map((acc) => (
                      <div
                        key={acc.account_code}
                        className="px-3.5 py-2 flex items-center justify-between gap-3 hover:bg-slate-50/80 text-xs"
                      >
                        <div className="flex items-center gap-3 min-w-0">
                          <span className="font-mono font-semibold text-[#0F1E36] shrink-0">
                            {acc.account_code}
                          </span>
                          <span className="text-slate-600 truncate">
                            {acc.name}
                          </span>
                        </div>
                        <button
                          type="button"
                          disabled={submitting}
                          onClick={() => handleDeleteAccount(acc.account_code)}
                          className="rounded-md p-1 text-slate-400 hover:text-rose-600 hover:bg-rose-50 transition-colors shrink-0"
                          title="Hesabı sil"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              {/* Quick Single Account Add */}
              <form
                onSubmit={handleAddSingleAccount}
                className="flex flex-wrap sm:flex-nowrap items-center gap-2"
              >
                <input
                  type="text"
                  value={newAccCode}
                  onChange={(e) => setNewAccCode(e.target.value)}
                  placeholder="Kod (ör. 770.05)"
                  className="w-32 rounded-xl border border-slate-300 bg-white px-3 py-2 font-mono text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                />
                <input
                  type="text"
                  value={newAccName}
                  onChange={(e) => setNewAccName(e.target.value)}
                  placeholder="Hesap adı (ör. Akaryakıt Giderleri)"
                  className="flex-1 min-w-[180px] rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                />
                <button
                  type="submit"
                  disabled={submitting}
                  className="inline-flex items-center gap-1 rounded-xl bg-[#0F1E36] hover:bg-slate-800 disabled:opacity-60 px-3.5 py-2 text-xs font-semibold text-white shrink-0"
                >
                  <Plus className="h-3.5 w-3.5" />
                  Ekle
                </button>
              </form>

              {/* Collapsible CSV Import */}
              {showCsvImport && (
                <form
                  onSubmit={handleImportLuca}
                  className="space-y-3 rounded-xl border border-slate-200 bg-slate-50/70 p-4"
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <span className="text-xs font-semibold text-[#0F1E36]">
                      CSV ile Toplu Hesap Planı Yükle
                    </span>
                    <div className="flex items-center gap-2">
                      <label className="inline-flex items-center gap-1.5 rounded-lg border border-slate-300 bg-white hover:bg-slate-50 px-2.5 py-1 text-[11px] font-medium text-slate-700 cursor-pointer">
                        <Upload className="h-3 w-3" />
                        Dosya Seç (.csv)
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
                        className="inline-flex items-center gap-1 rounded-lg bg-teal-50 hover:bg-teal-100 border border-teal-200 px-2.5 py-1 text-[11px] font-medium text-[#0F766E]"
                      >
                        <Sparkles className="h-3 w-3" />
                        Örnek Doldur
                      </button>
                    </div>
                  </div>

                  <textarea
                    rows={5}
                    value={lucaCsv}
                    onChange={(e) => setLucaCsv(e.target.value)}
                    placeholder="HESAP KODU;HESAP ADI;VKN&#10;100.01;MERKEZ KASA;&#10;191.20;INDIRILECEK KDV %20;"
                    className="w-full rounded-xl border border-slate-300 bg-white p-3 font-mono text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  />

                  <div className="flex justify-end">
                    <button
                      type="submit"
                      disabled={submitting}
                      className="rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-4 py-2 text-xs font-semibold text-white"
                    >
                      {submitting ? "Yükleniyor..." : "CSV'yi İçe Aktar"}
                    </button>
                  </div>
                </form>
              )}

              <div className="flex justify-end pt-2 border-t border-slate-100">
                <button
                  type="button"
                  onClick={onClose}
                  className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-semibold text-[#0F1E36] hover:bg-slate-50"
                >
                  Tamam
                </button>
              </div>
            </div>
          )}

          {/* TAB 3: NEW COMPANY FROM VERGI LEVHASI */}
          {activeTab === "vergi" && (
            <form onSubmit={handleCreateCompany} className="space-y-4">
              <div className="flex items-center justify-between">
                <label className="text-xs font-medium text-slate-700">
                  GİB Vergi Levhası Metni (VKN/TCKN, Unvan ve NACE otomatik
                  ayrıştırılır)
                </label>
                <button
                  type="button"
                  onClick={() => setVergiText(SAMPLE_VERGI_LEVHASI)}
                  className="inline-flex items-center gap-1 rounded-lg bg-teal-50 hover:bg-teal-100 border border-teal-200 px-2.5 py-1 text-xs font-medium text-[#0F766E] transition-colors"
                >
                  <Sparkles className="h-3.5 w-3.5" />
                  Örnek Doldur
                </button>
              </div>

              <textarea
                rows={6}
                value={vergiText}
                onChange={(e) => setVergiText(e.target.value)}
                placeholder="VERGİ LEVHASI&#10;VERGİ DAİRESİ: ...&#10;VERGİ KİMLİK NO: ...&#10;TİCARET UNVANI: ...&#10;ANA FAALİYET KODU VE ADI: 62.01.01 ..."
                className="w-full rounded-xl border border-slate-300 bg-slate-50/70 p-3 font-mono text-xs text-[#0F1E36] focus:bg-white focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
              />

              <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Defter Türü
                  </label>
                  <select
                    value={bookType}
                    onChange={(e) => setBookType(e.target.value as BookType)}
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="Bilanco">Bilanço (TDHP)</option>
                    <option value="Isletme">İşletme Defteri</option>
                    <option value="SerbestMeslek">Serbest Meslek</option>
                  </select>
                </div>

                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Araç Filosu
                  </label>
                  <select
                    value={fleetType}
                    onChange={(e) => setFleetType(e.target.value as FleetType)}
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="PassengerOnly">Binek Araç (%70/%30)</option>
                    <option value="CommercialOnly">Ticari Filo</option>
                    <option value="Mixed">Karma Filo</option>
                    <option value="None">Araç Yok</option>
                  </select>
                </div>

                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    KKEG Politikası
                  </label>
                  <select
                    value={kkegPolicy}
                    onChange={(e) =>
                      setKkegPolicy(e.target.value as KkegExpensePolicy)
                    }
                    className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                  >
                    <option value="SubAccount770">770.99 Alt Hesap</option>
                    <option value="SubAccount689">689 Diğer Olağandışı</option>
                  </select>
                </div>
              </div>

              <label className="inline-flex items-center gap-2 text-xs text-slate-700 cursor-pointer">
                <input
                  type="checkbox"
                  checked={isEdefter}
                  onChange={(e) => setIsEdefter(e.target.checked)}
                  className="rounded border-slate-300 text-[#0D9488] focus:ring-[#0D9488]"
                />
                e-Defter Mükellefi (her belge tekil yevmiye fişi olarak ayrılır)
              </label>

              <div className="flex justify-end gap-2.5 pt-2 border-t border-slate-100">
                <button
                  type="button"
                  onClick={onClose}
                  className="rounded-xl border border-slate-300 px-4 py-2 text-xs font-medium text-slate-700 hover:bg-slate-50"
                >
                  İptal
                </button>
                <button
                  type="submit"
                  disabled={submitting}
                  className="rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-5 py-2 text-xs font-semibold text-white shadow-sm"
                >
                  {submitting ? "Oluşturuluyor..." : "Mükellefi Oluştur"}
                </button>
              </div>
            </form>
          )}
        </div>
      </div>
    </div>
  );
}
