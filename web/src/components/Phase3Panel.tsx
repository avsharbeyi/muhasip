"use client";

import React, { useCallback, useEffect, useState } from "react";
import {
  AlertCircle,
  AlertTriangle,
  Building2,
  Calculator,
  Car,
  CheckCircle2,
  Download,
  FileSpreadsheet,
  Info,
  Plus,
  RefreshCw,
  Scale,
  ShieldAlert,
  Sparkles,
  Trash2,
  TrendingUp,
  Users,
} from "lucide-react";
import {
  analyzeFinancialRisks,
  analyzeSgkIncentives,
  ApiClientError,
  canApproveOrExport,
  CarPurchaseOptionSummary,
  CarPurchaseSimulation,
  CompanyRecord,
  EntityComparisonSimulation,
  exportKdvIadeXlsx,
  FinancialRiskReport,
  formatTry,
  getTrialBalance,
  KdvIadeExportResult,
  KdvIadeKind,
  parseDecimalToKurus,
  RiskAdatRequest,
  Role,
  SgkEmployeeInput,
  SgkIncentiveReport,
  simulatePassengerCar,
  simulateSahisVsLtd,
  TrialBalanceRow,
} from "@/lib/api";

export type Phase3SubTab = "kdv" | "risk" | "sgk" | "simulator";

interface Phase3PanelProps {
  token: string;
  role: Role;
  company: CompanyRecord;
  onDataChanged: () => Promise<void>;
}

interface EditableSgkEmployee extends SgkEmployeeInput {
  localId: string;
}

const DEFAULT_SGK_EMPLOYEES: EditableSgkEmployee[] = [
  {
    localId: "emp-1",
    full_name: "Elif Kaya",
    gross_wage_try: "42000,00",
    is_manufacturing_sector: false,
    is_additional_hire_6111: true,
    is_young_or_female: true,
  },
  {
    localId: "emp-2",
    full_name: "Mehmet Demir",
    gross_wage_try: "55000,00",
    is_manufacturing_sector: true,
    is_additional_hire_6111: false,
    is_young_or_female: false,
  },
  {
    localId: "emp-3",
    full_name: "Ahmet Yılmaz",
    gross_wage_try: "48000,00",
    is_manufacturing_sector: false,
    is_additional_hire_6111: false,
    is_young_or_female: false,
  },
];

const MONTHS_TR = [
  { value: 1, label: "1 - Ocak (12 ay kıst)" },
  { value: 2, label: "2 - Şubat (11 ay kıst)" },
  { value: 3, label: "3 - Mart (10 ay kıst)" },
  { value: 4, label: "4 - Nisan (9 ay kıst)" },
  { value: 5, label: "5 - Mayıs (8 ay kıst)" },
  { value: 6, label: "6 - Haziran (7 ay kıst)" },
  { value: 7, label: "7 - Temmuz (6 ay kıst)" },
  { value: 8, label: "8 - Ağustos (5 ay kıst)" },
  { value: 9, label: "9 - Eylül (4 ay kıst)" },
  { value: 10, label: "10 - Ekim (3 ay kıst)" },
  { value: 11, label: "11 - Kasım (2 ay kıst)" },
  { value: 12, label: "12 - Aralık (1 ay kıst)" },
];

