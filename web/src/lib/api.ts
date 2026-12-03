export const API_BASE_URL =
  process.env.NEXT_PUBLIC_API_URL?.replace(/\/+$/, "") || "";

export type Role =
  | "PlatformAdmin"
  | "OfficeOwner"
  | "Accountant"
  | "Intern"
  | "ClientReadOnly";

export type PlanTier =
  | "Ofis30"
  | "Ofis50"
  | "Ofis75"
  | "Ofis100"
  | "Ofis150"
  | "Kurumsal";

export interface MerdibanPlanInfo {
  tier: PlanTier;
  name: string;
  companiesLabel: string;
  maxCompanies: number | null;
  ocrLimitLabel: string;
  monthlyPriceTry: number | null;
  annualPriceTry: number | null;
  perCompanyTry: number | null;
  popular?: boolean;
  isCustomAgreement?: boolean;
}

export const MERDIBAN_PLANS: MerdibanPlanInfo[] = [
  {
    tier: "Ofis30",
    name: "Merdiban 30",
    companiesLabel: "30 Mükellef",
    maxCompanies: 30,
    ocrLimitLabel: "3.000 OCR / ay (100 / şirket)",
    monthlyPriceTry: 5000,
    annualPriceTry: 50000,
    perCompanyTry: 167,
  },
  {
    tier: "Ofis50",
    name: "Merdiban 50",
    companiesLabel: "50 Mükellef",
    maxCompanies: 50,
    ocrLimitLabel: "5.000 OCR / ay (100 / şirket)",
    monthlyPriceTry: 7500,
    annualPriceTry: 75000,
    perCompanyTry: 150,
  },
  {
    tier: "Ofis75",
    name: "Merdiban 75",
    companiesLabel: "75 Mükellef",
    maxCompanies: 75,
    ocrLimitLabel: "7.500 OCR / ay (100 / şirket)",
    monthlyPriceTry: 10500,
    annualPriceTry: 105000,
    perCompanyTry: 140,
    popular: true,
  },
  {
    tier: "Ofis100",
    name: "Merdiban 100",
    companiesLabel: "100 Mükellef",
    maxCompanies: 100,
    ocrLimitLabel: "10.000 OCR / ay (100 / şirket)",
    monthlyPriceTry: 13000,
    annualPriceTry: 130000,
    perCompanyTry: 130,
  },
  {
    tier: "Ofis150",
    name: "Merdiban 150",
    companiesLabel: "150 Mükellef",
    maxCompanies: 150,
    ocrLimitLabel: "15.000 OCR / ay (100 / şirket)",
    monthlyPriceTry: 18000,
    annualPriceTry: 180000,
    perCompanyTry: 120,
  },
  {
    tier: "Kurumsal",
    name: "Merdiban 150+",
    companiesLabel: "150+ Mükellef",
    maxCompanies: null,
    ocrLimitLabel: "Şirket başı 100+ OCR / ay",
    monthlyPriceTry: null,
    annualPriceTry: null,
    perCompanyTry: null,
    isCustomAgreement: true,
  },
];

export type ApplicationStatus =
  | "pending_review"
  | "approved_awaiting_payment"
  | "active"
  | "rejected";

export interface ApplicationView {
  id: string;
  tracking_code: string;
  office_name: string;
  contact_name: string;
  email: string;
  phone: string;
  tax_id: string;
  city: string;
  requested_plan: PlanTier;
  billing_cycle: "monthly" | "annual" | string;
  estimated_companies: number;
  notes: string | null;
  status: ApplicationStatus;
  quoted_amount_try: string;
  payment_reference: string | null;
  payment_iban: string | null;
  payment_recipient: string | null;
  admin_note: string | null;
  activated_tenant_id: string | null;
  created_at: string;
  updated_at: string;
}

export interface SubmitApplicationPayload {
  office_name: string;
  contact_name: string;
  email: string;
  phone: string;
  tax_id: string;
  city: string;
  requested_plan: PlanTier;
  billing_cycle: "monthly" | "annual";
  estimated_companies: number;
  notes?: string;
  password: string;
}

