"use client";

import React, { useCallback, useEffect, useState } from "react";
import {
  AlertCircle,
  Building2,
  Calculator,
  ClipboardList,
  FileCheck2,
  Gauge,
  KeyRound,
  Landmark,
  LogOut,
  Plus,
  RefreshCw,
  Settings2,
  ShieldCheck,
  Sparkles,
  TrendingUp,
  UserCheck,
} from "lucide-react";
import {
  ApiClientError,
  AuditLogEntry,
  BillingStatusResponse,
  BookType,
  buildSampleFuelUblXml,
  CompanyAccount,
  CompanyRecord,
  createCompanyFromVergiLevhasi,
  getBillingStatus,
  importLucaAccounts,
  JournalEntry,
  listAuditLogs,
  listCompanies,
  listCompanyAccounts,
  listSingleEntry,
  listVouchers,
  roleLabelTr,
  SAMPLE_LUCA_CSV,
  SAMPLE_VERGI_LEVHASI,
  SingleEntryResponse,
  uploadDocument,
} from "@/lib/api";
import { AuthSession } from "@/components/LoginView";
import AdminApplicationsPanel from "@/components/AdminApplicationsPanel";
import CompanyModal from "@/components/CompanyModal";
import Phase2Panel from "@/components/Phase2Panel";
import Phase3Panel from "@/components/Phase3Panel";
import VoucherReviewPanel from "@/components/VoucherReviewPanel";

type ActiveDashboardView =
  | "vouchers"
  | "bank"
  | "tax"
  | "vault"
  | "phase3"
  | "applications"
  | "audit";

interface DashboardViewProps {
  session: AuthSession;
  onLogout: () => void;
}

