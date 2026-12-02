export const API_BASE_URL =
  process.env.NEXT_PUBLIC_API_URL?.replace(/\/+$/, "") ||
  "http://localhost:8080";

export type Role = "OfficeOwner" | "Accountant" | "Intern" | "ClientReadOnly";

export type PlanTier = "Ofis30" | "Ofis75" | "Ofis150" | "Kurumsal";

export type BookType = "Bilanco" | "Isletme" | "SerbestMeslek";

export type EntityType =
  | "Sahis"
  | "Ltd"
  | "As"
  | "DernekIktisadiIsletme";

export type FleetType = "None" | "PassengerOnly" | "CommercialOnly" | "Mixed";

export type KkegExpensePolicy = "SubAccount770" | "SubAccount689";

export type AccountSource =
  | "LucaImport"
  | "LucaDefaultTemplate"
  | "AutoAllocated";

export type ApprovalStatus = "Draft" | "Approved" | "Exported";

export interface LoginRequest {
  email: string;
  password: string;
}

export interface LoginResponse {
  token: string;
  tenant_id: string;
  user_id: string;
  role: Role;
}

export interface PlanLimits {
  tier: PlanTier;
  monthly_price_try: string;
  max_companies: number;
  max_users: number;
  monthly_ocr_limit: number;
  ocr_grace_percent: number;
}

export interface TenantUsage {
  active_companies: number;
  active_users: number;
  monthly_ocr_used: number;
  monthly_deterministic_docs: number;
}

export interface BillingStatusResponse {
  plan_limits: PlanLimits;
  usage: TenantUsage;
}

export interface CompanyProfile {
  vkn: string | null;
  tckn: string | null;
  sgk_workplace_nos: string[];
  primary_nace: string;
  secondary_naces: string[];
  book_type: BookType;
  entity_type: EntityType;
  is_edefter_subject: boolean;
  fleet_type: FleetType;
  is_passenger_car_cap_exempt: boolean;
  kkeg_policy: KkegExpensePolicy;
}

export interface CompanyRecord {
  id: string;
  tenant_id: string;
  title: string;
  tax_office: string;
  tax_year: number | null;
  profile: CompanyProfile;
}

export interface CreateFromVergiLevhasiRequest {
  text: string;
  book_type?: BookType;
  entity_type?: EntityType;
  fleet_type?: FleetType;
  is_edefter_subject?: boolean;
  is_passenger_car_cap_exempt?: boolean;
  kkeg_policy?: KkegExpensePolicy;
}

export interface CompanyAccount {
  root_code: string;
  account_code: string;
  name: string;
  counterparty_vkn: string | null;
  source: AccountSource;
}

export interface ImportLucaResponse {
  imported_count: number;
  accounts: CompanyAccount[];
}

export interface UploadDocumentResponse {
  documents_created: number;
  vouchers_created: number;
  single_entry_created: number;
  pending_cash_settlement: number;
  jobs_queued: number;
  warnings: string[];
}

export type SingleEntryKind = "Income" | "Expense";

export type DefterBeyanCategory =
  | "MalAlisi"
  | "GenelGider"
  | "AkaryakitGideri"
  | "KiraGideri"
  | "PersonelSgkGideri"
  | "MalSatisi"
  | "HizmetGeliri"
  | "SerbestMeslekKazanci"
  | "Iade";

export interface SingleEntryRecord {
  id: string;
  document_id: string;
  book_type: BookType;
  kind: SingleEntryKind;
  category: DefterBeyanCategory;
  document_date: string;
  record_date: string;
  description: string;
  net_deductible_try: string;
  vat_rate: string;
  vat_deductible_try: string;
  vat2_pending_try: string;
  kkeg_try: string;
  withholding_stopaj_try: string;
  counterparty_vkn: string | null;
}

export interface SingleEntryPeriodSummary {
  total_income_try: string;
  total_deductible_expense_try: string;
  total_kkeg_try: string;
  total_vat_output_try: string;
  total_vat_input_try: string;
  total_vat2_pending_try: string;
  net_profit_try: string;
}

export interface SingleEntryResponse {
  records: SingleEntryRecord[];
  summary: SingleEntryPeriodSummary;
}