export async function submitApplication(
  payload: SubmitApplicationPayload
): Promise<ApplicationView> {
  const res = await fetch(`${API_BASE_URL}/api/v1/public/applications`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ApplicationView;
}

export async function getApplicationStatus(
  trackingCode: string
): Promise<ApplicationView> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/public/applications/${encodeURIComponent(trackingCode.trim())}`
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ApplicationView;
}

export async function listApplicationsAdmin(
  token: string
): Promise<ApplicationView[]> {
  const res = await fetch(`${API_BASE_URL}/api/v1/admin/applications`, {
    headers: authHeaders(token),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ApplicationView[];
}

export async function approveApplicationAdmin(
  token: string,
  applicationId: string,
  payload: { quoted_amount_try?: string; admin_note?: string }
): Promise<ApplicationView> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/admin/applications/${applicationId}/approve`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(payload),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ApplicationView;
}

export async function rejectApplicationAdmin(
  token: string,
  applicationId: string,
  reason?: string
): Promise<ApplicationView> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/admin/applications/${applicationId}/reject`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify({ reason }),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ApplicationView;
}

export async function confirmPaymentAdmin(
  token: string,
  applicationId: string,
  paymentNote?: string
): Promise<ApplicationView> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/admin/applications/${applicationId}/confirm-payment`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify({ payment_note: paymentNote }),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as ApplicationView;
}

export interface AdminTenantSummary {
  id: string;
  name: string;
  owner_email: string | null;
  plan_tier: PlanTier;
  monthly_price_try: string;
  max_companies: number;
  active_companies: number;
  active_users: number;
  base_ocr_limit: number;
  extra_ocr_credits: number;
  effective_ocr_limit: number;
  monthly_ocr_used: number;
  suspended: boolean;
}