export default function DashboardView({
  session,
  onLogout,
}: DashboardViewProps) {
  const [billing, setBilling] = useState<BillingStatusResponse | null>(null);
  const [companies, setCompanies] = useState<CompanyRecord[]>([]);
  const [selectedCompanyId, setSelectedCompanyId] = useState<string | null>(
    null
  );
  const [accounts, setAccounts] = useState<CompanyAccount[]>([]);
  const [vouchers, setVouchers] = useState<JournalEntry[]>([]);
  const [singleEntry, setSingleEntry] = useState<SingleEntryResponse | null>(
    null
  );
  const [auditLogs, setAuditLogs] = useState<AuditLogEntry[]>([]);

  const [activeView, setActiveView] = useState<ActiveDashboardView>(
    "vouchers"
  );
  const [loadingInit, setLoadingInit] = useState(true);
  const [loadingCompanyData, setLoadingCompanyData] = useState(false);
  const [demoBusy, setDemoBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const [modalState, setModalState] = useState<{
    open: boolean;
    tab: "vergi" | "edit" | "luca";
    target: CompanyRecord | null;
  }>({ open: false, tab: "vergi", target: null });

  const selectedCompany =
    companies.find((c) => c.id === selectedCompanyId) ?? null;

  const loadWorkspace = useCallback(async () => {
    setError(null);
    try {
      const [billingResp, companiesResp] = await Promise.all([
        getBillingStatus(session.token),
        listCompanies(session.token),
      ]);
      setBilling(billingResp);
      setCompanies(companiesResp);
      setSelectedCompanyId((prev) => {
        if (prev && companiesResp.some((c) => c.id === prev)) return prev;
        return companiesResp[0]?.id ?? null;
      });

      if (session.role !== "ClientReadOnly") {
        const logs = await listAuditLogs(session.token);
        setAuditLogs(logs);
      }
    } catch (err) {
      if (
        err instanceof ApiClientError &&
        (err.status === 401 ||
          (err.status === 404 &&
            err.message.toLowerCase().includes("tenant not found")))
      ) {
        onLogout();
        return;
      }
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Ofis verileri yüklenemedi."
      );
    } finally {
      setLoadingInit(false);
    }
  }, [session.token, session.role, onLogout]);

  const loadCompanyDetails = useCallback(
    async (companyId: string, bookType: BookType) => {
      setLoadingCompanyData(true);
      try {
        if (bookType !== "Bilanco") {
          const [accResp, voucherResp, singleEntryResp] = await Promise.all([
            listCompanyAccounts(session.token, companyId),
            listVouchers(session.token, companyId),
            listSingleEntry(session.token, companyId),
          ]);
          setAccounts(accResp);
          setVouchers(voucherResp);
          setSingleEntry(singleEntryResp);
        } else {
          const [accResp, voucherResp] = await Promise.all([
            listCompanyAccounts(session.token, companyId),
            listVouchers(session.token, companyId),
          ]);
          setAccounts(accResp);
          setVouchers(voucherResp);
          setSingleEntry(null);
        }
      } catch (err) {
        setError(
          err instanceof ApiClientError
            ? err.message
            : "Mükellef fişleri yüklenemedi."
        );
      } finally {
        setLoadingCompanyData(false);
      }
    },
    [session.token]
  );

  useEffect(() => {
    void loadWorkspace();
  }, [loadWorkspace]);

  const selectedBookType = selectedCompany?.profile.book_type ?? null;

  useEffect(() => {
    if (selectedCompanyId && selectedBookType) {
      void loadCompanyDetails(selectedCompanyId, selectedBookType);
    } else {
      setAccounts([]);
      setVouchers([]);
      setSingleEntry(null);
    }
  }, [selectedCompanyId, selectedBookType, loadCompanyDetails]);

  async function refreshAll() {
    await loadWorkspace();
    if (selectedCompanyId && selectedBookType) {
      await loadCompanyDetails(selectedCompanyId, selectedBookType);
    }
  }

  /**
   * 1-click end-to-end demo: creates MUHASİP BİLİŞİM LTD. ŞTİ. from Vergi Levhası
   * (if not already present), imports Luca CSV accounts, and uploads a fresh Shell fuel UBL-TR XML.
   */
  async function handleOneClickDemo() {
    setError(null);
    setDemoBusy(true);
    try {
      let target = companies.find((c) => c.profile.vkn === "4810058590") ?? null;

      if (!target) {
        target = await createCompanyFromVergiLevhasi(session.token, {
          text: SAMPLE_VERGI_LEVHASI,
          book_type: "Bilanco",
          fleet_type: "PassengerOnly",
          kkeg_policy: "SubAccount770",
          is_edefter_subject: false,
        });
      }

      await importLucaAccounts(session.token, target.id, SAMPLE_LUCA_CSV);

      const taxId = target.profile.vkn ?? target.profile.tckn ?? "4810058590";
      const { filename, xml } = buildSampleFuelUblXml(taxId, target.title);
      await uploadDocument(session.token, target.id, filename, xml);

      setSelectedCompanyId(target.id);
      setActiveView("vouchers");
      await loadWorkspace();
      await loadCompanyDetails(target.id, target.profile.book_type);
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Örnek demo akışı çalıştırılırken hata oluştu."
      );
    } finally {
      setDemoBusy(false);
    }
  }

  const ocrPercent = billing
    ? Math.min(
        100,
        Math.round(
          (billing.usage.monthly_ocr_used /
            Math.max(1, billing.plan_limits.monthly_ocr_limit)) *
            100
        )
      )
    : 0;

  return (
    <div className="min-h-screen flex flex-col lg:flex-row bg-[#F8FAFC]">
      {/* Left Deep Navy Sidebar */}
      <aside className="lg:w-72 bg-[#0F1E36] text-white flex flex-col shrink-0 border-r border-slate-800">
        {/* Brand */}
        <div className="px-5 py-5 border-b border-white/10 flex items-center gap-3">
          <div className="h-9 w-9 rounded-xl bg-gradient-to-br from-[#C89B3C] to-[#9A7222] flex items-center justify-center shrink-0">
            <Landmark className="h-5 w-5 text-[#0A1628]" />
          </div>
          <div>
            <div className="text-base font-bold tracking-wide leading-none">
              MERDİBAN
            </div>
            <div className="text-[11px] text-[#E6C77E] mt-1">
              SMMM Ofis Paneli
            </div>
          </div>
        </div>

        {/* Quick 1-Click Demo CTA */}
        {session.role !== "ClientReadOnly" && (
          <div className="px-4 pt-4">
            <button
              type="button"
              disabled={demoBusy}
              onClick={handleOneClickDemo}
              className="w-full inline-flex items-center justify-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#14B8A6] disabled:opacity-60 px-3.5 py-2.5 text-xs font-semibold text-white transition-colors shadow-sm"
            >
              <Sparkles className="h-4 w-4 shrink-0" />
              <span>
                {demoBusy
                  ? "Demo Hazırlanıyor..."
                  : "Örnek Vergi Levhası & Fatura Doldur"}
              </span>
            </button>
          </div>
        )}

        {/* Companies List */}
        <div className="px-4 pt-5 pb-3 flex-1 overflow-y-auto">
          <div className="flex items-center justify-between mb-2.5 px-1">
            <span className="text-[11px] font-semibold uppercase tracking-wider text-slate-400">
              Mükellefler ({companies.length})
            </span>
            {session.role !== "ClientReadOnly" && (
              <button
                type="button"
                onClick={() =>
                  setModalState({ open: true, tab: "vergi", target: null })
                }
                className="inline-flex items-center gap-1 rounded-lg bg-white/10 hover:bg-white/15 px-2 py-1 text-[11px] font-medium text-teal-200 transition-colors"
              >
                <Plus className="h-3.5 w-3.5" />
                Yeni
              </button>
            )}
          </div>

          {loadingInit ? (
            <div className="px-2 py-4 text-xs text-slate-400">
              Yükleniyor...
            </div>
          ) : companies.length === 0 ? (
            <div className="rounded-xl bg-white/5 border border-white/10 p-3.5 text-xs text-slate-300 leading-relaxed">
              Henüz mükellef eklenmemiş. Yukarıdaki{" "}
              <strong className="text-teal-300">
                Örnek Vergi Levhası &amp; Fatura Doldur
              </strong>{" "}
              butonuna tıklayarak 10 saniyede test edebilirsiniz.
            </div>
          ) : (
            <div className="space-y-1.5">
              {companies.map((c) => {
                const isSelected = c.id === selectedCompanyId;
                return (
                  <div
                    key={c.id}
                    className={`group flex items-center gap-1 rounded-xl border transition-colors ${
                      isSelected
                        ? "bg-white/12 border-teal-400/50 text-white"
                        : "bg-transparent border-transparent text-slate-300 hover:bg-white/5 hover:text-white"
                    }`}
                  >
                    <button
                      type="button"
                      onClick={() => {
                        setSelectedCompanyId(c.id);
                        if (activeView === "audit") {
                          setActiveView("vouchers");
                        }
                      }}
                      className="flex-1 min-w-0 text-left px-3 py-2.5"
                    >
                      <div className="text-xs font-semibold truncate">
                        {c.title}
                      </div>
                      <div className="mt-1 flex items-center justify-between text-[11px] text-slate-400 font-mono">
                        <span>{c.profile.vkn ?? c.profile.tckn}</span>
                        <span>{c.profile.primary_nace}</span>
                      </div>
                    </button>
                    {session.role !== "ClientReadOnly" && (
                      <button
                        type="button"
                        onClick={() =>
                          setModalState({
                            open: true,
                            tab: "edit",
                            target: c,
                          })
                        }
                        title="Mükellef Bilgilerini Düzenle"
                        className="mr-1.5 rounded-lg p-1.5 text-slate-400 hover:text-teal-200 hover:bg-white/10 transition-colors shrink-0"
                      >
                        <Settings2 className="h-3.5 w-3.5" />
                      </button>
                    )}
                  </div>
                );
              })}
            </div>
          )}

          {/* Executive Module Navigation */}
          <div className="mt-6 pt-4 border-t border-white/10 space-y-1">
            <div className="px-1 mb-2 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
              Modüller
            </div>

            <button
              type="button"
              onClick={() => setActiveView("vouchers")}
              className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                activeView === "vouchers"
                  ? "bg-white/12 text-white"
                  : "text-slate-300 hover:bg-white/5 hover:text-white"
              }`}
            >
              <span className="inline-flex items-center gap-2">
                <FileCheck2 className="h-4 w-4 text-teal-300" />
                SMMM Onay Kuyruğu
              </span>
            </button>

            <button
              type="button"
              onClick={() => setActiveView("bank")}
              className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                activeView === "bank"
                  ? "bg-white/12 text-white"
                  : "text-slate-300 hover:bg-white/5 hover:text-white"
              }`}
            >
              <span className="inline-flex items-center gap-2">
                <Landmark className="h-4 w-4 text-teal-300" />
                Banka &amp; Mizan
              </span>
            </button>

            <button
              type="button"
              onClick={() => setActiveView("tax")}
              className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                activeView === "tax"
                  ? "bg-white/12 text-white"
                  : "text-slate-300 hover:bg-white/5 hover:text-white"
              }`}
            >
              <span className="inline-flex items-center gap-2">
                <Calculator className="h-4 w-4 text-teal-300" />
                Vergi Hesapları (FGK/KV)
              </span>
            </button>

            <button
              type="button"
              onClick={() => setActiveView("vault")}
              className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                activeView === "vault"
                  ? "bg-white/12 text-white"
                  : "text-slate-300 hover:bg-white/5 hover:text-white"
              }`}
            >
              <span className="inline-flex items-center gap-2">
                <KeyRound className="h-4 w-4 text-teal-300" />
                Şifreli Kasa &amp; E-Tebligat
              </span>
            </button>

            <button
              type="button"
              onClick={() => setActiveView("phase3")}
              className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                activeView === "phase3"
                  ? "bg-white/12 text-white"
                  : "text-slate-300 hover:bg-white/5 hover:text-white"
              }`}
            >
              <span className="inline-flex items-center gap-2">
                <TrendingUp className="h-4 w-4 text-teal-300" />
                KDV İade, Risk &amp; Simülatör
              </span>
            </button>

            {session.role === "OfficeOwner" && (
              <button
                type="button"
                onClick={() => setActiveView("applications")}
                className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                  activeView === "applications"
                    ? "bg-white/12 text-white"
                    : "text-slate-300 hover:bg-white/5 hover:text-white"
                }`}
              >
                <span className="inline-flex items-center gap-2">
                  <UserCheck className="h-4 w-4 text-[#E6C77E]" />
                  Başvuru &amp; Ödeme Onayları
                </span>
              </button>
            )}

            {session.role !== "ClientReadOnly" && (
              <button
                type="button"
                onClick={() => setActiveView("audit")}
                className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                  activeView === "audit"
                    ? "bg-white/12 text-white"
                    : "text-slate-300 hover:bg-white/5 hover:text-white"
                }`}
              >
                <span className="inline-flex items-center gap-2">
                  <ClipboardList className="h-4 w-4 text-teal-300" />
                  Denetim İzi (Audit Log)
                </span>
                <span className="font-mono text-[11px] bg-white/10 px-1.5 py-0.5 rounded">
                  {auditLogs.length}
                </span>
              </button>
            )}
          </div>
        </div>

        {/* Kota Durumu Card */}
        {billing && (
          <div className="p-4 border-t border-white/10 bg-[#091324]/70">
            <div className="flex items-center justify-between mb-2">
              <span className="inline-flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-slate-300">
                <Gauge className="h-3.5 w-3.5 text-[#14B8A6]" />
                Kota Durumu
              </span>
              <span className="rounded-md bg-teal-500/20 border border-teal-400/30 px-2 py-0.5 text-[11px] font-semibold text-teal-200">
                {billing.plan_limits.tier}
              </span>
            </div>

            <div className="space-y-2 text-[11px] text-slate-300">
              <div className="flex items-center justify-between">
                <span>Mükellef</span>
                <span className="font-mono tabular-nums text-white">
                  {billing.usage.active_companies} /{" "}
                  {billing.plan_limits.max_companies}
                </span>
              </div>
              <div className="flex items-center justify-between">
                <span>Kullanıcı</span>
                <span className="font-mono tabular-nums text-white">
                  {billing.usage.active_users} / {billing.plan_limits.max_users}
                </span>
              </div>
              <div>
                <div className="flex items-center justify-between mb-1">
                  <span>Aylık OCR</span>
                  <span className="font-mono tabular-nums text-white">
                    {billing.usage.monthly_ocr_used} /{" "}
                    {billing.plan_limits.monthly_ocr_limit}
                  </span>
                </div>
                <div className="h-1.5 w-full rounded-full bg-white/10 overflow-hidden">
                  <div
                    className="h-full rounded-full bg-[#14B8A6] transition-all"
                    style={{ width: `${ocrPercent}%` }}
                  />
                </div>
              </div>
              <div className="flex items-center justify-between pt-1 border-t border-white/10">
                <span>Katman 1 (XML/ZIP)</span>
                <span className="font-mono tabular-nums text-teal-300">
                  {billing.usage.monthly_deterministic_docs} (Sınırsız)
                </span>
              </div>
            </div>
          </div>
        )}
      </aside>

      {/* Main Content Area */}
      <div className="flex-1 flex flex-col min-w-0">
        {/* Top Executive Bar */}
        <header className="bg-white border-b border-slate-200 px-6 py-3.5 flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <ShieldCheck className="h-5 w-5 text-[#0D9488]" />
            <span className="text-sm font-semibold text-[#0F1E36]">
              {activeView === "audit"
                ? "Ofis Denetim İzi"
                : activeView === "bank"
                  ? "Banka Ekstresi & Canlı Kümülatif Mizan"
                  : activeView === "tax"
                    ? "Vergi Hesapları (FGK %10 & Yurt İçi Asgari KV %10)"
                    : activeView === "vault"
                      ? "Şifreli Portal Kasası (AES-256) & E-Tebligat Takip"
                      : activeView === "phase3"
                        ? "KDV İade (.xlsx), 100/131 Adat Risk, SGK Teşvik & Vergi Simülatörü"
                        : "SMMM Ön Muhasebe & Onay Masası"}
            </span>
          </div>

          <div className="flex items-center gap-3">
            <div className="hidden sm:flex items-center gap-2 text-xs text-slate-600 bg-slate-100 px-3 py-1.5 rounded-xl">
              <span className="font-medium text-[#0F1E36]">
                {session.email}
              </span>
              <span className="text-slate-400">•</span>
              <span className="text-[#0F766E] font-semibold">
                {roleLabelTr(session.role)}
              </span>
            </div>

            <button
              type="button"
              onClick={refreshAll}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-medium text-slate-700 transition-colors"
              title="Verileri Yenile"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              Yenile
            </button>

            <button
              type="button"
              onClick={onLogout}
              className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 bg-white hover:bg-red-50 hover:text-red-700 hover:border-red-200 px-3 py-1.5 text-xs font-medium text-slate-700 transition-colors"
            >
              <LogOut className="h-3.5 w-3.5" />
              Çıkış
            </button>
          </div>
        </header>

        {/* Main Body */}
        <main className="flex-1 p-6 max-w-6xl w-full mx-auto">
          {error && (
            <div className="mb-5 flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{error}</span>
            </div>
          )}

          {activeView === "audit" ? (
            <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
              <div className="px-5 py-4 border-b border-slate-200 flex items-center justify-between">
                <div>
                  <h2 className="text-base font-semibold text-[#0F1E36]">
                    Değiştirilemez Ofis Denetim İzi (PII İçermez)
                  </h2>
                  <p className="text-xs text-slate-500 mt-0.5">
                    Fiş onaylama, taslağa geri alma ve Luca aktarım işlemleri
                    otomatik kaydedilir.
                  </p>
                </div>
              </div>
              {auditLogs.length === 0 ? (
                <div className="p-10 text-center text-sm text-slate-500">
                  Henüz denetim kaydı oluşmadı. Bir fişi onayladığınızda veya
                  Luca&apos;ya aktardığınızda burada görünecektir.
                </div>
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left border-collapse text-xs">
                    <thead>
                      <tr className="border-b border-slate-200 bg-slate-50 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                        <th className="py-2.5 pl-5 pr-3">Zaman (UTC)</th>
                        <th className="py-2.5 px-3">İşlem</th>
                        <th className="py-2.5 px-3">Kayıt ID</th>
                        <th className="py-2.5 pl-3 pr-5">Kullanıcı ID</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                      {[...auditLogs].reverse().map((log) => (
                        <tr key={log.id} className="hover:bg-slate-50/70">
                          <td className="py-2.5 pl-5 pr-3 font-mono text-slate-600">
                            {new Date(log.created_at).toLocaleString("tr-TR")}
                          </td>
                          <td className="py-2.5 px-3">
                            <span className="inline-flex rounded-md bg-teal-50 border border-teal-200 px-2 py-0.5 font-mono text-[11px] font-semibold text-[#0F766E]">
                              {log.action}
                            </span>
                          </td>
                          <td className="py-2.5 px-3 font-mono text-slate-600">
                            {log.entity_id}
                          </td>
                          <td className="py-2.5 pl-3 pr-5 font-mono text-slate-500">
                            {log.actor_user_id}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          ) : activeView === "applications" &&
            session.role === "OfficeOwner" ? (
            <AdminApplicationsPanel token={session.token} />
          ) : selectedCompany && activeView === "phase3" ? (
            <Phase3Panel
              key={selectedCompany.id}
              token={session.token}
              role={session.role}
              company={selectedCompany}
              onDataChanged={refreshAll}
            />
          ) : selectedCompany &&
            (activeView === "bank" ||
              activeView === "tax" ||
              activeView === "vault") ? (
            <Phase2Panel
              key={selectedCompany.id}
              token={session.token}
              role={session.role}
              company={selectedCompany}
              activeTab={activeView}
              onTabChange={(tab) => setActiveView(tab)}
              onDataChanged={refreshAll}
            />
          ) : selectedCompany ? (
            <VoucherReviewPanel
              key={selectedCompany.id}
              token={session.token}
              role={session.role}
              company={selectedCompany}
              accounts={accounts}
              vouchers={vouchers}
              singleEntry={singleEntry}
              loading={loadingCompanyData}
              onOpenLucaModal={() =>
                setModalState({
                  open: true,
                  tab: "luca",
                  target: selectedCompany,
                })
              }
              onOpenEditModal={() =>
                setModalState({
                  open: true,
                  tab: "edit",
                  target: selectedCompany,
                })
              }
              onDataChanged={refreshAll}
            />
          ) : (
            <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-10 text-center max-w-xl mx-auto mt-8">
              <div className="h-12 w-12 rounded-2xl bg-teal-50 border border-teal-200 flex items-center justify-center mx-auto mb-4">
                <Building2 className="h-6 w-6 text-[#0D9488]" />
              </div>
              <h2 className="text-lg font-semibold text-[#0F1E36]">
                İlk Mükellefinizi Açın
              </h2>
              <p className="mt-2 text-sm text-slate-500 leading-relaxed">
                GİB Vergi Levhası metnini yapıştırarak mükellef oluşturun veya
                tek tıkla hazır demo verilerini (Vergi Levhası + Luca Hesap
                Planı + Shell Akaryakıt e-Faturası) yükleyin.
              </p>
              <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
                <button
                  type="button"
                  disabled={demoBusy}
                  onClick={handleOneClickDemo}
                  className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-5 py-2.5 text-sm font-semibold text-white transition-colors shadow-sm"
                >
                  <Sparkles className="h-4 w-4" />
                  {demoBusy
                    ? "Demo Hazırlanıyor..."
                    : "Örnek Vergi Levhası & Fatura Doldur"}
                </button>
                <button
                  type="button"
                  onClick={() =>
                    setModalState({ open: true, tab: "vergi", target: null })
                  }
                  className="inline-flex items-center gap-2 rounded-xl border border-slate-300 bg-white hover:bg-slate-50 px-5 py-2.5 text-sm font-semibold text-[#0F1E36] transition-colors"
                >
                  <Plus className="h-4 w-4" />
                  Vergi Levhası ile Aç
                </button>
              </div>
            </div>
          )}
        </main>
      </div>

      {/* Company & Luca Modal */}
      {modalState.open && (
        <CompanyModal
          token={session.token}
          initialTab={modalState.tab}
          targetCompany={modalState.target}
          accounts={
            modalState.target?.id === selectedCompanyId ? accounts : []
          }
          onClose={() =>
            setModalState({ open: false, tab: "vergi", target: null })
          }
          onCompanyCreated={(company) => {
            setCompanies((prev) => [...prev, company]);
            setSelectedCompanyId(company.id);
            void loadWorkspace();
          }}
          onCompanyUpdated={(updated) => {
            setCompanies((prev) =>
              prev.map((c) => (c.id === updated.id ? updated : c))
            );
            void loadWorkspace();
          }}
          onCompanyDeleted={(deletedId) => {
            setCompanies((prev) => {
              const remaining = prev.filter((c) => c.id !== deletedId);
              if (selectedCompanyId === deletedId) {
                setSelectedCompanyId(remaining[0]?.id ?? null);
              }
              return remaining;
            });
            void loadWorkspace();
          }}
          onLucaImported={async (companyId) => {
            const target = companies.find((c) => c.id === companyId);
            await loadCompanyDetails(
              companyId,
              target?.profile.book_type ?? "Bilanco"
            );
          }}
        />
      )}
    </div>
  );
}
