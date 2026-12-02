"use client";

import React, { useCallback, useEffect, useRef, useState } from "react";
import {
  AlertCircle,
  AlertTriangle,
  BellRing,
  Calculator,
  CheckCircle2,
  Eye,
  EyeOff,
  FileSpreadsheet,
  KeyRound,
  Landmark,
  Lock,
  Plus,
  RefreshCw,
  Scale,
  ShieldAlert,
  Sparkles,
  Upload,
} from "lucide-react";
import {
  ApiClientError,
  BankImportResponse,
  buildSampleBankStatementCsv,
  calculateCorporateTax,
  canApproveOrExport,
  CompanyRecord,
  CorporateTaxCalcResponse,
  createENotification,
  createVaultEntry,
  ENotificationRecord,
  ENotificationStatus,
  formatTry,
  getTrialBalance,
  importBankStatement,
  listENotifications,
  listVaultEntries,
  revealVaultSecret,
  Role,
  TrialBalanceReport,
  VaultEntryView,
} from "@/lib/api";

export type Phase2Tab = "bank" | "tax" | "vault";

interface Phase2PanelProps {
  token: string;
  role: Role;
  company: CompanyRecord;
  activeTab: Phase2Tab;
  onTabChange: (tab: Phase2Tab) => void;
  onDataChanged: () => Promise<void>;
}

const PORTAL_TYPES = ["GİB", "İVD", "SGK", "Mali Mühür", "E-Defter"] as const;

function portalBadgeStyle(portalType: string): string {
  const norm = portalType.toLocaleUpperCase("tr-TR");
  if (norm.includes("GİB") || norm.includes("GIB")) {
    return "bg-sky-50 text-sky-800 border-sky-200";
  }
  if (norm.includes("İVD") || norm.includes("IVD")) {
    return "bg-indigo-50 text-indigo-800 border-indigo-200";
  }
  if (norm.includes("SGK")) {
    return "bg-teal-50 text-teal-800 border-teal-200";
  }
  if (norm.includes("MALİ") || norm.includes("MALI")) {
    return "bg-amber-50 text-amber-800 border-amber-200";
  }
  return "bg-slate-100 text-slate-700 border-slate-200";
}

function expiryBadge(entry: VaultEntryView): {
  label: string;
  className: string;
} {
  if (entry.expiry_status === "expired") {
    return {
      label:
        entry.days_remaining !== null
          ? `Süresi Doldu (${Math.abs(entry.days_remaining)} gün)`
          : "Süresi Doldu",
      className: "bg-red-50 text-red-700 border-red-200",
    };
  }
  if (entry.expiry_status === "expiring_30d") {
    return {
      label:
        entry.days_remaining !== null
          ? `30 Gün İçinde (${entry.days_remaining} gün)`
          : "30 Gün İçinde",
      className: "bg-amber-50 text-amber-800 border-amber-200",
    };
  }
  return {
    label:
      entry.expires_at !== null
        ? `Geçerli (${entry.expires_at})`
        : "Geçerli (Süresiz)",
    className: "bg-emerald-50 text-emerald-700 border-emerald-200",
  };
}

function eNotificationStatusBadge(status: ENotificationStatus): {
  label: string;
  className: string;
} {
  switch (status) {
    case "unread":
      return {
        label: "Okunmadı",
        className: "bg-amber-50 text-amber-800 border-amber-200",
      };
    case "read":
      return {
        label: "Okundu",
        className: "bg-sky-50 text-sky-800 border-sky-200",
      };
    case "actioned":
      return {
        label: "İşlem Yapıldı",
        className: "bg-emerald-50 text-emerald-700 border-emerald-200",
      };
  }
}

function formatRatioPercent(ratioStr: string): string {
  const num = Number(ratioStr);
  if (!Number.isFinite(num)) return "0,00%";
  return `%${(num * 100).toFixed(2).replace(".", ",")}`;
}