export async function listTenantsAdmin(
  token: string
): Promise<AdminTenantSummary[]> {
  const res = await fetch(`${API_BASE_URL}/api/v1/admin/tenants`, {
    headers: authHeaders(token),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as AdminTenantSummary[];
}

export async function updateTenantAdmin(
  token: string,
  tenantId: string,
  payload: {
    plan_tier?: PlanTier;
    add_ocr_credits?: number;
    extra_ocr_credits?: number;
    suspended?: boolean;
  }
): Promise<AdminTenantSummary> {
  const res = await fetch(`${API_BASE_URL}/api/v1/admin/tenants/${tenantId}`, {
    method: "PATCH",
    headers: authHeaders(token, { "Content-Type": "application/json" }),
    body: JSON.stringify(payload),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as AdminTenantSummary;
}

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

// ---------------------------------------------------------------------------
// Phase 3 DTOs (KDV İade XLSX, SGK Incentives, Adat/Risk, What-If Simulators)
// ---------------------------------------------------------------------------

export type KdvIadeKind = "indirilecek" | "yuklenilen";

export interface YuklenilenKdvRow {
  invoice_date: string;
  invoice_no: string;
  seller_title: string;
  seller_vkn: string;
  item_description: string;
  net_amount_try: string;
  total_vat_try: string;
  loaded_vat_try: string;
  period: string;
}

export interface ExportYuklenilenKdvRequest {
  export_sales_try?: string;
  max_vat_rate?: string;
  rows?: YuklenilenKdvRow[];
}

export interface KdvIadeExportResult {
  blob: Blob;
  filename: string;
  rowCount: number | null;
  totalLoadedVatTry: string | null;
  exceedsStatutoryCap: boolean | null;
}

export interface SgkEmployeeInput {
  full_name: string;
  gross_wage_try: string;
  is_manufacturing_sector: boolean;
  is_additional_hire_6111: boolean;
  is_young_or_female: boolean;
}

export interface SgkIncentiveRequest {
  employees: SgkEmployeeInput[];
}

export interface SgkIncentiveRecommendation {
  full_name: string;
  recommended_law: string;
  monthly_savings_try: string;
  annual_savings_try: string;
  reason: string;
}

export interface SgkIncentiveReport {
  employee_count: number;
  total_monthly_savings_try: string;
  total_annual_savings_try: string;
  recommendations: SgkIncentiveRecommendation[];
}

export interface RiskAdatRequest {
  annual_adat_interest_rate?: string;
  days?: number;
  cash_safe_threshold_try?: string;
  cash_100_balance_try?: string;
  partner_131_balance_try?: string;
  bank_102_balance_try?: string;
  carried_vat_190_try?: string;
  monthly_sales_try?: string;
}

export interface FinancialRiskAlert {
  code: string;
  severity: "CRITICAL" | "HIGH" | "MEDIUM" | "LOW" | string;
  title: string;
  detail: string;
  estimated_tax_exposure_try: string;
}

export interface FinancialRiskReport {
  adat_principal_try: string;
  estimated_adat_interest_try: string;
  estimated_adat_vat_try: string;
  alerts: FinancialRiskAlert[];
}

export interface PassengerCarSimulationRequest {
  base_cost_try: string;
  otv_kdv_try: string;
  acquisition_month: number;
  corporate_tax_rate?: string;
  document_date?: string;
}

export interface CarPurchaseOptionSummary {
  option_name: string;
  year1_direct_expense_deductible_try: string;
  year1_direct_expense_kkeg_try: string;
  year1_depreciation_deductible_try: string;
  year1_depreciation_kkeg_try: string;
  year1_total_deductible_try: string;
  year1_total_kkeg_try: string;
  year1_tax_shield_try: string;
}

export interface CarPurchaseSimulation {
  acquisition_month: number;
  year1_months: number;
  expense_up_to_cap: CarPurchaseOptionSummary;
  capitalize_to_254: CarPurchaseOptionSummary;
  recommended_option: string;
  year1_tax_shield_advantage_try: string;
}

export interface SahisVsLtdSimulationRequest {
  annual_net_profit_try: string;
  corporate_tax_rate?: string;
  dividend_withholding_rate?: string;
}

export interface EntityComparisonSimulation {
  annual_net_profit_try: string;
  sahis_income_tax_try: string;
  sahis_effective_rate: string;
  ltd_corporate_tax_try: string;
  ltd_dividend_withholding_try: string;
  ltd_total_tax_try: string;
  ltd_effective_rate: string;
  recommended_entity: string;
  tax_difference_try: string;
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

export interface UpdateCompanyPayload {
  title?: string;
  tax_office?: string;
  tax_year?: number;
  primary_nace?: string;
  book_type?: BookType;
  entity_type?: EntityType;
  fleet_type?: FleetType;
  is_edefter_subject?: boolean;
  is_passenger_car_cap_exempt?: boolean;
  kkeg_policy?: KkegExpensePolicy;
}

export async function updateCompany(
  token: string,
  companyId: string,
  payload: UpdateCompanyPayload
): Promise<CompanyRecord> {
  const res = await fetch(`${API_BASE_URL}/api/v1/companies/${companyId}`, {
    method: "PATCH",
    headers: authHeaders(token, { "Content-Type": "application/json" }),
    body: JSON.stringify(payload),
  });
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as CompanyRecord;
}

export async function deleteCompany(
  token: string,
  companyId: string
): Promise<void> {
  const res = await fetch(`${API_BASE_URL}/api/v1/companies/${companyId}`, {
    method: "DELETE",
    headers: authHeaders(token),
  });
  if (!res.ok) throw await parseErrorResponse(res);
}

export async function upsertCompanyAccount(
  token: string,
  companyId: string,
  payload: { account_code: string; name: string; counterparty_vkn?: string }
): Promise<CompanyAccount> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/accounts`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(payload),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as CompanyAccount;
}

export async function deleteCompanyAccount(
  token: string,
  companyId: string,
  accountCode: string
): Promise<void> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/accounts/${encodeURIComponent(accountCode)}`,
    {
      method: "DELETE",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
}

export async function clearCompanyAccounts(
  token: string,
  companyId: string
): Promise<void> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/accounts`,
    {
      method: "DELETE",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
}

export async function deleteDraftVoucher(
  token: string,
  companyId: string,
  voucherId: string
): Promise<void> {
  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/vouchers/${voucherId}`,
    {
      method: "DELETE",
      headers: authHeaders(token),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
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

// ---------------------------------------------------------------------------
// Phase 3 API Clients (KDV İade, SGK Teşvik, Mali Risk/Adat, Vergi Simülatörü)
// ---------------------------------------------------------------------------

/**
 * Normalizes Turkish decimal inputs (e.g. "1.250.000,50" or "0,48") to standard
 * dot-decimal strings accepted by Rust `rust_decimal::Decimal`.
 */
export function normalizeDecimalInput(raw: string): string {
  const stripped = raw
    .trim()
    .replace(/\s+/g, "")
    .replace(/[₺TLtl]/g, "");
  if (!stripped) return "0";
  if (stripped.includes(",") && stripped.includes(".")) {
    return stripped.replace(/\./g, "").replace(",", ".");
  }
  if (stripped.includes(",")) {
    return stripped.replace(",", ".");
  }
  return stripped;
}

export async function exportKdvIadeXlsx(
  token: string,
  companyId: string,
  kind: KdvIadeKind,
  yuklenilenOptions?: ExportYuklenilenKdvRequest
): Promise<KdvIadeExportResult> {
  const headers: Record<string, string> = {};
  let body: string | undefined;

  if (kind === "yuklenilen" && yuklenilenOptions) {
    headers["Content-Type"] = "application/json";
    const normalizedPayload: ExportYuklenilenKdvRequest = {
      ...yuklenilenOptions,
      export_sales_try:
        yuklenilenOptions.export_sales_try !== undefined
          ? normalizeDecimalInput(yuklenilenOptions.export_sales_try)
          : undefined,
      max_vat_rate:
        yuklenilenOptions.max_vat_rate !== undefined
          ? normalizeDecimalInput(yuklenilenOptions.max_vat_rate)
          : undefined,
    };
    body = JSON.stringify(normalizedPayload);
  }

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/exports/kdv-iade?kind=${kind}`,
    {
      method: "POST",
      headers: authHeaders(token, headers),
      body,
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);

  const disposition = res.headers.get("Content-Disposition") || "";
  const match = disposition.match(/filename="([^"]+)"/i);
  const defaultName =
    kind === "yuklenilen"
      ? "yuklenilen_kdv_listesi.xlsx"
      : "indirilecek_kdv_listesi.xlsx";
  const filename = match?.[1] || defaultName;

  const rowCountHeader = res.headers.get("x-kdv-iade-row-count");
  const parsedRowCount =
    rowCountHeader !== null && /^\d+$/.test(rowCountHeader.trim())
      ? Number.parseInt(rowCountHeader.trim(), 10)
      : null;

  const totalLoadedVatTry = res.headers.get("x-kdv-iade-total-loaded-vat");
  const exceedsCapHeader = res.headers.get("x-kdv-iade-exceeds-cap");
  const exceedsStatutoryCap =
    exceedsCapHeader === "true"
      ? true
      : exceedsCapHeader === "false"
        ? false
        : null;

  const blob = await res.blob();
  return {
    blob,
    filename,
    rowCount: parsedRowCount,
    totalLoadedVatTry,
    exceedsStatutoryCap,
  };
}

export async function analyzeSgkIncentives(
  token: string,
  companyId: string,
  payload: SgkIncentiveRequest
): Promise<SgkIncentiveReport> {
  const normalizedPayload: SgkIncentiveRequest = {
    employees: payload.employees.map((e) => ({
      ...e,
      gross_wage_try: normalizeDecimalInput(e.gross_wage_try),
    })),
  };

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/analytics/sgk-incentives`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(normalizedPayload),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as SgkIncentiveReport;
}

export async function analyzeFinancialRisks(
  token: string,
  companyId: string,
  payload: RiskAdatRequest = {}
): Promise<FinancialRiskReport> {
  const normalized: RiskAdatRequest = {};
  if (payload.annual_adat_interest_rate !== undefined && payload.annual_adat_interest_rate.trim() !== "") {
    normalized.annual_adat_interest_rate = normalizeDecimalInput(payload.annual_adat_interest_rate);
  }
  if (payload.days !== undefined && Number.isFinite(payload.days)) {
    normalized.days = Math.max(0, Math.trunc(payload.days));
  }
  if (payload.cash_safe_threshold_try !== undefined && payload.cash_safe_threshold_try.trim() !== "") {
    normalized.cash_safe_threshold_try = normalizeDecimalInput(payload.cash_safe_threshold_try);
  }
  if (payload.cash_100_balance_try !== undefined && payload.cash_100_balance_try.trim() !== "") {
    normalized.cash_100_balance_try = normalizeDecimalInput(payload.cash_100_balance_try);
  }
  if (payload.partner_131_balance_try !== undefined && payload.partner_131_balance_try.trim() !== "") {
    normalized.partner_131_balance_try = normalizeDecimalInput(payload.partner_131_balance_try);
  }
  if (payload.bank_102_balance_try !== undefined && payload.bank_102_balance_try.trim() !== "") {
    normalized.bank_102_balance_try = normalizeDecimalInput(payload.bank_102_balance_try);
  }
  if (payload.carried_vat_190_try !== undefined && payload.carried_vat_190_try.trim() !== "") {
    normalized.carried_vat_190_try = normalizeDecimalInput(payload.carried_vat_190_try);
  }
  if (payload.monthly_sales_try !== undefined && payload.monthly_sales_try.trim() !== "") {
    normalized.monthly_sales_try = normalizeDecimalInput(payload.monthly_sales_try);
  }

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/analytics/risk-adat`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(normalized),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as FinancialRiskReport;
}

export async function simulatePassengerCar(
  token: string,
  companyId: string,
  payload: PassengerCarSimulationRequest
): Promise<CarPurchaseSimulation> {
  const body = {
    mode: "passenger_car" as const,
    base_cost_try: normalizeDecimalInput(payload.base_cost_try),
    otv_kdv_try: normalizeDecimalInput(payload.otv_kdv_try),
    acquisition_month: Math.min(12, Math.max(1, Math.trunc(payload.acquisition_month))),
    corporate_tax_rate:
      payload.corporate_tax_rate !== undefined && payload.corporate_tax_rate.trim() !== ""
        ? normalizeDecimalInput(payload.corporate_tax_rate)
        : undefined,
    document_date:
      payload.document_date !== undefined && payload.document_date.trim() !== ""
        ? payload.document_date.trim()
        : undefined,
  };

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/analytics/tax-simulator`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(body),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as CarPurchaseSimulation;
}

export async function simulateSahisVsLtd(
  token: string,
  companyId: string,
  payload: SahisVsLtdSimulationRequest
): Promise<EntityComparisonSimulation> {
  const body = {
    mode: "sahis_vs_ltd" as const,
    annual_net_profit_try: normalizeDecimalInput(payload.annual_net_profit_try),
    corporate_tax_rate:
      payload.corporate_tax_rate !== undefined && payload.corporate_tax_rate.trim() !== ""
        ? normalizeDecimalInput(payload.corporate_tax_rate)
        : undefined,
    dividend_withholding_rate:
      payload.dividend_withholding_rate !== undefined &&
      payload.dividend_withholding_rate.trim() !== ""
        ? normalizeDecimalInput(payload.dividend_withholding_rate)
        : undefined,
  };

  const res = await fetch(
    `${API_BASE_URL}/api/v1/companies/${companyId}/analytics/tax-simulator`,
    {
      method: "POST",
      headers: authHeaders(token, { "Content-Type": "application/json" }),
      body: JSON.stringify(body),
    }
  );
  if (!res.ok) throw await parseErrorResponse(res);
  return (await res.json()) as EntityComparisonSimulation;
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
    case "PlatformAdmin":
      return "Merdiban Yönetici";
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