export interface ExportGibBdpOptions {
  type: "kdv1" | "kdv2";
  year?: number;
  month?: number;
  prevCarriedVat?: string;
}

export interface JournalLine {
  account_code: string;
  description: string;
  debit_try: string;
  credit_try: string;
  orig_currency: string | null;
  orig_amount: string | null;
  fx_rate: string | null;
  is_memo_account: boolean;
}

export interface JournalEntry {
  id: string;
  document_id: string;
  document_date: string;
  posting_date: string;
  entry_version: number;
  approval_status: ApprovalStatus;
  description: string;
  lines: JournalLine[];
}

export interface PreFlightIssueDto {
  entry_id: string;
  severity: "error" | "warning" | string;
  code: string;
  message: string;
}

export interface AuditLogEntry {
  id: string;
  tenant_id: string;
  actor_user_id: string;
  action: string;
  entity_id: string;
  created_at: string;
}

// ---------------------------------------------------------------------------
// Phase 2 DTOs (Bank & Mizan, Corporate Tax FGK/Asgari KV, Vault & E-Tebligat)
// ---------------------------------------------------------------------------

export interface BankImportResponse {
  transactions_parsed: number;
  vouchers_created: number;
}

export interface TrialBalanceRow {
  account_code: string;
  total_debit_try: string;
  total_credit_try: string;
  debit_balance_try: string;
  credit_balance_try: string;
}

export interface TrialBalanceWarning {
  account_code: string;
  code: string;
  message: string;
}

export interface TrialBalanceReport {
  rows: TrialBalanceRow[];
  grand_debit_try: string;
  grand_credit_try: string;
  is_balanced: boolean;
  warnings: TrialBalanceWarning[];
}

export interface CorporateTaxCalcRequest {
  equity_try?: string;
  foreign_liabilities_try?: string;
  total_financing_expenses_try?: string;
  commercial_profit_try: string;
  kkeg_try?: string;
  exemptions_and_deductions_try?: string;
  prior_year_losses_try?: string;
  asgari_kv_exempt_deductions_try?: string;
  export_profit_try?: string;
  manufacturing_profit_try?: string;
  standard_rate?: string;
}

export interface FgkResult {
  excess_liabilities_try: string;
  excess_ratio: string;
  restricted_base_try: string;
  fgk_kkeg_try: string;
  deductible_financing_expenses_try: string;
}

export interface CorporateTaxResult {
  regular_tax_base_try: string;
  export_tax_base_try: string;
  manufacturing_tax_base_try: string;
  general_tax_base_try: string;
  export_rate: string;
  manufacturing_rate: string;
  standard_rate: string;
  export_kv_try: string;
  manufacturing_kv_try: string;
  general_kv_try: string;
  calculated_regular_kv_try: string;
  asgari_tax_base_try: string;
  asgari_kv_try: string;
  asgari_kv_triggered: boolean;
  final_kv_payable_try: string;
}

export interface CorporateTaxCalcResponse {
  fgk: FgkResult;
  total_kkeg_try: string;
  corporate_tax: CorporateTaxResult;
}

export type VaultExpiryStatus = "ok" | "expiring_30d" | "expired";

export interface CreateVaultEntryRequest {
  label: string;
  portal_type: string;
  username: string;
  secret: string;
  expires_at?: string | null;
}

export interface VaultEntryView {
  id: string;
  label: string;
  portal_type: string;
  username: string;
  expires_at: string | null;
  expiry_status: VaultExpiryStatus | string;
  days_remaining: number | null;
}

export interface RevealVaultEntryResponse {
  id: string;
  secret: string;
}

export type ENotificationStatus = "unread" | "read" | "actioned";

export interface CreateENotificationRequest {
  sender: string;
  subject: string;
  reference_no?: string | null;
  sent_date: string;
  status?: ENotificationStatus;
}

export interface ENotificationRecord {
  id: string;
  tenant_id: string;
  company_id: string;
  sender: string;
  subject: string;
  reference_no: string | null;
  sent_date: string;
  deemed_served_date: string;
  objection_deadline: string;
  status: ENotificationStatus;
  created_at: string;
}