function triggerBlobDownload(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

function formatRatioPercent(ratioStr: string): string {
  const num = Number(ratioStr);
  if (!Number.isFinite(num)) return "%0,00";
  return `%${(num * 100).toFixed(2).replace(".", ",")}`;
}

function severityBadge(severity: string): { label: string; className: string } {
  const upper = severity.toUpperCase();
  if (upper === "CRITICAL") {
    return {
      label: "KRİTİK",
      className: "bg-red-100 text-red-800 border-red-300",
    };
  }
  if (upper === "HIGH") {
    return {
      label: "YÜKSEK",
      className: "bg-orange-100 text-orange-800 border-orange-300",
    };
  }
  if (upper === "MEDIUM") {
    return {
      label: "ORTA",
      className: "bg-amber-100 text-amber-800 border-amber-300",
    };
  }
  return {
    label: "BİLGİ",
    className: "bg-sky-50 text-sky-800 border-sky-200",
  };
}

function matchesPrefix(code: string, prefix: string): boolean {
  const trimmed = code.trim();
  return trimmed === prefix || trimmed.startsWith(`${prefix}.`);
}

function kurusToInputTr(kurus: bigint): string {
  const negative = kurus < 0n;
  const abs = negative ? -kurus : kurus;
  const whole = abs / 100n;
  const frac = (abs % 100n).toString().padStart(2, "0");
  return `${negative ? "-" : ""}${whole.toString()},${frac}`;
}

function sumSignedDebitFromTb(rows: TrialBalanceRow[], prefix: string): string {
  let totalKurus = 0n;
  for (const r of rows) {
    if (matchesPrefix(r.account_code, prefix)) {
      totalKurus +=
        parseDecimalToKurus(r.debit_balance_try) -
        parseDecimalToKurus(r.credit_balance_try);
    }
  }
  return kurusToInputTr(totalKurus);
}

function sumSignedCreditFromTb(
  rows: TrialBalanceRow[],
  prefixes: string[]
): string {
  let totalKurus = 0n;
  for (const r of rows) {
    if (prefixes.some((p) => matchesPrefix(r.account_code, p))) {
      totalKurus +=
        parseDecimalToKurus(r.credit_balance_try) -
        parseDecimalToKurus(r.debit_balance_try);
    }
  }
  return kurusToInputTr(totalKurus > 0n ? totalKurus : 0n);
}

export default function Phase3Panel({
  token,
  role,
  company,
  onDataChanged,
}: Phase3PanelProps) {
  const canExport = canApproveOrExport(role);
  const [subTab, setSubTab] = useState<Phase3SubTab>("kdv");

  // ---------------------------------------------------------------------------
  // 1. KDV İade (.xlsx) State
  // ---------------------------------------------------------------------------
  const [yuklenilenSales, setYuklenilenSales] = useState("500000,00");
  const [yuklenilenMaxRate, setYuklenilenMaxRate] = useState("0,20");
  const [kdvBusyKind, setKdvBusyKind] = useState<KdvIadeKind | null>(null);
  const [kdvError, setKdvError] = useState<string | null>(null);
  const [kdvFeedback, setKdvFeedback] = useState<{
    kind: KdvIadeKind;
    result: KdvIadeExportResult;
  } | null>(null);

  async function handleKdvExport(kind: KdvIadeKind) {
    if (!canExport) {
      setKdvError(
        "KDV İade listesi dışa aktarımı yalnızca Ofis Sahibi veya SMMM rolü ile yapılabilir."
      );
      return;
    }
    setKdvBusyKind(kind);
    setKdvError(null);
    setKdvFeedback(null);
    try {
      const result = await exportKdvIadeXlsx(
        token,
        company.id,
        kind,
        kind === "yuklenilen"
          ? {
              export_sales_try: yuklenilenSales || "0",
              max_vat_rate: yuklenilenMaxRate || "0.20",
            }
          : undefined
      );
      triggerBlobDownload(result.blob, result.filename);
      setKdvFeedback({ kind, result });
      await onDataChanged();
    } catch (err) {
      setKdvError(
        err instanceof ApiClientError
          ? err.message
          : "KDV İade Excel dosyası oluşturulamadı."
      );
    } finally {
      setKdvBusyKind(null);
    }
  }

  // ---------------------------------------------------------------------------
  // 2. Mali Risk & 100/131 Adat State
  // ---------------------------------------------------------------------------
  const [riskForm, setRiskForm] = useState({
    cash_100_balance_try: "",
    partner_131_balance_try: "",
    bank_102_balance_try: "",
    carried_vat_190_try: "",
    monthly_sales_try: "",
    annual_adat_interest_rate: "0,48",
    days: "30",
    cash_safe_threshold_try: "50000,00",
  });
  const [riskBusy, setRiskBusy] = useState(false);
  const [riskError, setRiskError] = useState<string | null>(null);
  const [riskReport, setRiskReport] = useState<FinancialRiskReport | null>(
    null
  );
  const [riskSourceLabel, setRiskSourceLabel] = useState<string>(
    "Canlı Mizan Bakiyeleri"
  );

  const loadLiveMizanAndRisk = useCallback(async () => {
    setRiskBusy(true);
    setRiskError(null);
    try {
      const [tb, report] = await Promise.all([
        getTrialBalance(token, company.id),
        analyzeFinancialRisks(token, company.id, {
          annual_adat_interest_rate: riskForm.annual_adat_interest_rate || "0,48",
          days: Number.parseInt(riskForm.days, 10) || 30,
          cash_safe_threshold_try: riskForm.cash_safe_threshold_try || "50000",
        }),
      ]);
      setRiskForm((prev) => ({
        ...prev,
        cash_100_balance_try: sumSignedDebitFromTb(tb.rows, "100"),
        partner_131_balance_try: sumSignedDebitFromTb(tb.rows, "131"),
        bank_102_balance_try: sumSignedDebitFromTb(tb.rows, "102"),
        carried_vat_190_try: sumSignedDebitFromTb(tb.rows, "190"),
        monthly_sales_try: sumSignedCreditFromTb(tb.rows, ["600", "601"]),
      }));
      setRiskReport(report);
      setRiskSourceLabel("Canlı Mizan Bakiyeleri");
    } catch (err) {
      setRiskError(
        err instanceof ApiClientError
          ? err.message
          : "Mali risk ve Adat analizi çalıştırılamadı."
      );
    } finally {
      setRiskBusy(false);
    }
  }, [
    token,
    company.id,
    riskForm.annual_adat_interest_rate,
    riskForm.days,
    riskForm.cash_safe_threshold_try,
  ]);

  async function runCustomRiskAnalysis(overrides?: Partial<typeof riskForm>) {
    const f = { ...riskForm, ...overrides };
    if (overrides) {
      setRiskForm(f);
    }
    setRiskBusy(true);
    setRiskError(null);
    try {
      const payload: RiskAdatRequest = {
        annual_adat_interest_rate: f.annual_adat_interest_rate || "0,48",
        days: Number.parseInt(f.days, 10) || 30,
        cash_safe_threshold_try: f.cash_safe_threshold_try || "50000",
        cash_100_balance_try: f.cash_100_balance_try || undefined,
        partner_131_balance_try: f.partner_131_balance_try || undefined,
        bank_102_balance_try: f.bank_102_balance_try || undefined,
        carried_vat_190_try: f.carried_vat_190_try || undefined,
        monthly_sales_try: f.monthly_sales_try || undefined,
      };
      const report = await analyzeFinancialRisks(token, company.id, payload);
      setRiskReport(report);
      setRiskSourceLabel("Manuel / Senaryo Değerleri");
    } catch (err) {
      setRiskError(
        err instanceof ApiClientError
          ? err.message
          : "Mali risk ve Adat analizi çalıştırılamadı."
      );
    } finally {
      setRiskBusy(false);
    }
  }

  // ---------------------------------------------------------------------------
  // 3. SGK Teşvik Analizi (5510 / 6111) State
  // ---------------------------------------------------------------------------
  const [employees, setEmployees] = useState<EditableSgkEmployee[]>(
    DEFAULT_SGK_EMPLOYEES
  );
  const [sgkBusy, setSgkBusy] = useState(false);
  const [sgkError, setSgkError] = useState<string | null>(null);
  const [sgkReport, setSgkReport] = useState<SgkIncentiveReport | null>(null);

  const runSgkAnalysis = useCallback(
    async (list: EditableSgkEmployee[]) => {
      setSgkBusy(true);
      setSgkError(null);
      try {
        const report = await analyzeSgkIncentives(token, company.id, {
          employees: list.map((e) => ({
            full_name: e.full_name.trim() || "İsimsiz Personel",
            gross_wage_try: e.gross_wage_try || "0",
            is_manufacturing_sector: e.is_manufacturing_sector,
            is_additional_hire_6111: e.is_additional_hire_6111,
            is_young_or_female: e.is_young_or_female,
          })),
        });
        setSgkReport(report);
      } catch (err) {
        setSgkError(
          err instanceof ApiClientError
            ? err.message
            : "SGK teşvik analizi hesaplanamadı."
        );
      } finally {
        setSgkBusy(false);
      }
    },
    [token, company.id]
  );

  function addEmployeeRow() {
    setEmployees((prev) => [
      ...prev,
      {
        localId: `emp-${Date.now()}-${prev.length}`,
        full_name: `Yeni Personel ${prev.length + 1}`,
        gross_wage_try: "35000,00",
        is_manufacturing_sector: false,
        is_additional_hire_6111: false,
        is_young_or_female: false,
      },
    ]);
  }

  function updateEmployee(
    localId: string,
    patch: Partial<EditableSgkEmployee>
  ) {
    setEmployees((prev) =>
      prev.map((e) => (e.localId === localId ? { ...e, ...patch } : e))
    );
  }

  function removeEmployee(localId: string) {
    setEmployees((prev) => prev.filter((e) => e.localId !== localId));
  }

  // ---------------------------------------------------------------------------
  // 4. What-If Vergi Simülatörü State
  // ---------------------------------------------------------------------------
  const [simMode, setSimMode] = useState<"car" | "entity">("car");

  const [carForm, setCarForm] = useState({
    base_cost_try: "1400000,00",
    otv_kdv_try: "1100000,00",
    acquisition_month: 3,
    corporate_tax_rate: "0,25",
    document_date: "2026-03-15",
  });
  const [carResult, setCarResult] = useState<CarPurchaseSimulation | null>(
    null
  );

  const [entityForm, setEntityForm] = useState({
    annual_net_profit_try: "2500000,00",
    corporate_tax_rate: "0,25",
    dividend_withholding_rate: "0,15",
  });
  const [entityResult, setEntityResult] =
    useState<EntityComparisonSimulation | null>(null);

  const [simBusy, setSimBusy] = useState(false);
  const [simError, setSimError] = useState<string | null>(null);

  const runCarSim = useCallback(async () => {
    setSimBusy(true);
    setSimError(null);
    try {
      const resp = await simulatePassengerCar(token, company.id, {
        base_cost_try: carForm.base_cost_try || "0",
        otv_kdv_try: carForm.otv_kdv_try || "0",
        acquisition_month: carForm.acquisition_month,
        corporate_tax_rate: carForm.corporate_tax_rate || "0,25",
        document_date: carForm.document_date || undefined,
      });
      setCarResult(resp);
    } catch (err) {
      setSimError(
        err instanceof ApiClientError
          ? err.message
          : "Binek araç simülasyonu çalıştırılamadı."
      );
    } finally {
      setSimBusy(false);
    }
  }, [token, company.id, carForm]);

  const runEntitySim = useCallback(async () => {
    setSimBusy(true);
    setSimError(null);
    try {
      const resp = await simulateSahisVsLtd(token, company.id, {
        annual_net_profit_try: entityForm.annual_net_profit_try || "0",
        corporate_tax_rate: entityForm.corporate_tax_rate || "0,25",
        dividend_withholding_rate:
          entityForm.dividend_withholding_rate || "0,15",
      });
      setEntityResult(resp);
    } catch (err) {
      setSimError(
        err instanceof ApiClientError
          ? err.message
          : "Şahıs vs. Limited simülasyonu çalıştırılamadı."
      );
    } finally {
      setSimBusy(false);
    }
  }, [token, company.id, entityForm]);

  // Auto-load initial analytics when switching sub-tabs
  useEffect(() => {
    if (subTab === "risk" && !riskReport && !riskBusy) {
      void loadLiveMizanAndRisk();
    } else if (subTab === "sgk" && !sgkReport && !sgkBusy) {
      void runSgkAnalysis(employees);
    } else if (subTab === "simulator") {
      if (simMode === "car" && !carResult && !simBusy) {
        void runCarSim();
      } else if (simMode === "entity" && !entityResult && !simBusy) {
        void runEntitySim();
      }
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [subTab, simMode]);

  return (
    <div className="space-y-6">
      {/* Executive Company Header & Sub-Navigation */}
      <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-5">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div>
            <div className="flex items-center gap-2">
              <span className="inline-flex items-center rounded-md bg-teal-50 border border-teal-200 px-2 py-0.5 text-[11px] font-semibold text-[#0F766E]">
                Faz 3 — SMMM Stratejik Analiz
              </span>
              <span className="font-mono text-xs text-slate-500">
                VKN/TCKN: {company.profile.vkn ?? company.profile.tckn ?? "-"}
              </span>
            </div>
            <h1 className="mt-1.5 text-lg font-bold text-[#0F1E36] tracking-tight">
              {company.title}
            </h1>
            <p className="text-xs text-slate-500 mt-0.5">
              GİB KDV İade Listeleri (.xlsx), 100/131 Adat &amp; Mali Risk
              Motoru, SGK 5510/6111 Teşvik ve &ldquo;Ne Olursa?&rdquo; Vergi
              Simülatörü
            </p>
          </div>
        </div>

        {/* 4 Interactive Module Sub-Tabs */}
        <div className="mt-5 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2.5">
          <button
            type="button"
            onClick={() => setSubTab("kdv")}
            className={`flex items-center gap-2.5 rounded-xl border px-3.5 py-2.5 text-left transition-all ${
              subTab === "kdv"
                ? "bg-[#0F1E36] border-[#0F1E36] text-white shadow-sm"
                : "bg-slate-50/70 border-slate-200 text-slate-700 hover:bg-slate-100"
            }`}
          >
            <FileSpreadsheet
              className={`h-4 w-4 shrink-0 ${
                subTab === "kdv" ? "text-[#14B8A6]" : "text-[#0D9488]"
              }`}
            />
            <div className="min-w-0">
              <div className="text-xs font-semibold truncate">
                KDV İade Listeleri (.xlsx)
              </div>
              <div
                className={`text-[11px] truncate ${
                  subTab === "kdv" ? "text-slate-300" : "text-slate-500"
                }`}
              >
                İndirilecek &amp; Yüklenilen
              </div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => setSubTab("risk")}
            className={`flex items-center gap-2.5 rounded-xl border px-3.5 py-2.5 text-left transition-all ${
              subTab === "risk"
                ? "bg-[#0F1E36] border-[#0F1E36] text-white shadow-sm"
                : "bg-slate-50/70 border-slate-200 text-slate-700 hover:bg-slate-100"
            }`}
          >
            <ShieldAlert
              className={`h-4 w-4 shrink-0 ${
                subTab === "risk" ? "text-[#14B8A6]" : "text-[#0D9488]"
              }`}
            />
            <div className="min-w-0">
              <div className="text-xs font-semibold truncate">
                Mali Risk &amp; 100/131 Adat
              </div>
              <div
                className={`text-[11px] truncate ${
                  subTab === "risk" ? "text-slate-300" : "text-slate-500"
                }`}
              >
                Kasa, Ortaklar, %20 KDV
              </div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => setSubTab("sgk")}
            className={`flex items-center gap-2.5 rounded-xl border px-3.5 py-2.5 text-left transition-all ${
              subTab === "sgk"
                ? "bg-[#0F1E36] border-[#0F1E36] text-white shadow-sm"
                : "bg-slate-50/70 border-slate-200 text-slate-700 hover:bg-slate-100"
            }`}
          >
            <Users
              className={`h-4 w-4 shrink-0 ${
                subTab === "sgk" ? "text-[#14B8A6]" : "text-[#0D9488]"
              }`}
            />
            <div className="min-w-0">
              <div className="text-xs font-semibold truncate">
                SGK Teşvik Analizi
              </div>
              <div
                className={`text-[11px] truncate ${
                  subTab === "sgk" ? "text-slate-300" : "text-slate-500"
                }`}
              >
                5510 (%4/%5) &amp; 6111 (%15,5)
              </div>
            </div>
          </button>

          <button
            type="button"
            onClick={() => setSubTab("simulator")}
            className={`flex items-center gap-2.5 rounded-xl border px-3.5 py-2.5 text-left transition-all ${
              subTab === "simulator"
                ? "bg-[#0F1E36] border-[#0F1E36] text-white shadow-sm"
                : "bg-slate-50/70 border-slate-200 text-slate-700 hover:bg-slate-100"
            }`}
          >
            <Calculator
              className={`h-4 w-4 shrink-0 ${
                subTab === "simulator" ? "text-[#14B8A6]" : "text-[#0D9488]"
              }`}
            />
            <div className="min-w-0">
              <div className="text-xs font-semibold truncate">
                Vergi Simülatörü
              </div>
              <div
                className={`text-[11px] truncate ${
                  subTab === "simulator" ? "text-slate-300" : "text-slate-500"
                }`}
              >
                Binek Araç &amp; Şahıs/Ltd
              </div>
            </div>
          </button>
        </div>
      </div>

      {/* =====================================================================
          TAB 1: KDV İADE LİSTELERİ (.XLSX)
      ===================================================================== */}
      {subTab === "kdv" && (
        <div className="space-y-5">
          {kdvError && (
            <div className="flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{kdvError}</span>
            </div>
          )}

          {!canExport && (
            <div className="flex items-start gap-2.5 rounded-xl bg-amber-50 border border-amber-200 px-4 py-3 text-xs text-amber-900">
              <AlertTriangle className="h-4 w-4 shrink-0 mt-0.5 text-amber-600" />
              <span>
                Mevcut rolünüzle KDV İade Excel dışa aktarımı yapılamaz. Ofis
                Sahibi veya SMMM hesabı ile giriş yapınız.
              </span>
            </div>
          )}

          {kdvFeedback && (
            <div
              className={`rounded-xl border px-4 py-3.5 text-sm flex items-start gap-3 ${
                kdvFeedback.result.rowCount === 0
                  ? "bg-amber-50 border-amber-200 text-amber-900"
                  : kdvFeedback.result.exceedsStatutoryCap
                    ? "bg-orange-50 border-orange-200 text-orange-900"
                    : "bg-emerald-50 border-emerald-200 text-emerald-900"
              }`}
            >
              {kdvFeedback.result.rowCount === 0 ? (
                <AlertTriangle className="h-5 w-5 shrink-0 mt-0.5 text-amber-600" />
              ) : (
                <CheckCircle2 className="h-5 w-5 shrink-0 mt-0.5 text-emerald-600" />
              )}
              <div className="space-y-1">
                <div className="font-semibold">
                  {kdvFeedback.result.filename} indirildi.
                </div>
                {kdvFeedback.result.rowCount === 0 ? (
                  <p className="text-xs leading-relaxed">
                    Uyarı: Bu mükellef için henüz{" "}
                    <strong>onaylanmış (Approved / Exported)</strong> ve{" "}
                    <code className="font-mono bg-amber-100 px-1 rounded">
                      191.*
                    </code>{" "}
                    İndirilecek KDV satırı içeren fiş bulunamadı. Dosya yalnızca
                    GİB başlık satırları ile oluşturuldu. SMMM Onay
                    Kuyruğu&apos;ndan fatura fişlerini onayladıktan sonra tekrar
                    indirebilirsiniz.
                  </p>
                ) : (
                  <div className="text-xs flex flex-wrap items-center gap-3">
                    {kdvFeedback.result.rowCount !== null && (
                      <span>
                        Aktarılan satır sayısı:{" "}
                        <strong className="font-mono tabular-nums">
                          {kdvFeedback.result.rowCount}
                        </strong>
                      </span>
                    )}
                    {kdvFeedback.result.totalLoadedVatTry !== null && (
                      <span>
                        Toplam Yüklenilen KDV:{" "}
                        <strong className="font-mono tabular-nums">
                          {formatTry(kdvFeedback.result.totalLoadedVatTry)} ₺
                        </strong>
                      </span>
                    )}
                    {kdvFeedback.result.exceedsStatutoryCap === true && (
                      <span className="inline-flex items-center gap-1 rounded-md bg-orange-100 border border-orange-300 px-2 py-0.5 font-semibold text-orange-800">
                        <AlertTriangle className="h-3.5 w-3.5" />
                        Azami iade sınırı (İhracat × KDV oranı) aşıldı!
                      </span>
                    )}
                  </div>
                )}
              </div>
            </div>
          )}

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
            {/* Card A: İndirilecek KDV Listesi */}
            <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-6 flex flex-col justify-between">
              <div>
                <div className="flex items-center justify-between">
                  <span className="inline-flex items-center gap-1.5 rounded-lg bg-teal-50 border border-teal-200 px-2.5 py-1 text-xs font-semibold text-[#0F766E]">
                    <FileSpreadsheet className="h-3.5 w-3.5" />
                    GİB İnternet Vergi Dairesi Formatı
                  </span>
                  <span className="font-mono text-[11px] text-slate-400">
                    191.* Hesapları
                  </span>
                </div>
                <h2 className="mt-3 text-base font-bold text-[#0F1E36]">
                  İndirilecek KDV Listesi (.xlsx)
                </h2>
                <p className="mt-1.5 text-xs text-slate-600 leading-relaxed">
                  Onaylanmış yevmiye fişlerindeki{" "}
                  <span className="font-mono font-semibold text-[#0F1E36]">
                    191.*
                  </span>{" "}
                  İndirilecek KDV satırlarını GİB KDV İade Risk Analizi (KDVİRA)
                  standart sütunlarıyla (Sıra No, Fatura Tarihi, Seri/Sıra,
                  Satıcı Unvan/VKN, KDV Hariç, KDV, Dönem) tek tıkla Excel
                  olarak dışa aktarır.
                </p>
              </div>

              <div className="mt-6 pt-4 border-t border-slate-100">
                <button
                  type="button"
                  disabled={!canExport || kdvBusyKind !== null}
                  onClick={() => handleKdvExport("indirilecek")}
                  className="w-full inline-flex items-center justify-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-4 py-2.5 text-sm font-semibold text-white transition-colors shadow-sm"
                >
                  <Download className="h-4 w-4" />
                  {kdvBusyKind === "indirilecek"
                    ? "Excel Hazırlanıyor..."
                    : "İndirilecek KDV Listesi (.xlsx)"}
                </button>
              </div>
            </div>

            {/* Card B: Yüklenilen KDV Listesi */}
            <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-6 flex flex-col justify-between">
              <div>
                <div className="flex items-center justify-between">
                  <span className="inline-flex items-center gap-1.5 rounded-lg bg-[#0F1E36]/10 border border-[#0F1E36]/20 px-2.5 py-1 text-xs font-semibold text-[#0F1E36]">
                    <TrendingUp className="h-3.5 w-3.5 text-[#0D9488]" />
                    İhracat / Tam İstisna İadesi
                  </span>
                  <span className="font-mono text-[11px] text-slate-400">
                    KDVK md. 11/1-a
                  </span>
                </div>
                <h2 className="mt-3 text-base font-bold text-[#0F1E36]">
                  Yüklenilen KDV Listesi (.xlsx)
                </h2>
                <p className="mt-1.5 text-xs text-slate-600 leading-relaxed">
                  İhracat ve tam istisna kapsamındaki teslimlere isabet eden
                  Yüklenilen KDV listesini üretir ve ihracat tutarı × azami KDV
                  oranı yasal iade sınırını otomatik kontrol eder.
                </p>

                <div className="mt-4 grid grid-cols-1 sm:grid-cols-2 gap-3">
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      İhracat / İstisna Satışı (TRY)
                    </label>
                    <input
                      type="text"
                      value={yuklenilenSales}
                      onChange={(e) => setYuklenilenSales(e.target.value)}
                      placeholder="500000,00"
                      className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Azami KDV Oranı (örn. 0,20)
                    </label>
                    <input
                      type="text"
                      value={yuklenilenMaxRate}
                      onChange={(e) => setYuklenilenMaxRate(e.target.value)}
                      placeholder="0,20"
                      className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                    />
                  </div>
                </div>
              </div>

              <div className="mt-6 pt-4 border-t border-slate-100">
                <button
                  type="button"
                  disabled={!canExport || kdvBusyKind !== null}
                  onClick={() => handleKdvExport("yuklenilen")}
                  className="w-full inline-flex items-center justify-center gap-2 rounded-xl bg-[#0F1E36] hover:bg-[#193054] disabled:opacity-50 px-4 py-2.5 text-sm font-semibold text-white transition-colors shadow-sm"
                >
                  <Download className="h-4 w-4 text-[#14B8A6]" />
                  {kdvBusyKind === "yuklenilen"
                    ? "Excel Hazırlanıyor..."
                    : "Yüklenilen KDV Listesi (.xlsx)"}
                </button>
              </div>
            </div>
          </div>
        </div>
      )}

      {/* =====================================================================
          TAB 2: MALİ RİSK & 100/131 ADAT MOTORU
      ===================================================================== */}
      {subTab === "risk" && (
        <div className="space-y-5">
          {riskError && (
            <div className="flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{riskError}</span>
            </div>
          )}

          {/* Input Card */}
          <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-5">
            <div className="flex flex-wrap items-center justify-between gap-3 mb-4">
              <div>
                <h2 className="text-base font-bold text-[#0F1E36]">
                  100 Kasa / 131 Ortaklar Adat &amp; Mizan Risk Parametreleri
                </h2>
                <p className="text-xs text-slate-500 mt-0.5">
                  Kaynak:{" "}
                  <span className="font-semibold text-[#0F766E]">
                    {riskSourceLabel}
                  </span>{" "}
                  — Türk virgüllü ondalık girişleri (örn. 0,48) otomatik
                  normalize edilir.
                </p>
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  disabled={riskBusy}
                  onClick={() =>
                    void runCustomRiskAnalysis({
                      cash_100_balance_try: "350000,00",
                      partner_131_balance_try: "420000,00",
                      bank_102_balance_try: "-12500,00",
                      carried_vat_190_try: "180000,00",
                      monthly_sales_try: "250000,00",
                      annual_adat_interest_rate: "0,48",
                      days: "90",
                      cash_safe_threshold_try: "50000,00",
                    })
                  }
                  className="inline-flex items-center gap-1.5 rounded-xl border border-teal-200 bg-teal-50 hover:bg-teal-100 px-3 py-1.5 text-xs font-semibold text-[#0F766E] transition-colors"
                >
                  <Sparkles className="h-3.5 w-3.5" />
                  Örnek Risk Senaryosu
                </button>
                <button
                  type="button"
                  disabled={riskBusy}
                  onClick={() => void loadLiveMizanAndRisk()}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 bg-white hover:bg-slate-50 px-3 py-1.5 text-xs font-semibold text-[#0F1E36] transition-colors"
                >
                  <RefreshCw
                    className={`h-3.5 w-3.5 ${riskBusy ? "animate-spin" : ""}`}
                  />
                  Canlı Mizandan Çek
                </button>
              </div>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3.5">
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  100 Kasa Bakiyesi (TRY)
                </label>
                <input
                  type="text"
                  value={riskForm.cash_100_balance_try}
                  onChange={(e) =>
                    setRiskForm((p) => ({
                      ...p,
                      cash_100_balance_try: e.target.value,
                    }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  131 Ortaklardan Alacaklar (TRY)
                </label>
                <input
                  type="text"
                  value={riskForm.partner_131_balance_try}
                  onChange={(e) =>
                    setRiskForm((p) => ({
                      ...p,
                      partner_131_balance_try: e.target.value,
                    }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  102 Bankalar Bakiyesi (TRY)
                </label>
                <input
                  type="text"
                  value={riskForm.bank_102_balance_try}
                  onChange={(e) =>
                    setRiskForm((p) => ({
                      ...p,
                      bank_102_balance_try: e.target.value,
                    }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  190 Devreden KDV (TRY)
                </label>
                <input
                  type="text"
                  value={riskForm.carried_vat_190_try}
                  onChange={(e) =>
                    setRiskForm((p) => ({
                      ...p,
                      carried_vat_190_try: e.target.value,
                    }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  Aylık Satışlar (600+601 TRY)
                </label>
                <input
                  type="text"
                  value={riskForm.monthly_sales_try}
                  onChange={(e) =>
                    setRiskForm((p) => ({
                      ...p,
                      monthly_sales_try: e.target.value,
                    }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  Yıllık Adat Faizi (TCMB Avans, örn. 0,48)
                </label>
                <input
                  type="text"
                  value={riskForm.annual_adat_interest_rate}
                  onChange={(e) =>
                    setRiskForm((p) => ({
                      ...p,
                      annual_adat_interest_rate: e.target.value,
                    }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  Adat Gün Sayısı
                </label>
                <input
                  type="number"
                  min={1}
                  max={365}
                  value={riskForm.days}
                  onChange={(e) =>
                    setRiskForm((p) => ({ ...p, days: e.target.value }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
              <div>
                <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                  Güvenli Kasa Eşiği (TRY)
                </label>
                <input
                  type="text"
                  value={riskForm.cash_safe_threshold_try}
                  onChange={(e) =>
                    setRiskForm((p) => ({
                      ...p,
                      cash_safe_threshold_try: e.target.value,
                    }))
                  }
                  className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none focus:ring-2 focus:ring-[#0D9488]/20"
                />
              </div>
            </div>

            <div className="mt-4 flex justify-end">
              <button
                type="button"
                disabled={riskBusy}
                onClick={() => void runCustomRiskAnalysis()}
                className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-5 py-2 text-xs font-semibold text-white transition-colors shadow-sm"
              >
                <ShieldAlert className="h-4 w-4" />
                {riskBusy ? "Analiz Ediliyor..." : "Adat & Risk Analizi Çalıştır"}
              </button>
            </div>
          </div>

          {/* KPI Output + Alerts */}
          {riskReport && (
            <>
              <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                <div className="bg-[#0F1E36] text-white rounded-2xl p-5 shadow-sm">
                  <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-300">
                    Adat Anaparası (100 Fazla + 131)
                  </div>
                  <div className="mt-2 text-2xl font-bold font-mono tabular-nums">
                    {formatTry(riskReport.adat_principal_try)} ₺
                  </div>
                  <div className="mt-1 text-[11px] text-teal-300">
                    KVK md. 13 örtülü kazanç matrahı
                  </div>
                </div>

                <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-sm">
                  <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                    Tahmini Adat Faizi
                  </div>
                  <div className="mt-2 text-2xl font-bold font-mono tabular-nums text-[#0F1E36]">
                    {formatTry(riskReport.estimated_adat_interest_try)} ₺
                  </div>
                  <div className="mt-1 text-[11px] text-slate-500">
                    Anapara × Faiz × Gün / 365
                  </div>
                </div>

                <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-sm">
                  <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                    %20 Adat Faturası KDV&apos;si
                  </div>
                  <div className="mt-2 text-2xl font-bold font-mono tabular-nums text-[#0D9488]">
                    {formatTry(riskReport.estimated_adat_vat_try)} ₺
                  </div>
                  <div className="mt-1 text-[11px] text-slate-500">
                    KDVK kapsamında faturalandırılmalı
                  </div>
                </div>
              </div>

              <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
                <div className="px-5 py-4 border-b border-slate-200 flex items-center justify-between">
                  <h3 className="text-sm font-bold text-[#0F1E36]">
                    Tespit Edilen Mali Risk Uyarıları ({riskReport.alerts.length}
                    )
                  </h3>
                </div>
                {riskReport.alerts.length === 0 ? (
                  <div className="p-8 text-center">
                    <CheckCircle2 className="h-8 w-8 text-emerald-500 mx-auto mb-2" />
                    <div className="text-sm font-semibold text-[#0F1E36]">
                      Kritik Mali Risk Tespit Edilmedi
                    </div>
                    <p className="text-xs text-slate-500 mt-1">
                      100 Kasa, 131 Ortaklar, 102 Bankalar ve 190 Devreden KDV
                      bakiyeleri güvenli eşikler içinde.
                    </p>
                  </div>
                ) : (
                  <div className="divide-y divide-slate-100">
                    {riskReport.alerts.map((alert) => {
                      const badge = severityBadge(alert.severity);
                      return (
                        <div
                          key={alert.code}
                          className="p-5 flex flex-col sm:flex-row sm:items-start justify-between gap-4 hover:bg-slate-50/70"
                        >
                          <div className="space-y-1.5">
                            <div className="flex flex-wrap items-center gap-2">
                              <span
                                className={`inline-flex rounded-md border px-2 py-0.5 text-[10px] font-bold uppercase tracking-wider ${badge.className}`}
                              >
                                {badge.label}
                              </span>
                              <span className="font-mono text-[11px] text-slate-400">
                                {alert.code}
                              </span>
                              <span className="text-sm font-semibold text-[#0F1E36]">
                                {alert.title}
                              </span>
                            </div>
                            <p className="text-xs text-slate-600 leading-relaxed">
                              {alert.detail}
                            </p>
                          </div>
                          {parseDecimalToKurus(alert.estimated_tax_exposure_try) >
                            0n && (
                            <div className="shrink-0 rounded-xl bg-red-50 border border-red-200 px-3.5 py-2 text-right">
                              <div className="text-[10px] font-semibold uppercase text-red-700">
                                Tahmini Vergi Riski
                              </div>
                              <div className="text-sm font-bold font-mono tabular-nums text-red-800">
                                {formatTry(alert.estimated_tax_exposure_try)} ₺
                              </div>
                            </div>
                          )}
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>
            </>
          )}
        </div>
      )}

      {/* =====================================================================
          TAB 3: SGK TEŞVİK ANALİZİ (5510 / 6111)
      ===================================================================== */}
      {subTab === "sgk" && (
        <div className="space-y-5">
          {sgkError && (
            <div className="flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{sgkError}</span>
            </div>
          )}

          {/* Employee Editor Table */}
          <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
            <div className="px-5 py-4 border-b border-slate-200 flex flex-wrap items-center justify-between gap-3">
              <div>
                <h2 className="text-base font-bold text-[#0F1E36]">
                  Personel Bordro Listesi — 5510 / 6111 Teşvik Optimizasyonu
                </h2>
                <p className="text-xs text-slate-500 mt-0.5">
                  Her çalışan için 5510 (%4 imalat dışı / %5 imalat) ile 6111
                  (%15,5 ilave genç/kadın istihdamı) karşılaştırılır.
                </p>
              </div>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={addEmployeeRow}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-slate-200 bg-white hover:bg-slate-50 px-3 py-2 text-xs font-semibold text-[#0F1E36] transition-colors"
                >
                  <Plus className="h-3.5 w-3.5" />
                  Personel Ekle
                </button>
                <button
                  type="button"
                  disabled={sgkBusy || employees.length === 0}
                  onClick={() => void runSgkAnalysis(employees)}
                  className="inline-flex items-center gap-1.5 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-4 py-2 text-xs font-semibold text-white transition-colors shadow-sm"
                >
                  <Users className="h-3.5 w-3.5" />
                  {sgkBusy ? "Hesaplanıyor..." : "Teşvikleri Analiz Et"}
                </button>
              </div>
            </div>

            <div className="overflow-x-auto">
              <table className="w-full text-left border-collapse text-xs">
                <thead>
                  <tr className="border-b border-slate-200 bg-slate-50 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                    <th className="py-2.5 pl-5 pr-3">Ad Soyad</th>
                    <th className="py-2.5 px-3">Brüt Ücret (TRY)</th>
                    <th className="py-2.5 px-3 text-center">İmalat (%5)</th>
                    <th className="py-2.5 px-3 text-center">
                      6111 İlave İstihdam
                    </th>
                    <th className="py-2.5 px-3 text-center">
                      Genç / Kadın Personel
                    </th>
                    <th className="py-2.5 pl-3 pr-5 text-right">İşlem</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {employees.map((emp) => (
                    <tr key={emp.localId} className="hover:bg-slate-50/70">
                      <td className="py-2.5 pl-5 pr-3">
                        <input
                          type="text"
                          value={emp.full_name}
                          onChange={(e) =>
                            updateEmployee(emp.localId, {
                              full_name: e.target.value,
                            })
                          }
                          className="w-full min-w-[160px] rounded-lg border border-slate-300 px-2.5 py-1.5 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                        />
                      </td>
                      <td className="py-2.5 px-3">
                        <input
                          type="text"
                          value={emp.gross_wage_try}
                          onChange={(e) =>
                            updateEmployee(emp.localId, {
                              gross_wage_try: e.target.value,
                            })
                          }
                          className="w-32 rounded-lg border border-slate-300 px-2.5 py-1.5 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                        />
                      </td>
                      <td className="py-2.5 px-3 text-center">
                        <input
                          type="checkbox"
                          checked={emp.is_manufacturing_sector}
                          onChange={(e) =>
                            updateEmployee(emp.localId, {
                              is_manufacturing_sector: e.target.checked,
                            })
                          }
                          className="h-4 w-4 accent-[#0D9488] rounded"
                        />
                      </td>
                      <td className="py-2.5 px-3 text-center">
                        <input
                          type="checkbox"
                          checked={emp.is_additional_hire_6111}
                          onChange={(e) =>
                            updateEmployee(emp.localId, {
                              is_additional_hire_6111: e.target.checked,
                            })
                          }
                          className="h-4 w-4 accent-[#0D9488] rounded"
                        />
                      </td>
                      <td className="py-2.5 px-3 text-center">
                        <input
                          type="checkbox"
                          checked={emp.is_young_or_female}
                          onChange={(e) =>
                            updateEmployee(emp.localId, {
                              is_young_or_female: e.target.checked,
                            })
                          }
                          className="h-4 w-4 accent-[#0D9488] rounded"
                        />
                      </td>
                      <td className="py-2.5 pl-3 pr-5 text-right">
                        <button
                          type="button"
                          onClick={() => removeEmployee(emp.localId)}
                          className="inline-flex items-center justify-center rounded-lg p-1.5 text-slate-400 hover:bg-red-50 hover:text-red-600 transition-colors"
                          title="Personeli Sil"
                        >
                          <Trash2 className="h-4 w-4" />
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>

          {/* SGK Savings Output */}
          {sgkReport && (
            <>
              <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-sm">
                  <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                    Analiz Edilen Personel
                  </div>
                  <div className="mt-2 text-2xl font-bold font-mono tabular-nums text-[#0F1E36]">
                    {sgkReport.employee_count} Kişi
                  </div>
                </div>

                <div className="bg-white rounded-2xl border border-slate-200 p-5 shadow-sm">
                  <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                    Aylık SGK İşveren Tasarrufu
                  </div>
                  <div className="mt-2 text-2xl font-bold font-mono tabular-nums text-[#0D9488]">
                    {formatTry(sgkReport.total_monthly_savings_try)} ₺
                  </div>
                </div>

                <div className="bg-[#0F1E36] text-white rounded-2xl p-5 shadow-sm">
                  <div className="text-[11px] font-semibold uppercase tracking-wider text-slate-300">
                    Yıllık Toplam SGK Tasarrufu
                  </div>
                  <div className="mt-2 text-2xl font-bold font-mono tabular-nums text-[#14B8A6]">
                    {formatTry(sgkReport.total_annual_savings_try)} ₺
                  </div>
                </div>
              </div>

              <div className="bg-white rounded-2xl border border-slate-200 shadow-sm overflow-hidden">
                <div className="px-5 py-3.5 border-b border-slate-200">
                  <h3 className="text-sm font-bold text-[#0F1E36]">
                    Personel Bazlı En Avantajlı Kanun Önerisi
                  </h3>
                </div>
                <div className="overflow-x-auto">
                  <table className="w-full text-left border-collapse text-xs">
                    <thead>
                      <tr className="border-b border-slate-200 bg-slate-50 text-[11px] font-semibold uppercase tracking-wider text-slate-500">
                        <th className="py-2.5 pl-5 pr-3">Personel</th>
                        <th className="py-2.5 px-3">Önerilen Kanun</th>
                        <th className="py-2.5 px-3 text-right">
                          Aylık Tasarruf
                        </th>
                        <th className="py-2.5 px-3 text-right">
                          Yıllık Tasarruf
                        </th>
                        <th className="py-2.5 pl-3 pr-5">Gerekçe</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                      {sgkReport.recommendations.map((rec, idx) => (
                        <tr
                          key={`${rec.full_name}-${idx}`}
                          className="hover:bg-slate-50/70"
                        >
                          <td className="py-3 pl-5 pr-3 font-semibold text-[#0F1E36]">
                            {rec.full_name}
                          </td>
                          <td className="py-3 px-3">
                            <span
                              className={`inline-flex rounded-md border px-2 py-0.5 font-mono text-[11px] font-bold ${
                                rec.recommended_law === "6111"
                                  ? "bg-emerald-50 border-emerald-300 text-emerald-800"
                                  : rec.recommended_law === "5510"
                                    ? "bg-teal-50 border-teal-200 text-[#0F766E]"
                                    : "bg-slate-100 border-slate-200 text-slate-600"
                              }`}
                            >
                              {rec.recommended_law === "NONE"
                                ? "YOK"
                                : `${rec.recommended_law} Sayılı Kanun`}
                            </span>
                          </td>
                          <td className="py-3 px-3 text-right font-mono tabular-nums font-semibold text-[#0D9488]">
                            {formatTry(rec.monthly_savings_try)} ₺
                          </td>
                          <td className="py-3 px-3 text-right font-mono tabular-nums font-bold text-[#0F1E36]">
                            {formatTry(rec.annual_savings_try)} ₺
                          </td>
                          <td className="py-3 pl-3 pr-5 text-slate-600">
                            {rec.reason}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </div>
            </>
          )}
        </div>
      )}

      {/* =====================================================================
          TAB 4: VERGİ SİMÜLATÖRÜ ("NE OLURSA?")
      ===================================================================== */}
      {subTab === "simulator" && (
        <div className="space-y-5">
          {/* Simulator Mode Switcher */}
          <div className="inline-flex rounded-xl bg-slate-200/80 p-1">
            <button
              type="button"
              onClick={() => setSimMode("car")}
              className={`inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-semibold transition-all ${
                simMode === "car"
                  ? "bg-white text-[#0F1E36] shadow-sm"
                  : "text-slate-600 hover:text-[#0F1E36]"
              }`}
            >
              <Car className="h-4 w-4 text-[#0D9488]" />
              Binek Araç Alımı (ÖTV+KDV Gider vs. 254 Maliyet)
            </button>
            <button
              type="button"
              onClick={() => setSimMode("entity")}
              className={`inline-flex items-center gap-2 rounded-lg px-4 py-2 text-xs font-semibold transition-all ${
                simMode === "entity"
                  ? "bg-white text-[#0F1E36] shadow-sm"
                  : "text-slate-600 hover:text-[#0F1E36]"
              }`}
            >
              <Scale className="h-4 w-4 text-[#0D9488]" />
              Şahıs vs. Limited Şirket Karşılaştırması
            </button>
          </div>

          {simError && (
            <div className="flex items-start gap-2.5 rounded-xl bg-red-50 border border-red-200 px-4 py-3 text-sm text-red-800">
              <AlertCircle className="h-4 w-4 shrink-0 mt-0.5 text-red-600" />
              <span>{simError}</span>
            </div>
          )}

          {/* Mode A: Passenger Car Purchase */}
          {simMode === "car" && (
            <div className="space-y-5">
              <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-5">
                <h2 className="text-base font-bold text-[#0F1E36]">
                  Sıfır Binek Araç Vergi Kalkanı Simülatörü (GVK md. 40/1 &amp;
                  40/7 + VUK md. 320 Kıst Amortisman)
                </h2>
                <p className="text-xs text-slate-500 mt-0.5">
                  ÖTV+KDV&apos;nin yasal sınıra kadar doğrudan gider yazılması
                  ile 254 Taşıtlar maliyetine eklenip 5 yıl (60 ay) kıst
                  amortisman ayrılmasını 1. yıl vergi kalkanı bazında
                  karşılaştırır.
                </p>

                <div className="mt-4 grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-5 gap-3.5">
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Vergisiz Araç Bedeli (TRY)
                    </label>
                    <input
                      type="text"
                      value={carForm.base_cost_try}
                      onChange={(e) =>
                        setCarForm((p) => ({
                          ...p,
                          base_cost_try: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      ÖTV + KDV Toplamı (TRY)
                    </label>
                    <input
                      type="text"
                      value={carForm.otv_kdv_try}
                      onChange={(e) =>
                        setCarForm((p) => ({
                          ...p,
                          otv_kdv_try: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Alım Ayı (Kıst Amortisman)
                    </label>
                    <select
                      value={carForm.acquisition_month}
                      onChange={(e) =>
                        setCarForm((p) => ({
                          ...p,
                          acquisition_month: Number(e.target.value),
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 bg-white px-3 py-2 text-xs text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    >
                      {MONTHS_TR.map((m) => (
                        <option key={m.value} value={m.value}>
                          {m.label}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      KV Oranı (örn. 0,25)
                    </label>
                    <input
                      type="text"
                      value={carForm.corporate_tax_rate}
                      onChange={(e) =>
                        setCarForm((p) => ({
                          ...p,
                          corporate_tax_rate: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Belge Tarihi (Parametre Yılı)
                    </label>
                    <input
                      type="date"
                      value={carForm.document_date}
                      onChange={(e) =>
                        setCarForm((p) => ({
                          ...p,
                          document_date: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                </div>

                <div className="mt-4 flex justify-end">
                  <button
                    type="button"
                    disabled={simBusy}
                    onClick={() => void runCarSim()}
                    className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-5 py-2 text-xs font-semibold text-white transition-colors shadow-sm"
                  >
                    <Calculator className="h-4 w-4" />
                    {simBusy ? "Simüle Ediliyor..." : "Binek Araç Simüle Et"}
                  </button>
                </div>
              </div>

              {carResult && (
                <>
                  {/* Recommendation Banner */}
                  <div className="rounded-2xl bg-[#0F1E36] text-white p-5 flex flex-wrap items-center justify-between gap-4 shadow-sm">
                    <div className="flex items-start gap-3">
                      <CheckCircle2 className="h-6 w-6 text-[#14B8A6] shrink-0 mt-0.5" />
                      <div>
                        <div className="text-[11px] font-semibold uppercase tracking-wider text-teal-300">
                          1. Yıl En Avantajlı Seçenek ({carResult.year1_months}{" "}
                          aylık kıst amortisman)
                        </div>
                        <div className="text-base font-bold mt-0.5">
                          {carResult.recommended_option === "ExpenseUpToCap"
                            ? "ÖTV + KDV'yi Sınıra Kadar Doğrudan Gider Yaz (ExpenseUpToCap)"
                            : "ÖTV + KDV'yi 254 Taşıtlar Maliyetine Ekle (CapitalizeTo254)"}
                        </div>
                      </div>
                    </div>
                    <div className="rounded-xl bg-white/10 border border-white/15 px-4 py-2.5 text-right">
                      <div className="text-[11px] text-slate-300">
                        1. Yıl Ek Vergi Avantajı
                      </div>
                      <div className="text-xl font-bold font-mono tabular-nums text-[#14B8A6]">
                        +{formatTry(carResult.year1_tax_shield_advantage_try)} ₺
                      </div>
                    </div>
                  </div>

                  {/* Side-by-Side Comparison */}
                  <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
                    <CarOptionCard
                      title="Seçenek A: ÖTV + KDV Doğrudan Gider"
                      subtitle="GVK md. 40/1 üst sınırına kadar doğrudan gider + vergisiz bedel üzerinden amortisman"
                      option={carResult.expense_up_to_cap}
                      recommended={
                        carResult.recommended_option === "ExpenseUpToCap"
                      }
                    />
                    <CarOptionCard
                      title="Seçenek B: 254 Taşıtlar Maliyete Ekle"
                      subtitle="GVK md. 40/7 toplam bedel (ÖTV+KDV dahil) üzerinden 5 yıllık kıst amortisman"
                      option={carResult.capitalize_to_254}
                      recommended={
                        carResult.recommended_option === "CapitalizeTo254"
                      }
                    />
                  </div>
                </>
              )}
            </div>
          )}

          {/* Mode B: Şahıs vs. Limited */}
          {simMode === "entity" && (
            <div className="space-y-5">
              <div className="bg-white rounded-2xl border border-slate-200 shadow-sm p-5">
                <h2 className="text-base font-bold text-[#0F1E36]">
                  Şahıs İşletmesi vs. Limited Şirket Vergi Yükü Simülatörü
                </h2>
                <p className="text-xs text-slate-500 mt-0.5">
                  2026 GVK md. 103 artan oranlı Gelir Vergisi (%15 – %40) ile
                  Kurumlar Vergisi (%25) + kâr dağıtım stopajını (%15) karşılaştırır.
                </p>

                <div className="mt-4 grid grid-cols-1 sm:grid-cols-3 gap-4">
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Yıllık Net Ticari Kâr (TRY)
                    </label>
                    <input
                      type="text"
                      value={entityForm.annual_net_profit_try}
                      onChange={(e) =>
                        setEntityForm((p) => ({
                          ...p,
                          annual_net_profit_try: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Kurumlar Vergisi Oranı (örn. 0,25)
                    </label>
                    <input
                      type="text"
                      value={entityForm.corporate_tax_rate}
                      onChange={(e) =>
                        setEntityForm((p) => ({
                          ...p,
                          corporate_tax_rate: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-semibold text-slate-600 mb-1">
                      Kâr Dağıtım Stopajı (örn. 0,15 veya 0)
                    </label>
                    <input
                      type="text"
                      value={entityForm.dividend_withholding_rate}
                      onChange={(e) =>
                        setEntityForm((p) => ({
                          ...p,
                          dividend_withholding_rate: e.target.value,
                        }))
                      }
                      className="w-full rounded-xl border border-slate-300 px-3 py-2 text-xs font-mono tabular-nums text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                </div>

                <div className="mt-4 flex flex-wrap items-center justify-between gap-2">
                  <div className="inline-flex items-center gap-1.5 text-[11px] text-slate-500">
                    <Info className="h-3.5 w-3.5 text-[#0D9488]" />
                    Kâr dağıtımı yapılmayacaksa stopaj oranını{" "}
                    <strong className="font-mono">0</strong> girebilirsiniz.
                  </div>
                  <button
                    type="button"
                    disabled={simBusy}
                    onClick={() => void runEntitySim()}
                    className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-5 py-2 text-xs font-semibold text-white transition-colors shadow-sm"
                  >
                    <Scale className="h-4 w-4" />
                    {simBusy ? "Hesaplanıyor..." : "Şahıs vs. Ltd Karşılaştır"}
                  </button>
                </div>
              </div>

              {entityResult && (
                <>
                  <div className="rounded-2xl bg-[#0F1E36] text-white p-5 flex flex-wrap items-center justify-between gap-4 shadow-sm">
                    <div className="flex items-start gap-3">
                      <Building2 className="h-6 w-6 text-[#14B8A6] shrink-0 mt-0.5" />
                      <div>
                        <div className="text-[11px] font-semibold uppercase tracking-wider text-teal-300">
                          {formatTry(entityResult.annual_net_profit_try)} ₺
                          Yıllık Kâr İçin Vergi Önerisi
                        </div>
                        <div className="text-base font-bold mt-0.5">
                          {entityResult.recommended_entity === "Limited"
                            ? "Limited Şirket (Ltd. Şti.) Daha Avantajlı"
                            : "Şahıs İşletmesi Daha Avantajlı"}
                        </div>
                      </div>
                    </div>
                    <div className="rounded-xl bg-white/10 border border-white/15 px-4 py-2.5 text-right">
                      <div className="text-[11px] text-slate-300">
                        Yıllık Vergi Tasarrufu
                      </div>
                      <div className="text-xl font-bold font-mono tabular-nums text-[#14B8A6]">
                        {formatTry(entityResult.tax_difference_try)} ₺
                      </div>
                    </div>
                  </div>

                  <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
                    {/* Şahıs Card */}
                    <div
                      className={`bg-white rounded-2xl border p-5 shadow-sm ${
                        entityResult.recommended_entity === "Sahis"
                          ? "border-[#0D9488] ring-2 ring-[#0D9488]/20"
                          : "border-slate-200"
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        <h3 className="text-sm font-bold text-[#0F1E36]">
                          Şahıs İşletmesi (GVK md. 103 Dilimli)
                        </h3>
                        {entityResult.recommended_entity === "Sahis" && (
                          <span className="rounded-md bg-teal-50 border border-teal-200 px-2 py-0.5 text-[11px] font-semibold text-[#0F766E]">
                            Önerilen
                          </span>
                        )}
                      </div>
                      <div className="mt-4 space-y-2.5 text-xs">
                        <div className="flex justify-between py-1.5 border-b border-slate-100">
                          <span className="text-slate-600">
                            Hesaplanan Gelir Vergisi
                          </span>
                          <span className="font-mono tabular-nums font-bold text-[#0F1E36]">
                            {formatTry(entityResult.sahis_income_tax_try)} ₺
                          </span>
                        </div>
                        <div className="flex justify-between py-1.5">
                          <span className="text-slate-600">
                            Efektif Vergi Oranı
                          </span>
                          <span className="font-mono tabular-nums font-semibold text-[#0D9488]">
                            {formatRatioPercent(
                              entityResult.sahis_effective_rate
                            )}
                          </span>
                        </div>
                      </div>
                    </div>

                    {/* Limited Card */}
                    <div
                      className={`bg-white rounded-2xl border p-5 shadow-sm ${
                        entityResult.recommended_entity === "Limited"
                          ? "border-[#0D9488] ring-2 ring-[#0D9488]/20"
                          : "border-slate-200"
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        <h3 className="text-sm font-bold text-[#0F1E36]">
                          Limited Şirket (KV + Kâr Dağıtım Stopajı)
                        </h3>
                        {entityResult.recommended_entity === "Limited" && (
                          <span className="rounded-md bg-teal-50 border border-teal-200 px-2 py-0.5 text-[11px] font-semibold text-[#0F766E]">
                            Önerilen
                          </span>
                        )}
                      </div>
                      <div className="mt-4 space-y-2.5 text-xs">
                        <div className="flex justify-between py-1.5 border-b border-slate-100">
                          <span className="text-slate-600">
                            Kurumlar Vergisi
                          </span>
                          <span className="font-mono tabular-nums font-semibold text-[#0F1E36]">
                            {formatTry(entityResult.ltd_corporate_tax_try)} ₺
                          </span>
                        </div>
                        <div className="flex justify-between py-1.5 border-b border-slate-100">
                          <span className="text-slate-600">
                            Kâr Dağıtım Stopajı
                          </span>
                          <span className="font-mono tabular-nums font-semibold text-[#0F1E36]">
                            {formatTry(
                              entityResult.ltd_dividend_withholding_try
                            )}{" "}
                            ₺
                          </span>
                        </div>
                        <div className="flex justify-between py-1.5 border-b border-slate-100">
                          <span className="text-slate-700 font-semibold">
                            Toplam Limited Vergi Yükü
                          </span>
                          <span className="font-mono tabular-nums font-bold text-[#0F1E36]">
                            {formatTry(entityResult.ltd_total_tax_try)} ₺
                          </span>
                        </div>
                        <div className="flex justify-between py-1.5">
                          <span className="text-slate-600">
                            Efektif Vergi Oranı
                          </span>
                          <span className="font-mono tabular-nums font-semibold text-[#0D9488]">
                            {formatRatioPercent(
                              entityResult.ltd_effective_rate
                            )}
                          </span>
                        </div>
                      </div>
                    </div>
                  </div>
                </>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
}

function CarOptionCard({
  title,
  subtitle,
  option,
  recommended,
}: {
  title: string;
  subtitle: string;
  option: CarPurchaseOptionSummary;
  recommended: boolean;
}) {
  return (
    <div
      className={`bg-white rounded-2xl border p-5 shadow-sm ${
        recommended
          ? "border-[#0D9488] ring-2 ring-[#0D9488]/20"
          : "border-slate-200"
      }`}
    >
      <div className="flex items-start justify-between gap-2">
        <div>
          <h3 className="text-sm font-bold text-[#0F1E36]">{title}</h3>
          <p className="text-[11px] text-slate-500 mt-0.5">{subtitle}</p>
        </div>
        {recommended && (
          <span className="shrink-0 rounded-md bg-teal-50 border border-teal-200 px-2 py-0.5 text-[11px] font-semibold text-[#0F766E]">
            Önerilen
          </span>
        )}
      </div>

      <div className="mt-4 space-y-2 text-xs">
        <div className="flex justify-between py-1.5 border-b border-slate-100">
          <span className="text-slate-600">1. Yıl Doğrudan İndirilebilir</span>
          <span className="font-mono tabular-nums text-[#0F1E36]">
            {formatTry(option.year1_direct_expense_deductible_try)} ₺
          </span>
        </div>
        <div className="flex justify-between py-1.5 border-b border-slate-100">
          <span className="text-slate-600">1. Yıl Doğrudan KKEG</span>
          <span className="font-mono tabular-nums text-amber-700">
            {formatTry(option.year1_direct_expense_kkeg_try)} ₺
          </span>
        </div>
        <div className="flex justify-between py-1.5 border-b border-slate-100">
          <span className="text-slate-600">
            1. Yıl İndirilebilir Amortisman
          </span>
          <span className="font-mono tabular-nums text-[#0F1E36]">
            {formatTry(option.year1_depreciation_deductible_try)} ₺
          </span>
        </div>
        <div className="flex justify-between py-1.5 border-b border-slate-100">
          <span className="text-slate-600">1. Yıl Amortisman KKEG</span>
          <span className="font-mono tabular-nums text-amber-700">
            {formatTry(option.year1_depreciation_kkeg_try)} ₺
          </span>
        </div>
        <div className="flex justify-between py-1.5 border-b border-slate-100">
          <span className="font-semibold text-slate-700">
            1. Yıl Toplam İndirilebilir Gider
          </span>
          <span className="font-mono tabular-nums font-bold text-[#0F1E36]">
            {formatTry(option.year1_total_deductible_try)} ₺
          </span>
        </div>
        <div className="flex justify-between py-1.5 border-b border-slate-100">
          <span className="font-semibold text-slate-700">
            1. Yıl Toplam KKEG
          </span>
          <span className="font-mono tabular-nums font-semibold text-amber-800">
            {formatTry(option.year1_total_kkeg_try)} ₺
          </span>
        </div>
        <div className="flex justify-between pt-2">
          <span className="font-bold text-[#0F1E36]">
            1. Yıl Vergi Kalkanı (Tasarruf)
          </span>
          <span className="font-mono tabular-nums text-base font-bold text-[#0D9488]">
            {formatTry(option.year1_tax_shield_try)} ₺
          </span>
        </div>
      </div>
    </div>
  );
}