export default function Phase2Panel({
  token,
  role,
  company,
  activeTab,
  onTabChange,
  onDataChanged,
}: Phase2PanelProps) {
  const canManageVault = canApproveOrExport(role);
  const canMutate = role !== "ClientReadOnly";

  // -------------------------------------------------------------------------
  // Bank & Mizan State
  // -------------------------------------------------------------------------
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [bankAccount, setBankAccount] = useState("102.01");
  const [bankBusy, setBankBusy] = useState(false);
  const [bankResult, setBankResult] = useState<BankImportResponse | null>(null);
  const [bankError, setBankError] = useState<string | null>(null);
  const [trialBalance, setTrialBalance] = useState<TrialBalanceReport | null>(
    null
  );
  const [loadingMizan, setLoadingMizan] = useState(false);

  const loadTrialBalance = useCallback(async () => {
    setLoadingMizan(true);
    setBankError(null);
    try {
      const report = await getTrialBalance(token, company.id);
      setTrialBalance(report);
    } catch (err) {
      setBankError(
        err instanceof ApiClientError
          ? err.message
          : "Mizan verileri yüklenemedi."
      );
    } finally {
      setLoadingMizan(false);
    }
  }, [token, company.id]);

  // -------------------------------------------------------------------------
  // Corporate Tax (FGK %10 & Asgari KV %10) State
  // -------------------------------------------------------------------------
  const [taxForm, setTaxForm] = useState({
    foreign_liabilities_try: "6000000.00",
    equity_try: "2000000.00",
    total_financing_expenses_try: "900000.00",
    commercial_profit_try: "2500000.00",
    kkeg_try: "120000.00",
    exemptions_and_deductions_try: "150000.00",
    prior_year_losses_try: "1800000.00",
    asgari_kv_exempt_deductions_try: "0.00",
    export_profit_try: "300000.00",
    manufacturing_profit_try: "200000.00",
  });
  const [taxBusy, setTaxBusy] = useState(false);
  const [taxError, setTaxError] = useState<string | null>(null);
  const [taxResult, setTaxResult] = useState<CorporateTaxCalcResponse | null>(
    null
  );

  const runCorporateTaxCalc = useCallback(async () => {
    setTaxBusy(true);
    setTaxError(null);
    try {
      const resp = await calculateCorporateTax(token, company.id, {
        equity_try: taxForm.equity_try || "0",
        foreign_liabilities_try: taxForm.foreign_liabilities_try || "0",
        total_financing_expenses_try:
          taxForm.total_financing_expenses_try || "0",
        commercial_profit_try: taxForm.commercial_profit_try || "0",
        kkeg_try: taxForm.kkeg_try || "0",
        exemptions_and_deductions_try:
          taxForm.exemptions_and_deductions_try || "0",
        prior_year_losses_try: taxForm.prior_year_losses_try || "0",
        asgari_kv_exempt_deductions_try:
          taxForm.asgari_kv_exempt_deductions_try || "0",
        export_profit_try: taxForm.export_profit_try || "0",
        manufacturing_profit_try: taxForm.manufacturing_profit_try || "0",
      });
      setTaxResult(resp);
    } catch (err) {
      setTaxError(
        err instanceof ApiClientError
          ? err.message
          : "Kurumlar vergisi hesaplanamadı."
      );
    } finally {
      setTaxBusy(false);
    }
  }, [token, company.id, taxForm]);

  // -------------------------------------------------------------------------
  // Vault & E-Tebligat State
  // -------------------------------------------------------------------------
  const [vaultEntries, setVaultEntries] = useState<VaultEntryView[]>([]);
  const [revealedSecrets, setRevealedSecrets] = useState<
    Record<string, string>
  >({});
  const [revealingId, setRevealingId] = useState<string | null>(null);
  const [eNotifications, setENotifications] = useState<ENotificationRecord[]>(
    []
  );
  const [loadingVaultTab, setLoadingVaultTab] = useState(false);
  const [vaultError, setVaultError] = useState<string | null>(null);

  const [newVault, setNewVault] = useState({
    label: "GİB İnternet Vergi Dairesi",
    portal_type: "GİB",
    username: company.profile.vkn ?? company.profile.tckn ?? "4810058590",
    secret: "",
    expires_at: "2026-12-31",
  });
  const [creatingVault, setCreatingVault] = useState(false);

  const [newNotice, setNewNotice] = useState({
    sender: "Kadıköy Vergi Dairesi",
    subject: "KDV İade Eksiklik Yazısı (2026/02 Dönemi)",
    reference_no: "E-TEB-2026-004192",
    sent_date: new Date().toISOString().slice(0, 10),
  });
  const [creatingNotice, setCreatingNotice] = useState(false);

  const loadVaultAndNotifications = useCallback(async () => {
    setLoadingVaultTab(true);
    setVaultError(null);
    try {
      const noticesPromise = listENotifications(token, company.id);
      if (canManageVault) {
        const [vaultResp, noticesResp] = await Promise.all([
          listVaultEntries(token, company.id),
          noticesPromise,
        ]);
        setVaultEntries(vaultResp);
        setENotifications(noticesResp);
      } else {
        const noticesResp = await noticesPromise;
        setVaultEntries([]);
        setENotifications(noticesResp);
      }
    } catch (err) {
      setVaultError(
        err instanceof ApiClientError
          ? err.message
          : "Kasa ve E-Tebligat kayıtları yüklenemedi."
      );
    } finally {
      setLoadingVaultTab(false);
    }
  }, [token, company.id, canManageVault]);

  // Load relevant tab data when switching tabs or company
  useEffect(() => {
    if (activeTab === "bank") {
      void loadTrialBalance();
    } else if (activeTab === "vault") {
      void loadVaultAndNotifications();
    }
  }, [activeTab, loadTrialBalance, loadVaultAndNotifications]);

  // Auto-run initial corporate tax preview once when opening the tax tab
  const taxInitRef = useRef<string | null>(null);
  useEffect(() => {
    if (activeTab === "tax" && taxInitRef.current !== company.id) {
      taxInitRef.current = company.id;
      void runCorporateTaxCalc();
    }
  }, [activeTab, company.id, runCorporateTaxCalc]);

  // -------------------------------------------------------------------------
  // Handlers
  // -------------------------------------------------------------------------
  async function handleSampleBankCsv() {
    setBankBusy(true);
    setBankError(null);
    setBankResult(null);
    try {
      const { filename, csv } = buildSampleBankStatementCsv();
      const resp = await importBankStatement(
        token,
        company.id,
        filename,
        csv,
        bankAccount
      );
      setBankResult(resp);
      await loadTrialBalance();
      await onDataChanged();
    } catch (err) {
      setBankError(
        err instanceof ApiClientError
          ? err.message
          : "Örnek banka ekstresi yüklenemedi."
      );
    } finally {
      setBankBusy(false);
    }
  }

  async function handleBankFileChange(e: React.ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    if (!file) return;
    setBankBusy(true);
    setBankError(null);
    setBankResult(null);
    try {
      const buffer = await file.arrayBuffer();
      const resp = await importBankStatement(
        token,
        company.id,
        file.name,
        buffer,
        bankAccount
      );
      setBankResult(resp);
      await loadTrialBalance();
      await onDataChanged();
    } catch (err) {
      setBankError(
        err instanceof ApiClientError
          ? err.message
          : "Banka ekstresi dosyası işlenemedi."
      );
    } finally {
      setBankBusy(false);
      e.target.value = "";
    }
  }

  async function handleCreateVault(e: React.FormEvent) {
    e.preventDefault();
    if (!newVault.secret.trim()) {
      setVaultError("Kasa kaydı için şifre / PIN alanı zorunludur.");
      return;
    }
    setCreatingVault(true);
    setVaultError(null);
    try {
      await createVaultEntry(token, company.id, {
        label: newVault.label.trim(),
        portal_type: newVault.portal_type,
        username: newVault.username.trim(),
        secret: newVault.secret,
        expires_at: newVault.expires_at.trim() || null,
      });
      setNewVault((prev) => ({ ...prev, secret: "" }));
      await loadVaultAndNotifications();
      await onDataChanged();
    } catch (err) {
      setVaultError(
        err instanceof ApiClientError
          ? err.message
          : "Şifreli kasa kaydı oluşturulamadı."
      );
    } finally {
      setCreatingVault(false);
    }
  }

  async function handleRevealSecret(entryId: string) {
    if (revealedSecrets[entryId] !== undefined) {
      setRevealedSecrets((prev) => {
        const next = { ...prev };
        delete next[entryId];
        return next;
      });
      return;
    }
    setRevealingId(entryId);
    setVaultError(null);
    try {
      const resp = await revealVaultSecret(token, company.id, entryId);
      setRevealedSecrets((prev) => ({ ...prev, [entryId]: resp.secret }));
      await onDataChanged();
    } catch (err) {
      setVaultError(
        err instanceof ApiClientError
          ? err.message
          : "Şifre görüntülenemedi (yetki veya anahtar hatası)."
      );
    } finally {
      setRevealingId(null);
    }
  }

  async function handleCreateENotification(e: React.FormEvent) {
    e.preventDefault();
    setCreatingNotice(true);
    setVaultError(null);
    try {
      await createENotification(token, company.id, {
        sender: newNotice.sender.trim(),
        subject: newNotice.subject.trim(),
        reference_no: newNotice.reference_no.trim() || null,
        sent_date: newNotice.sent_date,
        status: "unread",
      });
      await loadVaultAndNotifications();
    } catch (err) {
      setVaultError(
        err instanceof ApiClientError
          ? err.message
          : "E-Tebligat kaydı eklenemedi."
      );
    } finally {
      setCreatingNotice(false);
    }
  }

  const negativeCashWarnings =
    trialBalance?.warnings.filter(
      (w) => w.code === "NegativeCashOrBankBalance"
    ) ?? [];

  return (
    <div className="space-y-6">
      {/* Executive Company Context & Sub-Tab Switcher */}
      <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
        <div className="px-5 py-4 bg-[#0F1E36] text-white flex flex-wrap items-center justify-between gap-3">
          <div>
            <div className="text-xs font-medium text-teal-300 uppercase tracking-wider">
              Faz 2 — Banka, Vergi &amp; Şifreli Kasa Modülü
            </div>
            <h1 className="text-base font-semibold mt-0.5">{company.title}</h1>
            <div className="mt-1 flex flex-wrap items-center gap-2 text-[11px] text-slate-300 font-mono">
              <span>
                VKN/TCKN: {company.profile.vkn ?? company.profile.tckn ?? "-"}
              </span>
              <span>•</span>
              <span>{company.tax_office}</span>
              <span>•</span>
              <span>NACE: {company.profile.primary_nace}</span>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-1.5 bg-white/10 p-1 rounded-xl">
            <button
              type="button"
              onClick={() => onTabChange("bank")}
              className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition-colors ${
                activeTab === "bank"
                  ? "bg-[#0D9488] text-white shadow-sm"
                  : "text-slate-200 hover:bg-white/10"
              }`}
            >
              <Landmark className="h-3.5 w-3.5" />
              Banka &amp; Mizan
            </button>
            <button
              type="button"
              onClick={() => onTabChange("tax")}
              className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition-colors ${
                activeTab === "tax"
                  ? "bg-[#0D9488] text-white shadow-sm"
                  : "text-slate-200 hover:bg-white/10"
              }`}
            >
              <Calculator className="h-3.5 w-3.5" />
              Vergi (FGK / Asgari KV)
            </button>
            <button
              type="button"
              onClick={() => onTabChange("vault")}
              className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold transition-colors ${
                activeTab === "vault"
                  ? "bg-[#0D9488] text-white shadow-sm"
                  : "text-slate-200 hover:bg-white/10"
              }`}
            >
              <KeyRound className="h-3.5 w-3.5" />
              Şifreli Kasa &amp; E-Tebligat
            </button>
          </div>
        </div>
      </div>

      {/* ================================================================= */}
      {/* TAB 1: BANKA & MİZAN                                              */}
      {/* ================================================================= */}
      {activeTab === "bank" && (
        <div className="space-y-5">
          {bankError && (
            <div className="flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{bankError}</span>
            </div>
          )}

          {bankResult && (
            <div className="flex items-start gap-2.5 rounded-xl bg-teal-50 border border-teal-200 px-4 py-3 text-sm text-[#0F766E]">
              <CheckCircle2 className="h-4 w-4 shrink-0 mt-0.5 text-[#0D9488]" />
              <div>
                <span className="font-semibold">
                  {bankResult.transactions_parsed} banka hareketi
                </span>{" "}
                ayrıştırıldı ve{" "}
                <span className="font-semibold">
                  {bankResult.vouchers_created} günlük banka mahsup fişi
                </span>{" "}
                taslak olarak oluşturuldu. Fişleri{" "}
                <strong>SMMM Onay Kuyruğu</strong> sekmesinden onayladığınızda
                Kümülatif Mizan otomatik güncellenir.
              </div>
            </div>
          )}

          {/* Bank Import Card */}
          <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-5">
            <div className="flex flex-wrap items-start justify-between gap-4">
              <div>
                <h2 className="text-sm font-semibold text-[#0F1E36] flex items-center gap-2">
                  <FileSpreadsheet className="h-4 w-4 text-[#0D9488]" />
                  Banka Ekstresi Aktarımı (CSV / MT940 / Excel)
                </h2>
                <p className="text-xs text-slate-500 mt-1">
                  Ekstre satırları VKN eşleştirmesiyle günlük toplu mahsup fişi
                  olarak üretilir (EFT/havale masrafları otomatik 780.01
                  finansman giderleri hesabına ayrılır).
                </p>
              </div>

              <div className="flex flex-wrap items-center gap-2.5">
                <div className="flex items-center gap-1.5 rounded-xl border border-slate-200 bg-slate-50 px-3 py-1.5">
                  <label
                    htmlFor="bank-account-input"
                    className="text-[11px] font-semibold text-slate-600"
                  >
                    Banka Hesabı:
                  </label>
                  <input
                    id="bank-account-input"
                    type="text"
                    value={bankAccount}
                    onChange={(e) => setBankAccount(e.target.value)}
                    className="w-20 bg-transparent text-xs font-mono font-semibold text-[#0F1E36] focus:outline-none"
                    placeholder="102.01"
                  />
                </div>

                {canMutate && (
                  <>
                    <button
                      type="button"
                      disabled={bankBusy}
                      onClick={handleSampleBankCsv}
                      className="inline-flex items-center gap-1.5 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-3.5 py-2 text-xs font-semibold text-white transition-colors shadow-sm"
                    >
                      <Sparkles className="h-3.5 w-3.5" />
                      {bankBusy
                        ? "Yükleniyor..."
                        : "Örnek Banka Ekstresi Yükle (CSV)"}
                    </button>

                    <input
                      ref={fileInputRef}
                      type="file"
                      accept=".csv,.sta,.mt940,.940,.xls,.xlsx"
                      onChange={handleBankFileChange}
                      className="hidden"
                    />
                    <button
                      type="button"
                      disabled={bankBusy}
                      onClick={() => fileInputRef.current?.click()}
                      className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white hover:bg-slate-50 disabled:opacity-60 px-3.5 py-2 text-xs font-semibold text-[#0F1E36] transition-colors"
                    >
                      <Upload className="h-3.5 w-3.5" />
                      Dosya Seç
                    </button>
                  </>
                )}
              </div>
            </div>
          </div>

          {/* Red Alert Banner for NegativeCashOrBankBalance Warnings */}
          {negativeCashWarnings.length > 0 && (
            <div className="rounded-2xl bg-red-50 border-2 border-red-300 p-4 shadow-sm">
              <div className="flex items-start gap-3">
                <ShieldAlert className="h-5 w-5 text-red-600 shrink-0 mt-0.5" />
                <div className="flex-1">
                  <h3 className="text-sm font-bold text-red-900">
                    Kritik Mizan Uyarısı: Kasa / Banka Alacak Bakiyesi (Ters
                    Bakiye)
                  </h3>
                  <p className="text-xs text-red-700 mt-0.5">
                    100 Kasa veya 102 Bankalar hesabının alacak bakiyesi vermesi
                    VUK denetimlerinde yüksek risk oluşturur. Lütfen açılış
                    devirlerini ve tahsilat fişlerini kontrol ediniz.
                  </p>
                  <ul className="mt-2.5 space-y-1.5">
                    {negativeCashWarnings.map((w, idx) => (
                      <li
                        key={`${w.account_code}-${idx}`}
                        className="flex items-center gap-2 rounded-lg bg-white/80 border border-red-200 px-3 py-1.5 text-xs text-red-900"
                      >
                        <span className="font-mono font-bold bg-red-100 text-red-800 px-1.5 py-0.5 rounded">
                          {w.account_code}
                        </span>
                        <span className="font-mono text-[11px] text-red-600">
                          [{w.code}]
                        </span>
                        <span>{w.message}</span>
                      </li>
                    ))}
                  </ul>
                </div>
              </div>
            </div>
          )}

          {/* Live Cumulative Mizan Table */}
          <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
            <div className="px-5 py-4 border-b border-slate-200 flex flex-wrap items-center justify-between gap-3">
              <div>
                <h2 className="text-sm font-semibold text-[#0F1E36] flex items-center gap-2">
                  <Scale className="h-4 w-4 text-[#0D9488]" />
                  Canlı Kümülatif Mizan (Onaylı &amp; Aktarılmış Fişler)
                </h2>
                <p className="text-xs text-slate-500 mt-0.5">
                  Nazım hesaplar (950/951) hariç tüm gerçek TDHP hesap
                  bakiyeleri.
                </p>
              </div>

              <div className="flex items-center gap-2.5">
                {trialBalance && (
                  <span
                    className={`inline-flex items-center gap-1 rounded-full border px-2.5 py-1 text-[11px] font-semibold ${
                      trialBalance.is_balanced
                        ? "bg-emerald-50 text-emerald-700 border-emerald-200"
                        : "bg-red-50 text-red-700 border-red-200"
                    }`}
                  >
                    {trialBalance.is_balanced ? (
                      <>
                        <CheckCircle2 className="h-3.5 w-3.5" />
                        Mizan Denk
                      </>
                    ) : (
                      <>
                        <AlertTriangle className="h-3.5 w-3.5" />
                        Mizan Denk Değil
                      </>
                    )}
                  </span>
                )}
                <button
                  type="button"
                  disabled={loadingMizan}
                  onClick={() => void loadTrialBalance()}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 transition-colors"
                >
                  <RefreshCw
                    className={`h-3.5 w-3.5 ${loadingMizan ? "animate-spin" : ""}`}
                  />
                  Mizanı Yenile
                </button>
              </div>
            </div>

            {loadingMizan && !trialBalance ? (
              <div className="p-10 text-center text-sm text-slate-500">
                Mizan hesaplanıyor...
              </div>
            ) : !trialBalance || trialBalance.rows.length === 0 ? (
              <div className="p-10 text-center text-sm text-slate-500">
                Henüz onaylanmış fiş bulunmadığı için Mizan boş. Örnek banka
                ekstresi yükleyin ve <strong>SMMM Onay Kuyruğu</strong>&apos;ndan
                fişleri onaylayın.
              </div>
            ) : (
              <div className="overflow-x-auto">
                <table className="w-full text-left border-collapse text-xs">
                  <thead>
                    <tr className="border-b border-slate-200 bg-slate-50 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                      <th className="py-2.5 pl-5 pr-3">Hesap Kodu</th>
                      <th className="py-2.5 px-3 text-right">Toplam Borç</th>
                      <th className="py-2.5 px-3 text-right">Toplam Alacak</th>
                      <th className="py-2.5 px-3 text-right">Borç Bakiye</th>
                      <th className="py-2.5 pl-3 pr-5 text-right">
                        Alacak Bakiye
                      </th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-slate-100">
                    {trialBalance.rows.map((row) => {
                      const hasWarning = negativeCashWarnings.some(
                        (w) => w.account_code === row.account_code
                      );
                      return (
                        <tr
                          key={row.account_code}
                          className={
                            hasWarning
                              ? "bg-red-50/70 hover:bg-red-50"
                              : "hover:bg-slate-50/70"
                          }
                        >
                          <td className="py-2.5 pl-5 pr-3 font-mono font-semibold text-[#0F1E36]">
                            <span className="inline-flex items-center gap-1.5">
                              {row.account_code}
                              {hasWarning && (
                                <span className="rounded bg-red-100 px-1.5 py-0.5 text-[10px] font-bold text-red-700">
                                  TERS BAKİYE
                                </span>
                              )}
                            </span>
                          </td>
                          <td className="py-2.5 px-3 text-right font-mono tabular-nums text-slate-700">
                            {formatTry(row.total_debit_try)} ₺
                          </td>
                          <td className="py-2.5 px-3 text-right font-mono tabular-nums text-slate-700">
                            {formatTry(row.total_credit_try)} ₺
                          </td>
                          <td className="py-2.5 px-3 text-right font-mono tabular-nums font-semibold text-[#0F1E36]">
                            {formatTry(row.debit_balance_try)} ₺
                          </td>
                          <td
                            className={`py-2.5 pl-3 pr-5 text-right font-mono tabular-nums font-semibold ${
                              hasWarning ? "text-red-700" : "text-[#0F766E]"
                            }`}
                          >
                            {formatTry(row.credit_balance_try)} ₺
                          </td>
                        </tr>
                      );
                    })}
                  </tbody>
                  <tfoot>
                    <tr className="border-t-2 border-slate-200 bg-[#0F1E36] text-white font-semibold">
                      <td className="py-3 pl-5 pr-3">GENEL TOPLAM</td>
                      <td className="py-3 px-3 text-right font-mono tabular-nums">
                        {formatTry(trialBalance.grand_debit_try)} ₺
                      </td>
                      <td className="py-3 px-3 text-right font-mono tabular-nums">
                        {formatTry(trialBalance.grand_credit_try)} ₺
                      </td>
                      <td className="py-3 px-3 text-right text-slate-300 font-mono">
                        —
                      </td>
                      <td className="py-3 pl-3 pr-5 text-right text-slate-300 font-mono">
                        —
                      </td>
                    </tr>
                  </tfoot>
                </table>
              </div>
            )}
          </div>
        </div>
      )}

      {/* ================================================================= */}
      {/* TAB 2: VERGİ HESAPLARI (FGK %10 & ASGARİ KV %10)                  */}
      {/* ================================================================= */}
      {activeTab === "tax" && (
        <div className="space-y-5">
          {taxError && (
            <div className="flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{taxError}</span>
            </div>
          )}

          {/* Breakdown KPI Cards */}
          {taxResult && (
            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
              {/* FGK %10 KKEG */}
              <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-4">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                  FGK %10 KKEG (KVK md. 11/1-i)
                </div>
                <div className="mt-2 text-xl font-bold font-mono tabular-nums text-[#0F1E36]">
                  {formatTry(taxResult.fgk.fgk_kkeg_try)} ₺
                </div>
                <div className="mt-2 text-[11px] text-slate-500 space-y-0.5">
                  <div>
                    Aşan Yabancı Kaynak Oranı:{" "}
                    <strong className="font-mono text-slate-700">
                      {formatRatioPercent(taxResult.fgk.excess_ratio)}
                    </strong>
                  </div>
                  <div>
                    Toplam KKEG:{" "}
                    <strong className="font-mono tabular-nums text-slate-700">
                      {formatTry(taxResult.total_kkeg_try)} ₺
                    </strong>
                  </div>
                </div>
              </div>

              {/* Normal KV */}
              <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-4">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                  Normal Kurumlar Vergisi
                </div>
                <div className="mt-2 text-xl font-bold font-mono tabular-nums text-[#0F1E36]">
                  {formatTry(taxResult.corporate_tax.calculated_regular_kv_try)}{" "}
                  ₺
                </div>
                <div className="mt-2 text-[11px] text-slate-500 space-y-0.5">
                  <div>
                    Normal Matrah:{" "}
                    <strong className="font-mono tabular-nums text-slate-700">
                      {formatTry(taxResult.corporate_tax.regular_tax_base_try)}{" "}
                      ₺
                    </strong>
                  </div>
                  <div>
                    İhracat (%20) + Üretim (%24) indirimli
                  </div>
                </div>
              </div>

              {/* Yurt İçi Asgari KV (%10) */}
              <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-4">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                  Yurt İçi Asgari KV (%10 — KVK 32/C)
                </div>
                <div className="mt-2 text-xl font-bold font-mono tabular-nums text-[#0F766E]">
                  {formatTry(taxResult.corporate_tax.asgari_kv_try)} ₺
                </div>
                <div className="mt-2 text-[11px] text-slate-500 space-y-0.5">
                  <div>
                    Asgari KV Matrahı:{" "}
                    <strong className="font-mono tabular-nums text-slate-700">
                      {formatTry(taxResult.corporate_tax.asgari_tax_base_try)} ₺
                    </strong>
                  </div>
                  <div>Geçmiş yıl zararı düşülmez</div>
                </div>
              </div>

              {/* Ödenecek Nihai KV */}
              <div className="bg-[#0F1E36] rounded-2xl border border-slate-800 shadow-sm p-4 text-white">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[11px] font-semibold uppercase tracking-wider text-teal-300">
                    Ödenecek Nihai KV
                  </span>
                  {taxResult.corporate_tax.asgari_kv_triggered && (
                    <span className="inline-flex items-center rounded-full bg-amber-400/20 border border-amber-400/50 px-2 py-0.5 text-[10px] font-bold text-amber-200">
                      Asgari KV Tetiklendi
                    </span>
                  )}
                </div>
                <div className="mt-2 text-2xl font-bold font-mono tabular-nums text-white">
                  {formatTry(taxResult.corporate_tax.final_kv_payable_try)} ₺
                </div>
                <div className="mt-2 text-[11px] text-slate-300">
                  {taxResult.corporate_tax.asgari_kv_triggered
                    ? "7524 Sayılı Kanun gereği Asgari KV (%10) tabanı uygulandı."
                    : "Normal hesaplanan Kurumlar Vergisi geçerlidir."}
                </div>
              </div>
            </div>
          )}

          {/* Input Form + Detailed Breakdown */}
          <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
            <form
              onSubmit={(e) => {
                e.preventDefault();
                void runCorporateTaxCalc();
              }}
              className="lg:col-span-2 bg-white rounded-2xl border border-slate-200 shadow-sm p-5 space-y-4"
            >
              <div className="flex items-center justify-between border-b border-slate-100 pb-3">
                <div>
                  <h2 className="text-sm font-semibold text-[#0F1E36]">
                    FGK %10 &amp; Kurumlar Vergisi Hesaplama Parametreleri
                  </h2>
                  <p className="text-xs text-slate-500 mt-0.5">
                    Tüm tutarlar kesin kuruş hassasiyetiyle (Decimal) sunucuda
                    hesaplanır.
                  </p>
                </div>
                <button
                  type="submit"
                  disabled={taxBusy}
                  className="inline-flex items-center gap-1.5 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-4 py-2 text-xs font-semibold text-white transition-colors shadow-sm"
                >
                  <Calculator className="h-3.5 w-3.5" />
                  {taxBusy ? "Hesaplanıyor..." : "Hesapla"}
                </button>
              </div>

              <div className="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
                {[
                  {
                    key: "foreign_liabilities_try",
                    label: "Yabancı Kaynaklar (TRY)",
                  },
                  { key: "equity_try", label: "Öz Kaynaklar (TRY)" },
                  {
                    key: "total_financing_expenses_try",
                    label: "Toplam Finansman Gideri (TRY)",
                  },
                  {
                    key: "commercial_profit_try",
                    label: "Ticari Bilanço Kârı (TRY)",
                  },
                  { key: "kkeg_try", label: "Diğer KKEG (TRY)" },
                  {
                    key: "exemptions_and_deductions_try",
                    label: "İstisna ve İndirimler (TRY)",
                  },
                  {
                    key: "prior_year_losses_try",
                    label: "Geçmiş Yıl Zararları (TRY)",
                  },
                  {
                    key: "asgari_kv_exempt_deductions_try",
                    label: "Asgari KV İstisna İndirimleri (TRY)",
                  },
                  {
                    key: "export_profit_try",
                    label: "İhracat Kazancı (-5 Puan) (TRY)",
                  },
                  {
                    key: "manufacturing_profit_try",
                    label: "Üretim Kazancı (-1 Puan) (TRY)",
                  },
                ].map((field) => (
                  <div key={field.key}>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      {field.label}
                    </label>
                    <input
                      type="text"
                      inputMode="decimal"
                      value={taxForm[field.key as keyof typeof taxForm]}
                      onChange={(e) =>
                        setTaxForm((prev) => ({
                          ...prev,
                          [field.key]: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-200 bg-slate-50/60 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:bg-white focus:outline-none"
                    />
                  </div>
                ))}
              </div>
            </form>

            {/* Detailed Tax Breakdown Card */}
            <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-5">
              <h3 className="text-sm font-semibold text-[#0F1E36] border-b border-slate-100 pb-3">
                Matrah &amp; Oran Kırılımı
              </h3>
              {!taxResult ? (
                <div className="py-10 text-center text-xs text-slate-400">
                  Sonuçları görmek için Hesapla butonuna tıklayın.
                </div>
              ) : (
                <dl className="mt-3 space-y-2.5 text-xs">
                  <div className="flex justify-between">
                    <dt className="text-slate-500">Kısıtlamaya Tabi Gider</dt>
                    <dd className="font-mono tabular-nums font-semibold text-[#0F1E36]">
                      {formatTry(taxResult.fgk.restricted_base_try)} ₺
                    </dd>
                  </div>
                  <div className="flex justify-between">
                    <dt className="text-slate-500">İndirilebilir Finansman</dt>
                    <dd className="font-mono tabular-nums text-slate-700">
                      {formatTry(
                        taxResult.fgk.deductible_financing_expenses_try
                      )}{" "}
                      ₺
                    </dd>
                  </div>
                  <div className="pt-2 border-t border-slate-100 flex justify-between">
                    <dt className="text-slate-500">
                      İhracat KV ({formatRatioPercent(taxResult.corporate_tax.export_rate)})
                    </dt>
                    <dd className="font-mono tabular-nums text-slate-700">
                      {formatTry(taxResult.corporate_tax.export_kv_try)} ₺
                    </dd>
                  </div>
                  <div className="flex justify-between">
                    <dt className="text-slate-500">
                      Üretim KV ({formatRatioPercent(taxResult.corporate_tax.manufacturing_rate)})
                    </dt>
                    <dd className="font-mono tabular-nums text-slate-700">
                      {formatTry(taxResult.corporate_tax.manufacturing_kv_try)}{" "}
                      ₺
                    </dd>
                  </div>
                  <div className="flex justify-between">
                    <dt className="text-slate-500">
                      Genel KV ({formatRatioPercent(taxResult.corporate_tax.standard_rate)})
                    </dt>
                    <dd className="font-mono tabular-nums text-slate-700">
                      {formatTry(taxResult.corporate_tax.general_kv_try)} ₺
                    </dd>
                  </div>
                  <div className="pt-2 border-t border-slate-200 flex justify-between font-semibold text-[#0F1E36]">
                    <dt>Ödenecek Nihai KV</dt>
                    <dd className="font-mono tabular-nums text-[#0D9488]">
                      {formatTry(taxResult.corporate_tax.final_kv_payable_try)}{" "}
                      ₺
                    </dd>
                  </div>
                </dl>
              )}
            </div>
          </div>
        </div>
      )}

      {/* ================================================================= */}
      {/* TAB 3: ŞİFRELİ KASA & E-TEBLİGAT                                  */}
      {/* ================================================================= */}
      {activeTab === "vault" && (
        <div className="space-y-6">
          {vaultError && (
            <div className="flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{vaultError}</span>
            </div>
          )}

          {/* Section A: AES-256-GCM Credential Vault */}
          <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
            <div className="px-5 py-4 border-b border-slate-200 flex flex-wrap items-center justify-between gap-3">
              <div>
                <h2 className="text-sm font-semibold text-[#0F1E36] flex items-center gap-2">
                  <Lock className="h-4 w-4 text-[#0D9488]" />
                  Şifreli Portal Kasası (AES-256-GCM)
                </h2>
                <p className="text-xs text-slate-500 mt-0.5">
                  GİB, İVD, SGK ve Mali Mühür parolaları veritabanında şifreli
                  saklanır; her görüntüleme Denetim İzi&apos;ne yazılır.
                </p>
              </div>
              <button
                type="button"
                disabled={loadingVaultTab}
                onClick={() => void loadVaultAndNotifications()}
                className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700"
              >
                <RefreshCw
                  className={`h-3.5 w-3.5 ${loadingVaultTab ? "animate-spin" : ""}`}
                />
                Yenile
              </button>
            </div>

            {!canManageVault ? (
              <div className="p-6 text-xs text-amber-800 bg-amber-50/70">
                Şifreli Kasa yalnızca <strong>Ofis Sahibi (SMMM)</strong> ve{" "}
                <strong>SMMM / Muhasebeci</strong> rolleri tarafından
                görüntülenebilir.
              </div>
            ) : (
              <div className="p-5 space-y-5">
                {/* Add Vault Entry Form */}
                <form
                  onSubmit={handleCreateVault}
                  className="rounded-xl bg-slate-50 border border-slate-200 p-4 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-6 gap-3 items-end"
                >
                  <div className="lg:col-span-2">
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Kayıt Adı
                    </label>
                    <input
                      type="text"
                      required
                      value={newVault.label}
                      onChange={(e) =>
                        setNewVault((p) => ({ ...p, label: e.target.value }))
                      }
                      className="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                      placeholder="GİB İnteraktif VD"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Portal
                    </label>
                    <select
                      value={newVault.portal_type}
                      onChange={(e) =>
                        setNewVault((p) => ({
                          ...p,
                          portal_type: e.target.value,
                        }))
                      }
                      className="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    >
                      {PORTAL_TYPES.map((pt) => (
                        <option key={pt} value={pt}>
                          {pt}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Kullanıcı Kodu
                    </label>
                    <input
                      type="text"
                      required
                      value={newVault.username}
                      onChange={(e) =>
                        setNewVault((p) => ({ ...p, username: e.target.value }))
                      }
                      className="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-mono text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Şifre / PIN
                    </label>
                    <input
                      type="password"
                      required
                      value={newVault.secret}
                      onChange={(e) =>
                        setNewVault((p) => ({ ...p, secret: e.target.value }))
                      }
                      placeholder="••••••••"
                      className="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-mono text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div className="flex items-end gap-2">
                    <div className="flex-1 min-w-0">
                      <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                        Son Tarih
                      </label>
                      <input
                        type="date"
                        value={newVault.expires_at}
                        onChange={(e) =>
                          setNewVault((p) => ({
                            ...p,
                            expires_at: e.target.value,
                          }))
                        }
                        className="w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 text-xs font-mono text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                      />
                    </div>
                    <button
                      type="submit"
                      disabled={creatingVault}
                      className="inline-flex items-center justify-center gap-1 rounded-lg bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-3 py-1.5 text-xs font-semibold text-white shrink-0"
                    >
                      <Plus className="h-3.5 w-3.5" />
                      Ekle
                    </button>
                  </div>
                </form>

                {/* Vault Entries Table */}
                {vaultEntries.length === 0 ? (
                  <div className="py-6 text-center text-xs text-slate-500">
                    Bu mükellef için henüz şifreli kasa kaydı eklenmemiş.
                  </div>
                ) : (
                  <div className="overflow-x-auto">
                    <table className="w-full text-left border-collapse text-xs">
                      <thead>
                        <tr className="border-b border-slate-200 bg-slate-50 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                          <th className="py-2.5 pl-3 pr-3">Portal &amp; Etiket</th>
                          <th className="py-2.5 px-3">Kullanıcı</th>
                          <th className="py-2.5 px-3">Geçerlilik</th>
                          <th className="py-2.5 px-3">Parola</th>
                          <th className="py-2.5 pl-3 pr-3 text-right">İşlem</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-slate-100">
                        {vaultEntries.map((entry) => {
                          const exp = expiryBadge(entry);
                          const revealed = revealedSecrets[entry.id];
                          return (
                            <tr key={entry.id} className="hover:bg-slate-50/60">
                              <td className="py-2.5 pl-3 pr-3">
                                <div className="flex items-center gap-2">
                                  <span
                                    className={`inline-flex rounded-md border px-2 py-0.5 text-[10px] font-bold ${portalBadgeStyle(entry.portal_type)}`}
                                  >
                                    {entry.portal_type}
                                  </span>
                                  <span className="font-semibold text-[#0F1E36]">
                                    {entry.label}
                                  </span>
                                </div>
                              </td>
                              <td className="py-2.5 px-3 font-mono text-slate-700">
                                {entry.username}
                              </td>
                              <td className="py-2.5 px-3">
                                <span
                                  className={`inline-flex rounded-full border px-2 py-0.5 text-[11px] font-semibold ${exp.className}`}
                                >
                                  {exp.label}
                                </span>
                              </td>
                              <td className="py-2.5 px-3 font-mono">
                                {revealed !== undefined ? (
                                  <span className="rounded bg-amber-50 border border-amber-200 px-2 py-0.5 text-[#0F1E36] font-semibold">
                                    {revealed}
                                  </span>
                                ) : (
                                  <span className="text-slate-400 tracking-widest">
                                    ••••••••••••
                                  </span>
                                )}
                              </td>
                              <td className="py-2.5 pl-3 pr-3 text-right">
                                <button
                                  type="button"
                                  disabled={revealingId === entry.id}
                                  onClick={() =>
                                    void handleRevealSecret(entry.id)
                                  }
                                  className="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 px-2.5 py-1 text-[11px] font-semibold text-[#0F1E36] transition-colors"
                                >
                                  {revealed !== undefined ? (
                                    <>
                                      <EyeOff className="h-3.5 w-3.5 text-slate-500" />
                                      Gizle
                                    </>
                                  ) : (
                                    <>
                                      <Eye className="h-3.5 w-3.5 text-[#0D9488]" />
                                      {revealingId === entry.id
                                        ? "Açılıyor..."
                                        : "Şifreyi Göster (Denetimli)"}
                                    </>
                                  )}
                                </button>
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                )}
              </div>
            )}
          </div>

          {/* Section B: E-Tebligat Statutory Tracker (VUK md. 107/A) */}
          <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
            <div className="px-5 py-4 border-b border-slate-200">
              <h2 className="text-sm font-semibold text-[#0F1E36] flex items-center gap-2">
                <BellRing className="h-4 w-4 text-[#0D9488]" />
                E-Tebligat Kanuni Süre Takibi (VUK md. 107/A)
              </h2>
              <p className="text-xs text-slate-500 mt-0.5">
                Gönderim tarihinden itibaren +5 gün sonra tebliğ edilmiş sayılır
                ve +30 gün yasal itiraz / dava açma süresi otomatik hesaplanır.
              </p>
            </div>

            <div className="p-5 space-y-5">
              {canMutate && (
                <form
                  onSubmit={handleCreateENotification}
                  className="rounded-xl bg-slate-50 border border-slate-200 p-4 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-3 items-end"
                >
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Gönderen Kurum
                    </label>
                    <input
                      type="text"
                      required
                      value={newNotice.sender}
                      onChange={(e) =>
                        setNewNotice((p) => ({ ...p, sender: e.target.value }))
                      }
                      className="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div className="lg:col-span-2">
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Tebligat Konusu
                    </label>
                    <input
                      type="text"
                      required
                      value={newNotice.subject}
                      onChange={(e) =>
                        setNewNotice((p) => ({ ...p, subject: e.target.value }))
                      }
                      className="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Referans No
                    </label>
                    <input
                      type="text"
                      value={newNotice.reference_no}
                      onChange={(e) =>
                        setNewNotice((p) => ({
                          ...p,
                          reference_no: e.target.value,
                        }))
                      }
                      className="w-full rounded-lg border border-slate-200 bg-white px-2.5 py-1.5 text-xs font-mono text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div className="flex items-end gap-2">
                    <div className="flex-1 min-w-0">
                      <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                        Gönderim Tarihi
                      </label>
                      <input
                        type="date"
                        required
                        value={newNotice.sent_date}
                        onChange={(e) =>
                          setNewNotice((p) => ({
                            ...p,
                            sent_date: e.target.value,
                          }))
                        }
                        className="w-full rounded-lg border border-slate-200 bg-white px-2 py-1.5 text-xs font-mono text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                      />
                    </div>
                    <button
                      type="submit"
                      disabled={creatingNotice}
                      className="inline-flex items-center justify-center gap-1 rounded-lg bg-[#0F1E36] hover:bg-slate-800 disabled:opacity-60 px-3 py-1.5 text-xs font-semibold text-white shrink-0"
                    >
                      <Plus className="h-3.5 w-3.5" />
                      Kaydet
                    </button>
                  </div>
                </form>
              )}

              {eNotifications.length === 0 ? (
                <div className="py-6 text-center text-xs text-slate-500">
                  Henüz E-Tebligat kaydı eklenmemiş. Yukarıdaki formdan yeni bir
                  tebligat ekleyerek +5 gün tebliğ ve +30 gün itiraz süresini
                  otomatik hesaplayabilirsiniz.
                </div>
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left border-collapse text-xs">
                    <thead>
                      <tr className="border-b border-slate-200 bg-slate-50 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                        <th className="py-2.5 pl-3 pr-3">Kurum &amp; Konu</th>
                        <th className="py-2.5 px-3">Referans No</th>
                        <th className="py-2.5 px-3">Gönderim Tarihi</th>
                        <th className="py-2.5 px-3">Tebliğ Tarihi (+5 Gün)</th>
                        <th className="py-2.5 px-3">
                          İtiraz Son Günü (+30 Gün)
                        </th>
                        <th className="py-2.5 pl-3 pr-3 text-right">Durum</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                      {eNotifications.map((notice) => {
                        const badge = eNotificationStatusBadge(notice.status);
                        return (
                          <tr key={notice.id} className="hover:bg-slate-50/60">
                            <td className="py-2.5 pl-3 pr-3">
                              <div className="font-semibold text-[#0F1E36]">
                                {notice.sender}
                              </div>
                              <div className="text-[11px] text-slate-500 mt-0.5">
                                {notice.subject}
                              </div>
                            </td>
                            <td className="py-2.5 px-3 font-mono text-slate-600">
                              {notice.reference_no ?? "—"}
                            </td>
                            <td className="py-2.5 px-3 font-mono tabular-nums text-slate-700">
                              {notice.sent_date}
                            </td>
                            <td className="py-2.5 px-3 font-mono tabular-nums font-semibold text-[#0F766E]">
                              {notice.deemed_served_date}
                            </td>
                            <td className="py-2.5 px-3 font-mono tabular-nums font-bold text-red-700">
                              {notice.objection_deadline}
                            </td>
                            <td className="py-2.5 pl-3 pr-3 text-right">
                              <span
                                className={`inline-flex rounded-full border px-2 py-0.5 text-[11px] font-semibold ${badge.className}`}
                              >
                                {badge.label}
                              </span>
                            </td>
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