export class ApiClientError extends Error {
  status: number;
  issues?: PreFlightIssueDto[];

  constructor(status: number, message: string, issues?: PreFlightIssueDto[]) {
    super(message);
    this.name = "ApiClientError";
    this.status = status;
    this.issues = issues;
  }
}

async function parseErrorResponse(res: Response): Promise<ApiClientError> {
  try {
    const body = (await res.json()) as {
      error?: string;
      issues?: PreFlightIssueDto[];
    };
    return new ApiClientError(
      res.status,
      body.error || `API hatası (HTTP ${res.status})`,
      body.issues
    );
  } catch {
    return new ApiClientError(
      res.status,
      `API yanıtı okunamadı (HTTP ${res.status})`
    );
  }
}

function authHeaders(token: string, extra?: Record<string, string>): HeadersInit {
  return {
    Authorization: `Bearer ${token}`,
    ...extra,
  };
}

export async function login(payload: LoginRequest): Promise<LoginResponse> {
  const res = await fetch(`${API_BASE_URL}/api/v1/auth/login`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as LoginResponse;
}

export async function getBillingStatus(
  token: string
): Promise<BillingStatusResponse> {
  const res = await fetch(`${API_BASE_URL}/api/v1/billing/status`, {
    headers: authHeaders(token),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as BillingStatusResponse;
}

export async function listCompanies(token: string): Promise<CompanyRecord[]> {
  const res = await fetch(`${API_BASE_URL}/api/v1/companies`, {
    headers: authHeaders(token),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as CompanyRecord[];
}

export async function createCompanyFromVergiLevhasi(
  token: string,
  payload: CreateFromVergiLevhasiRequest
): Promise<CompanyRecord> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/from-vergi-levhasi`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(payload),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as CompanyRecord;
}

export async function listCompanyAccounts(
  token: string,
  companyId: string
): Promise<CompanyAccount[]> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/accounts`,
    {
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as CompanyAccount[];
}

export async function importLucaAccounts(
  token: string,
  companyId: string,
  csvBody: string | ArrayBuffer
): Promise<ImportLucaResponse> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/accounts/import-luca`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "text/csv; charset=utf-8" }),
      body: csvBody,
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ImportLucaResponse;
}

export async function uploadDocument(
  token: string,
  companyId: string,
  filename: string,
  data: ArrayBuffer | Uint8Array | string,
  paymentDate?: string
): Promise<UploadDocumentResponse> {
  const safeFilename = filename.replace(/[^\x20-\x7E]/g, "_");
  const body: BodyInit =
    data instanceof Uint8Array
      ? (data.buffer.slice(
          data.byteOffset,
          data.byteOffset + data.byteLength
        ) as ArrayBuffer)
      : data;

  const extraHeaders: Record<string, string> = {
    "Content-Type": "application/octet-stream",
    "X-Filename": safeFilename || "invoice.xml",
  };
  if (paymentDate && paymentDate.trim().length > 0) {
    extraHeaders["X-Payment-Date"] = paymentDate.trim();
  }

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/documents/upload`,
    {
      method: "POST",
      headers: authHeaders(token, extraHeaders),
      body,
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as UploadDocumentResponse;
}

export async function listSingleEntry(
  token: string,
  companyId: string
): Promise<SingleEntryResponse> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/single-entry`,
    {
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as SingleEntryResponse;
}

export async function listVouchers(
  token: string,
  companyId: string
): Promise<JournalEntry[]> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/vouchers`,
    {
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as JournalEntry[];
}

export async function approveVoucher(
  token: string,
  companyId: string,
  voucherId: string
): Promise<JournalEntry> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/vouchers/${voucherId}/approve`,
    {
      method: "POST",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as JournalEntry;
}

export async function reopenVoucher(
  token: string,
  companyId: string,
  voucherId: string
): Promise<JournalEntry> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/vouchers/${voucherId}/reopen`,
    {
      method: "POST",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as JournalEntry;
}

export async function exportLuca(
  token: string,
  companyId: string,
  format: "xlsx" | "csv"
): Promise<{ blob: Blob; filename: string }> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/exports/luca?format=${format}`,
    {
      method: "POST",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);

  const disposition = res.headers.get("Content-Disposition") || "";
  const match = disposition.match(/filename="([^"]+)"/i);
  const filename = match?.[1] || `luca_aktarim.${format}`;
  const blob = await res.blob();
  return { blob, filename };
}

export async function exportGibBdpXml(
  token: string,
  companyId: string,
  options: ExportGibBdpOptions
): Promise<{ blob: Blob; filename: string }> {
  const params = new URLSearchParams();
  params.set("type", options.type);
  if (options.year !== undefined) params.set("year", String(options.year));
  if (options.month !== undefined) params.set("month", String(options.month));
  if (
    options.prevCarriedVat !== undefined &&
    options.prevCarriedVat.trim() !== ""
  ) {
    params.set("prev_carried_vat", options.prevCarriedVat.trim());
  }

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/exports/gib-bdp?${params.toString()}`,
    {
      method: "POST",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);

  const disposition = res.headers.get("Content-Disposition") || "";
  const match = disposition.match(/filename="([^"]+)"/i);
  const filename = match?.[1] || `gib_bdp_${options.type}.xml`;
  const blob = await res.blob();
  return { blob, filename };
}

export async function exportLucaIsletmeCsv(
  token: string,
  companyId: string
): Promise<{ blob: Blob; filename: string }> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/exports/luca-isletme`,
    {
      method: "POST",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);

  const disposition = res.headers.get("Content-Disposition") || "";
  const match = disposition.match(/filename="([^"]+)"/i);
  const filename = match?.[1] || "luca_isletme.csv";
  const blob = await res.blob();
  return { blob, filename };
}

export async function listAuditLogs(token: string): Promise<AuditLogEntry[]> {
  const res = await fetch(`${API_BASE_URL}/api/v1/audit-logs`, {
    headers: authHeaders(token),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as AuditLogEntry[];
}

// ---------------------------------------------------------------------------
// Phase 2 API Clients
// ---------------------------------------------------------------------------

export async function importBankStatement(
  token: string,
  companyId: string,
  filename: string,
  data: ArrayBuffer | Uint8Array | string,
  bankAccount = "102.01"
): Promise<BankImportResponse> {
  const safeFilename = filename.replace(/[^\x20-\x7E]/g, "_");
  const body: BodyInit =
    data instanceof Uint8Array
      ? (data.buffer.slice(
          data.byteOffset,
          data.byteOffset + data.byteLength
        ) as ArrayBuffer)
      : data;

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/bank/import`,
    {
      method: "POST",
      headers: authHeaders(token, {
        "Content-Type": "application/octet-stream",
        "X-Filename": safeFilename || "statement.csv",
        "X-Bank-Account": bankAccount.trim() || "102.01",
      }),
      body,
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as BankImportResponse;
}

export async function getTrialBalance(
  token: string,
  companyId: string
): Promise<TrialBalanceReport> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/trial-balance`,
    {
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as TrialBalanceReport;
}

export async function calculateCorporateTax(
  token: string,
  companyId: string,
  payload: CorporateTaxCalcRequest
): Promise<CorporateTaxCalcResponse> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/tax/corporate-calc`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(payload),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as CorporateTaxCalcResponse;
}

export async function listVaultEntries(
  token: string,
  companyId: string
): Promise<VaultEntryView[]> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/vault`,
    {
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as VaultEntryView[];
}

export async function createVaultEntry(
  token: string,
  companyId: string,
  payload: CreateVaultEntryRequest
): Promise<VaultEntryView> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/vault`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(payload),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as VaultEntryView;
}

export async function revealVaultSecret(
  token: string,
  companyId: string,
  entryId: string
): Promise<RevealVaultEntryResponse> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/vault/${entryId}/reveal`,
    {
      method: "POST",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as RevealVaultEntryResponse;
}

export async function listENotifications(
  token: string,
  companyId: string
): Promise<ENotificationRecord[]> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/e-notifications`,
    {
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ENotificationRecord[];
}

export async function createENotification(
  token: string,
  companyId: string,
  payload: CreateENotificationRequest
): Promise<ENotificationRecord> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/e-notifications`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(payload),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ENotificationRecord;
}

/**
 * Parses a decimal string (e.g. "1234.50") into integer kuruş (BigInt) without floating-point drift.
 */
export function parseDecimalToKurus(value: string): bigint {
  const trimmed = value.trim();
  if (!trimmed) return 0n;
  const negative = trimmed.startsWith("-");
  const unsigned = negative ? trimmed.slice(1) : trimmed;
  const [intPart = "0", fracPart = ""] = unsigned.split(".");
  const cleanInt = intPart.replace(/[^0-9]/g, "") || "0";
  const cleanFrac = fracPart.replace(/[^0-9]/g, "").padEnd(2, "0").slice(0, 2);
  const kurus = BigInt(cleanInt) * 100n + BigInt(cleanFrac);
  return negative ? -kurus : kurus;
}

/**
 * Formats integer kuruş into Turkish currency string (e.g. "1.200,00").
 */
export function formatKurusTr(kurus: bigint): string {
  const negative = kurus < 0n;
  const abs = negative ? -kurus : kurus;
  const whole = abs / 100n;
  const frac = (abs % 100n).toString().padStart(2, "0");
  const wholeFormatted = whole
    .toString()
    .replace(/\B(?=(\d{3})+(?!\d))/g, ".");
  return `${negative ? "-" : ""}${wholeFormatted},${frac}`;
}

export function formatTry(value: string): string {
  return formatKurusTr(parseDecimalToKurus(value));
}

export function sumTryKurus(values: string[]): bigint {
  return values.reduce((acc, v) => acc + parseDecimalToKurus(v), 0n);
}

export function roleLabelTr(role: Role): string {
  switch (role) {
    case "OfficeOwner":
      return "Ofis Sahibi (SMMM)";
    case "Accountant":
      return "SMMM / Muhasebeci";
    case "Intern":
      return "Stajyer";
    case "ClientReadOnly":
      return "Mükellef (Salt Okunur)";
  }
}

export function canApproveOrExport(role: Role): boolean {
  return role === "OfficeOwner" || role === "Accountant";
}

export function defterBeyanCategoryLabelTr(
  category: DefterBeyanCategory
): string {
  switch (category) {
    case "MalAlisi":
      return "Mal Alışı";
    case "GenelGider":
      return "Genel Gider";
    case "AkaryakitGideri":
      return "Akaryakıt Gideri";
    case "KiraGideri":
      return "Kira Gideri";
    case "PersonelSgkGideri":
      return "Personel / SGK";
    case "MalSatisi":
      return "Mal Satışı";
    case "HizmetGeliri":
      return "Hizmet Geliri";
    case "SerbestMeslekKazanci":
      return "Serbest Meslek Kazancı";
    case "Iade":
      return "İade";
  }
}

export const SAMPLE_VERGI_LEVHASI = `VERGİ LEVHASI
VERGİ DAİRESİ: KADIKÖY VERGİ DAİRESİ
VERGİ KİMLİK NO: 4810058590
TİCARET UNVANI: MUHASİP BİLİŞİM LTD. ŞTİ.
TAKVİM YILI: 2026
ANA FAALİYET KODU VE ADI: 62.01.01 Bilgisayar programlama faaliyetleri`;

export const SAMPLE_LUCA_CSV = `KOD;AD;
100.01;KASA TL;
102.01;BANKALAR TL;
108.01;POS TAHSILATLARI;
120.01;ALICILAR;
191.20;INDIRILECEK KDV %20;
191.90;ODEME SARTLI KDV-2;
320.01;SATICILAR;
360.01;ODENECEK VERGI VE FONLAR;
361.01;ODENECEK SGK PRIMLERI;
770;GENEL YONETIM GIDERLERI;
770.99;KKEG GIDERLERI;
780.01;BANKA KOMISYON VE FINANSMAN GIDERLERI;
950.01;KKEG NAZIM BORC;
951.01;KKEG NAZIM ALACAK;`;

export function buildSampleFuelUblXml(
  buyerTaxId: string,
  buyerTitle: string
): { filename: string; xml: string } {
  const ettn =
    typeof crypto !== "undefined" && "randomUUID" in crypto
      ? crypto.randomUUID()
      : `e4b1c2d3-${Date.now().toString(16).slice(-4)}-4a1b-9c2d-0123456789ab`;
  const seq = String(Math.floor(100000000 + Math.random() * 899999999));
  const schemeId = buyerTaxId.length === 11 ? "TCKN" : "VKN";
  const escapedTitle = buyerTitle
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");

  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
         xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
         xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>SHL2026${seq}</cbc:ID>
  <cbc:UUID>${ettn}</cbc:UUID>
  <cbc:IssueDate>2026-03-15</cbc:IssueDate>
  <cbc:InvoiceTypeCode>SATIS</cbc:InvoiceTypeCode>
  <cbc:DocumentCurrencyCode>TRY</cbc:DocumentCurrencyCode>
  <cac:AccountingSupplierParty>
    <cac:Party>
      <cac:PartyIdentification>
        <cbc:ID schemeID="VKN">6490039946</cbc:ID>
      </cac:PartyIdentification>
      <cac:PartyName>
        <cbc:Name>SHELL TURCAS PETROL A.S.</cbc:Name>
      </cac:PartyName>
    </cac:Party>
  </cac:AccountingSupplierParty>
  <cac:AccountingCustomerParty>
    <cac:Party>
      <cac:PartyIdentification>
        <cbc:ID schemeID="${schemeId}">${buyerTaxId}</cbc:ID>
      </cac:PartyIdentification>
      <cac:PartyName>
        <cbc:Name>${escapedTitle}</cbc:Name>
      </cac:PartyName>
    </cac:Party>
  </cac:AccountingCustomerParty>
  <cac:LegalMonetaryTotal>
    <cbc:PayableAmount currencyID="TRY">1200.00</cbc:PayableAmount>
  </cac:LegalMonetaryTotal>
  <cac:InvoiceLine>
    <cbc:ID>1</cbc:ID>
    <cbc:InvoicedQuantity unitCode="LTR">25</cbc:InvoicedQuantity>
    <cbc:LineExtensionAmount currencyID="TRY">1000.00</cbc:LineExtensionAmount>
    <cac:TaxTotal>
      <cbc:TaxAmount currencyID="TRY">200.00</cbc:TaxAmount>
      <cac:TaxSubtotal>
        <cbc:TaxAmount currencyID="TRY">200.00</cbc:TaxAmount>
        <cbc:Percent>20</cbc:Percent>
        <cac:TaxCategory>
          <cac:TaxScheme>
            <cbc:Name>KDV</cbc:Name>
            <cbc:TaxTypeCode>0015</cbc:TaxTypeCode>
          </cac:TaxScheme>
        </cac:TaxCategory>
      </cac:TaxSubtotal>
    </cac:TaxTotal>
    <cac:Item>
      <cbc:Name>Motorin Akaryakıt</cbc:Name>
    </cac:Item>
    <cac:Price>
      <cbc:PriceAmount currencyID="TRY">40.00</cbc:PriceAmount>
    </cac:Price>
  </cac:InvoiceLine>
</Invoice>`;

  return {
    filename: `shell_akaryakit_${seq.slice(-5)}.xml`,
    xml,
  };
}

export function buildSampleBankStatementCsv(): {
  filename: string;
  csv: string;
} {
  const csv = [
    "Tarih;Aciklama;Tutar;Yon;Vkn;Referans",
    "2026-03-10;Müşteri Tahsilatı - ABC Yazılım A.Ş.;85000.00;Alacak;1234567890;EFT-20260310-01",
    "2026-03-10;Banka EFT Masrafı;24.50;Borç;;EFT-FEE-01",
    "2026-03-12;Shell Turcas Akaryakıt Ödemesi;1200.00;Borç;6490039946;HAV-20260312-02",
    "2026-03-15;SGK Prim Ödemesi;14850.00;Borç;;SGK-202603-01",
    "2026-03-15;Ofis Kira Ödemesi;22500.00;Borç;;KIRA-202603",
  ].join("\n");

  return {
    filename: "garanti_ekstre_2026_03.csv",
    csv,
  };
}
