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
  Sparkles,
  TrendingUp,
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
import CompanyModal from "@/components/CompanyModal";
import MerdibanBrand from "@/components/MerdibanBrand";
import Phase2Panel from "@/components/Phase2Panel";
import Phase3Panel from "@/components/Phase3Panel";
import VoucherReviewPanel from "@/components/VoucherReviewPanel";

type ActiveDashboardView =
  | "vouchers"
  | "bank"
  | "tax"
  | "vault"
  | "phase3"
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
    <div className="merdiban-panel-dark min-h-screen flex flex-col lg:flex-row bg-[#09090B] text-[#FAFAFA]">
      {/* Left Umbrel Charcoal Sidebar */}
      <aside className="lg:w-72 bg-[#121216] text-white flex flex-col shrink-0 border-r border-white/[0.08]">
        {/* Brand */}
        <div className="px-5 py-5 border-b border-white/[0.08] flex items-center justify-between">
          <MerdibanBrand subtitle="smmm ofis paneli" />
        </div>

        {/* Companies List */}
        <div className="px-4 pt-5 pb-3 flex-1 overflow-y-auto">
          <div className="flex items-center justify-between mb-2.5 px-1">
            <span className="text-[11px] font-medium uppercase tracking-widest text-[#71717A]">
              Mükellefler ({companies.length})
            </span>
            {session.role !== "ClientReadOnly" && (
              <button
                type="button"
                onClick={() =>
                  setModalState({ open: true, tab: "vergi", target: null })
                }
                className="inline-flex items-center gap-1 rounded-full bg-white hover:bg-zinc-200 px-2.5 py-1 text-[11px] font-semibold text-[#09090B] transition-colors"
              >
                <Plus className="h-3 w-3" />
                Yeni
              </button>
            )}
          </div>

          {loadingInit ? (
            <div className="px-2 py-4 text-xs text-[#71717A]">
              Yükleniyor...
            </div>
          ) : companies.length === 0 ? (
            <div className="rounded-xl bg-[#09090B] border border-white/[0.08] p-3.5 text-xs text-[#A1A1AA] leading-relaxed">
              Henüz mükellef eklenmedi. Yeni butonuna tıklayarak ilk mükellefinizi açabilirsiniz.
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
                        ? "bg-white/[0.08] border-white/[0.16] text-white"
                        : "bg-transparent border-transparent text-[#A1A1AA] hover:bg-white/[0.04] hover:text-white"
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
                      <div className="mt-1 flex items-center justify-between text-[11px] text-[#71717A] font-mono">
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
                        className="mr-1.5 rounded-lg p-1.5 text-[#71717A] hover:text-white hover:bg-white/[0.08] transition-colors shrink-0"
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
          <div className="mt-6 pt-4 border-t border-white/[0.08] space-y-1">
            <div className="px-1 mb-2 text-[11px] font-medium uppercase tracking-widest text-[#71717A]">
              Modüller
            </div>

            {[
              { id: "vouchers" as const, label: "Onay Kuyruğu", Icon: FileCheck2 },
              { id: "bank" as const, label: "Banka ve Mizan", Icon: Landmark },
              { id: "tax" as const, label: "Vergi Hesapları", Icon: Calculator },
              { id: "vault" as const, label: "Şifreli Kasa ve Tebligat", Icon: KeyRound },
              { id: "phase3" as const, label: "KDV İade ve Risk", Icon: TrendingUp },
            ].map(({ id, label, Icon }) => {
              const isActive = activeView === id;
              return (
                <button
                  key={id}
                  type="button"
                  onClick={() => setActiveView(id)}
                  className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                    isActive
                      ? "bg-white text-[#09090B] font-semibold"
                      : "text-[#A1A1AA] hover:bg-white/[0.05] hover:text-white"
                  }`}
                >
                  <span className="inline-flex items-center gap-2.5">
                    <Icon
                      className={`h-4 w-4 ${
                        isActive ? "text-[#09090B]" : "text-[#71717A]"
                      }`}
                    />
                    {label}
                  </span>
                </button>
              );
            })}

            {session.role !== "ClientReadOnly" && (
              <button
                type="button"
                onClick={() => setActiveView("audit")}
                className={`w-full flex items-center justify-between rounded-xl px-3 py-2 text-xs font-medium transition-colors ${
                  activeView === "audit"
                    ? "bg-white text-[#09090B] font-semibold"
                    : "text-[#A1A1AA] hover:bg-white/[0.05] hover:text-white"
                }`}
              >
                <span className="inline-flex items-center gap-2.5">
                  <ClipboardList
                    className={`h-4 w-4 ${
                      activeView === "audit" ? "text-[#09090B]" : "text-[#71717A]"
                    }`}
                  />
                  Denetim İzi
                </span>
                <span
                  className={`font-mono text-[11px] px-1.5 py-0.5 rounded-full ${
                    activeView === "audit"
                      ? "bg-[#09090B]/10 text-[#09090B]"
                      : "bg-white/[0.08] text-[#A1A1AA]"
                  }`}
                >
                  {auditLogs.length}
                </span>
              </button>
            )}
          </div>

          {session.role !== "ClientReadOnly" && (
            <div className="mt-5 pt-4 border-t border-white/[0.08]">
              <button
                type="button"
                disabled={demoBusy}
                onClick={handleOneClickDemo}
                className="w-full inline-flex items-center justify-center gap-2 rounded-full border border-white/[0.10] bg-[#09090B] hover:bg-white/[0.06] disabled:opacity-60 px-3.5 py-2 text-[11px] font-medium text-[#A1A1AA] hover:text-white transition-colors"
              >
                <Sparkles className="h-3.5 w-3.5 shrink-0" />
                <span>{demoBusy ? "Hazırlanıyor..." : "Örnek Veri Yükle"}</span>
              </button>
            </div>
          )}
        </div>

        {/* Kota Durumu Card */}
        {billing && (
          <div className="p-4 border-t border-white/[0.08] bg-[#0D0D11]">
            <div className="flex items-center justify-between mb-2.5">
              <span className="inline-flex items-center gap-1.5 text-[11px] font-medium uppercase tracking-widest text-[#71717A]">
                <Gauge className="h-3.5 w-3.5 text-[#A1A1AA]" />
                Kota Durumu
              </span>
              <span className="rounded-full border border-white/[0.12] bg-[#121216] px-2.5 py-0.5 text-[11px] font-medium text-white">
                {billing.plan_limits.tier}
              </span>
            </div>

            <div className="space-y-2 text-[11px] text-[#A1A1AA]">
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
                  <span>Aylık Belge Okuma</span>
                  <span className="font-mono tabular-nums text-white">
                    {billing.usage.monthly_ocr_used} /{" "}
                    {billing.plan_limits.monthly_ocr_limit}
                  </span>
                </div>
                <div className="h-1.5 w-full rounded-full bg-white/[0.08] overflow-hidden">
                  <div
                    className="h-full rounded-full bg-white transition-all"
                    style={{ width: `${ocrPercent}%` }}
                  />
                </div>
              </div>
              <div className="flex items-center justify-between pt-1.5 border-t border-white/[0.08]">
                <span>e-Fatura ZIP</span>
                <span className="font-mono tabular-nums text-[#10B981]">
                  {billing.usage.monthly_deterministic_docs} (Sınırsız)
                </span>
              </div>
            </div>
          </div>
        )}
      </aside>

      {/* Main Content Area */}
      <div className="flex-1 flex flex-col min-w-0 bg-[#09090B]">
        {/* Top Umbrel Bar */}
        <header className="sticky top-0 z-20 bg-[#09090B]/90 backdrop-blur-md border-b border-white/[0.08] px-6 py-3.5 flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <span className="h-2 w-2 rounded-full bg-[#10B981]" />
            <span className="text-sm font-semibold text-white tracking-tight">
              {activeView === "audit"
                ? "Ofis Denetim İzi"
                : activeView === "bank"
                  ? "Banka Ekstresi ve Mizan"
                  : activeView === "tax"
                    ? "Vergi Hesapları"
                    : activeView === "vault"
                      ? "Şifreli Kasa ve E-Tebligat"
                      : activeView === "phase3"
                        ? "KDV İade, Risk ve Vergi Simülatörü"
                        : "SMMM Onay Masası"}
            </span>
          </div>

          <div className="flex items-center gap-2.5">
            <div className="hidden sm:flex items-center gap-2 text-xs text-[#A1A1AA] bg-[#121216] border border-white/[0.08] px-3.5 py-1.5 rounded-full">
              <span className="font-medium text-white">{session.email}</span>
              <span className="text-white/20">•</span>
              <span className="text-[#10B981] font-medium">
                {roleLabelTr(session.role)}
              </span>
            </div>

            <button
              type="button"
              onClick={refreshAll}
              className="inline-flex items-center gap-1.5 rounded-full border border-white/[0.12] bg-[#121216] hover:bg-white/[0.08] px-3.5 py-1.5 text-xs font-medium text-white transition-colors"
              title="Verileri Yenile"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              Yenile
            </button>

            <button
              type="button"
              onClick={onLogout}
              className="inline-flex items-center gap-1.5 rounded-full border border-white/[0.12] bg-[#121216] hover:bg-rose-500/15 hover:text-rose-300 hover:border-rose-500/30 px-3.5 py-1.5 text-xs font-medium text-[#A1A1AA] transition-colors"
            >
              <LogOut className="h-3.5 w-3.5" />
              Çıkış
            </button>
          </div>
        </header>

        {/* Main Body */}
        <main className="flex-1 p-6 max-w-6xl w-full mx-auto">
          {error && (
            <div className="mb-5 flex items-start gap-2.5 rounded-xl bg-rose-500/10 border border-rose-500/25 px-4 py-3 text-sm text-rose-300">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-rose-400" />
              <span>{error}</span>
            </div>
          )}

          {activeView === "audit" ? (
            <div className="bg-[#121216] rounded-2xl border border-white/[0.08] overflow-hidden">
              <div className="px-5 py-4 border-b border-white/[0.08] flex items-center justify-between">
                <div>
                  <h2 className="text-base font-semibold text-white">
                    Ofis Denetim İzi
                  </h2>
                  <p className="text-xs text-[#A1A1AA] mt-0.5">
                    Fiş onaylama, taslağa geri alma ve dışa aktarım işlemleri otomatik kaydedilir
                  </p>
                </div>
              </div>
              {auditLogs.length === 0 ? (
                <div className="p-10 text-center text-sm text-[#A1A1AA]">
                  Henüz denetim kaydı oluşmadı
                </div>
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left border-collapse text-xs">
                    <thead>
                      <tr className="border-b border-white/[0.08] bg-[#0D0D11] text-[11px] font-medium uppercase tracking-wider text-[#71717A]">
                        <th className="py-2.5 pl-5 pr-3">Zaman</th>
                        <th className="py-2.5 px-3">İşlem</th>
                        <th className="py-2.5 px-3">Kayıt ID</th>
                        <th className="py-2.5 pl-3 pr-5">Kullanıcı ID</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-white/[0.06]">
                      {[...auditLogs].reverse().map((log) => (
                        <tr key={log.id} className="hover:bg-white/[0.03]">
                          <td className="py-2.5 pl-5 pr-3 font-mono text-[#D4D4D8]">
                            {new Date(log.created_at).toLocaleString("tr-TR")}
                          </td>
                          <td className="py-2.5 px-3">
                            <span className="inline-flex rounded-full bg-white/[0.06] border border-white/[0.10] px-2.5 py-0.5 font-mono text-[11px] font-medium text-white">
                              {log.action}
                            </span>
                          </td>
                          <td className="py-2.5 px-3 font-mono text-[#A1A1AA]">
                            {log.entity_id}
                          </td>
                          <td className="py-2.5 pl-3 pr-5 font-mono text-[#71717A]">
                            {log.actor_user_id}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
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
            <div className="bg-[#121216] rounded-2xl border border-white/[0.08] p-10 text-center max-w-xl mx-auto mt-8">
              <div className="h-12 w-12 rounded-2xl bg-[#18181D] border border-white/[0.08] flex items-center justify-center mx-auto mb-4">
                <Building2 className="h-6 w-6 text-white" />
              </div>
              <h2 className="text-lg font-semibold text-white">
                İlk mükellefinizi açın
              </h2>
              <p className="mt-2 text-sm text-[#A1A1AA] leading-relaxed">
                Vergi levhası metnini yapıştırarak yeni mükellef oluşturun veya örnek verilerle paneli hemen deneyin
              </p>
              <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
                <button
                  type="button"
                  onClick={() =>
                    setModalState({ open: true, tab: "vergi", target: null })
                  }
                  className="inline-flex items-center gap-2 rounded-full bg-white hover:bg-zinc-200 px-5 py-2.5 text-sm font-semibold text-[#09090B] transition-colors"
                >
                  <Plus className="h-4 w-4" />
                  Mükellef Ekle
                </button>
                <button
                  type="button"
                  disabled={demoBusy}
                  onClick={handleOneClickDemo}
                  className="inline-flex items-center gap-2 rounded-full border border-white/[0.12] bg-[#09090B] hover:bg-white/[0.06] disabled:opacity-60 px-5 py-2.5 text-sm font-medium text-white transition-colors"
                >
                  <Sparkles className="h-4 w-4" />
                  {demoBusy ? "Hazırlanıyor..." : "Örnek Veri Yükle"}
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
