"use client";

import React, { useCallback, useEffect, useState } from "react";
import Link from "next/link";
import {
  AlertCircle,
  ArrowLeft,
  Building2,
  CheckCircle2,
  Clock,
  CreditCard,
  LogOut,
  PauseCircle,
  PlayCircle,
  Plus,
  RefreshCw,
  ShieldCheck,
  UserCheck,
  XCircle,
} from "lucide-react";
import {
  AdminTenantSummary,
  ApiClientError,
  ApplicationView,
  approveApplicationAdmin,
  confirmPaymentAdmin,
  listApplicationsAdmin,
  listTenantsAdmin,
  login,
  MERDIBAN_PLANS,
  PlanTier,
  rejectApplicationAdmin,
  updateTenantAdmin,
} from "@/lib/api";
import MerdibanBrand from "@/components/MerdibanBrand";

const ADMIN_SESSION_KEY = "merdiban_platform_admin_session_v1";

interface AdminSession {
  token: string;
  email: string;
}

function planName(tier: PlanTier): string {
  return MERDIBAN_PLANS.find((p) => p.tier === tier)?.name ?? tier;
}

export default function PlatformAdminPage() {
  const [session, setSession] = useState<AdminSession | null>(null);
  const [hydrated, setHydrated] = useState(false);

  // Login state
  const [email, setEmail] = useState("admin@merdiban.com.tr");
  const [password, setPassword] = useState("");
  const [loginBusy, setLoginBusy] = useState(false);
  const [loginErr, setLoginErr] = useState<string | null>(null);

  // Admin workspace state
  const [tab, setTab] = useState<"applications" | "offices">("applications");
  const [apps, setApps] = useState<ApplicationView[]>([]);
  const [tenants, setTenants] = useState<AdminTenantSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [customAmounts, setCustomAmounts] = useState<Record<string, string>>(
    {}
  );
  const [creditInputs, setCreditInputs] = useState<Record<string, string>>({});

  useEffect(() => {
    try {
      const raw = sessionStorage.getItem(ADMIN_SESSION_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as AdminSession;
        if (parsed?.token && parsed?.email) setSession(parsed);
      }
    } catch {
      // ignore
    } finally {
      setHydrated(true);
    }
  }, []);

  const loadAll = useCallback(async (token: string) => {
    setLoading(true);
    setError(null);
    try {
      const [appList, tenantList] = await Promise.all([
        listApplicationsAdmin(token),
        listTenantsAdmin(token),
      ]);
      setApps(appList);
      setTenants(tenantList);
    } catch (err) {
      if (
        err instanceof ApiClientError &&
        (err.status === 401 || err.status === 403)
      ) {
        sessionStorage.removeItem(ADMIN_SESSION_KEY);
        setSession(null);
        return;
      }
      setError(
        err instanceof ApiClientError ? err.message : "Yönetim verileri alınamadı"
      );
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    if (session?.token) {
      void loadAll(session.token);
    }
  }, [session?.token, loadAll]);

  async function handleAdminLogin(e: React.FormEvent) {
    e.preventDefault();
    setLoginErr(null);
    setLoginBusy(true);
    try {
      const resp = await login({ email: email.trim(), password });
      if (resp.role !== "PlatformAdmin") {
        setLoginErr(
          "Bu ekran yalnızca Merdiban Platform Yöneticisi içindir. SMMM ofis girişi için /panel adresini kullanın"
        );
        return;
      }
      const next = { token: resp.token, email: email.trim() };
      setSession(next);
      sessionStorage.setItem(ADMIN_SESSION_KEY, JSON.stringify(next));
      setPassword("");
    } catch (err) {
      setLoginErr(
        err instanceof ApiClientError ? err.message : "Giriş başarısız"
      );
    } finally {
      setLoginBusy(false);
    }
  }

  function handleLogout() {
    sessionStorage.removeItem(ADMIN_SESSION_KEY);
    setSession(null);
  }

  async function handleApproveApp(app: ApplicationView) {
    if (!session) return;
    setBusyId(app.id);
    setError(null);
    setNotice(null);
    try {
      const custom = customAmounts[app.id]?.trim();
      const updated = await approveApplicationAdmin(session.token, app.id, {
        quoted_amount_try: custom || undefined,
        admin_note: "Başvuru onaylandı, ödeme bekleniyor",
      });
      setApps((prev) => prev.map((a) => (a.id === updated.id ? updated : a)));
      setNotice(
        `${updated.office_name} onaylandı — Ödeme Referansı: ${updated.payment_reference}`
      );
    } catch (err) {
      setError(err instanceof ApiClientError ? err.message : "Onay başarısız");
    } finally {
      setBusyId(null);
    }
  }

  async function handleConfirmPayment(app: ApplicationView) {
    if (!session) return;
    setBusyId(app.id);
    setError(null);
    setNotice(null);
    try {
      const updated = await confirmPaymentAdmin(
        session.token,
        app.id,
        "Ödeme doğrulandı, ofis hesabı aktif edildi"
      );
      setApps((prev) => prev.map((a) => (a.id === updated.id ? updated : a)));
      setNotice(
        `${updated.office_name} aktif edildi — ${updated.email} artık /panel üzerinden giriş yapabilir`
      );
      await loadAll(session.token);
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : "Ödeme onayı başarısız"
      );
    } finally {
      setBusyId(null);
    }
  }

  async function handleRejectApp(app: ApplicationView) {
    if (!session) return;
    setBusyId(app.id);
    setError(null);
    setNotice(null);
    try {
      const updated = await rejectApplicationAdmin(
        session.token,
        app.id,
        "Başvuru reddedildi"
      );
      setApps((prev) => prev.map((a) => (a.id === updated.id ? updated : a)));
      setNotice(`${updated.office_name} reddedildi`);
    } catch (err) {
      setError(err instanceof ApiClientError ? err.message : "İşlem başarısız");
    } finally {
      setBusyId(null);
    }
  }

  async function handleChangePlan(tenant: AdminTenantSummary, nextTier: PlanTier) {
    if (!session) return;
    setBusyId(tenant.id);
    setError(null);
    setNotice(null);
    try {
      const updated = await updateTenantAdmin(session.token, tenant.id, {
        plan_tier: nextTier,
      });
      setTenants((prev) =>
        prev.map((t) => (t.id === updated.id ? updated : t))
      );
      setNotice(`${updated.name} paketi ${planName(nextTier)} olarak güncellendi`);
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : "Paket güncellenemedi"
      );
    } finally {
      setBusyId(null);
    }
  }

  async function handleGrantCredits(tenant: AdminTenantSummary, amount: number) {
    if (!session || !amount) return;
    setBusyId(tenant.id);
    setError(null);
    setNotice(null);
    try {
      const updated = await updateTenantAdmin(session.token, tenant.id, {
        add_ocr_credits: amount,
      });
      setTenants((prev) =>
        prev.map((t) => (t.id === updated.id ? updated : t))
      );
      setCreditInputs((prev) => ({ ...prev, [tenant.id]: "" }));
      setNotice(
        `${updated.name} hesabına +${amount.toLocaleString("tr-TR")} OCR kredisi eklendi (Toplam: ${updated.effective_ocr_limit.toLocaleString("tr-TR")})`
      );
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : "Kredi eklenemedi"
      );
    } finally {
      setBusyId(null);
    }
  }

  async function handleToggleSuspend(tenant: AdminTenantSummary) {
    if (!session) return;
    setBusyId(tenant.id);
    setError(null);
    setNotice(null);
    try {
      const updated = await updateTenantAdmin(session.token, tenant.id, {
        suspended: !tenant.suspended,
      });
      setTenants((prev) =>
        prev.map((t) => (t.id === updated.id ? updated : t))
      );
      setNotice(
        updated.suspended
          ? `${updated.name} askıya alındı`
          : `${updated.name} tekrar aktif edildi`
      );
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : "Durum güncellenemedi"
      );
    } finally {
      setBusyId(null);
    }
  }

  if (!hydrated) {
    return (
      <div className="min-h-screen bg-[#09090B] flex items-center justify-center text-zinc-400 text-sm">
        Yükleniyor...
      </div>
    );
  }

  // Independent PlatformAdmin Login
  if (!session) {
    return (
      <div className="min-h-screen bg-[#09090B] text-[#FAFAFA] flex flex-col justify-between px-6 py-10">
        <div className="max-w-5xl w-full mx-auto flex items-center justify-between">
          <Link href="/">
            <MerdibanBrand subtitle="platform yönetimi" />
          </Link>
          <Link
            href="/"
            className="inline-flex items-center gap-1.5 text-xs text-zinc-400 hover:text-white transition-colors"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            merdiban.com.tr
          </Link>
        </div>

        <div className="w-full max-w-md mx-auto my-auto">
          <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-8 space-y-6">
            <div>
              <span className="text-[11px] font-mono uppercase tracking-[0.16em] text-zinc-500">
                Yalnızca Yetkili Yönetici
              </span>
              <h1 className="mt-2 text-2xl font-semibold tracking-tight text-white">
                Merdiban Kontrol Merkezi
              </h1>
              <p className="mt-1.5 text-xs text-zinc-400 leading-relaxed">
                Başvuru onayları, ödeme doğrulama, ofis paketleri ve OCR kredi
                yönetimi
              </p>
            </div>

            {loginErr && (
              <div className="rounded-xl bg-rose-500/10 border border-rose-500/25 px-3.5 py-3 text-xs text-rose-300 flex items-start gap-2">
                <AlertCircle className="h-4 w-4 shrink-0 mt-0.5" />
                <span>{loginErr}</span>
              </div>
            )}

            <form onSubmit={handleAdminLogin} className="space-y-4">
              <div>
                <label className="block text-xs font-medium text-zinc-400 mb-1.5">
                  Yönetici E-Posta
                </label>
                <input
                  type="email"
                  required
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-zinc-400 mb-1.5">
                  Şifre
                </label>
                <input
                  type="password"
                  required
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="••••••••"
                  className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                />
              </div>
              <button
                type="submit"
                disabled={loginBusy}
                className="w-full rounded-xl bg-white hover:bg-zinc-200 disabled:opacity-60 py-2.5 text-sm font-semibold text-[#09090B] transition-colors"
              >
                {loginBusy ? "Giriş Yapılıyor..." : "Kontrol Merkezine Gir"}
              </button>
            </form>
          </div>
        </div>

        <div className="text-center text-[11px] text-zinc-600">
          SMMM Ofis Paneli için{" "}
          <Link href="/panel" className="text-zinc-400 hover:text-white underline">
            /panel
          </Link>{" "}
          adresini kullanın
        </div>
      </div>
    );
  }

  const pendingApps = apps.filter((a) => a.status === "pending_review").length;
  const awaitingPay = apps.filter(
    (a) => a.status === "approved_awaiting_payment"
  ).length;
  const activeOffices = tenants.filter((t) => !t.suspended).length;

  return (
    <div className="min-h-screen bg-[#09090B] text-[#FAFAFA]">
      {/* Top Bar */}
      <header className="sticky top-0 z-40 bg-[#09090B]/90 backdrop-blur-xl border-b border-white/[0.08]">
        <div className="max-w-6xl mx-auto px-6 h-16 flex items-center justify-between gap-4">
          <div className="flex items-center gap-6">
            <MerdibanBrand subtitle="süper admin" size="sm" />
            <div className="flex items-center gap-1 rounded-full bg-[#121216] border border-white/[0.08] p-1">
              <button
                type="button"
                onClick={() => setTab("applications")}
                className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors ${
                  tab === "applications"
                    ? "bg-white text-[#09090B]"
                    : "text-zinc-400 hover:text-white"
                }`}
              >
                Başvurular ({apps.length})
              </button>
              <button
                type="button"
                onClick={() => setTab("offices")}
                className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors ${
                  tab === "offices"
                    ? "bg-white text-[#09090B]"
                    : "text-zinc-400 hover:text-white"
                }`}
              >
                Ofisler &amp; Krediler ({tenants.length})
              </button>
            </div>
          </div>

          <div className="flex items-center gap-3">
            <span className="hidden sm:inline text-xs font-mono text-zinc-500">
              {session.email}
            </span>
            <button
              type="button"
              onClick={() => void loadAll(session.token)}
              className="rounded-xl border border-white/[0.1] bg-[#121216] hover:bg-white/[0.06] p-2 text-zinc-300"
              title="Yenile"
            >
              <RefreshCw className="h-4 w-4" />
            </button>
            <button
              type="button"
              onClick={handleLogout}
              className="inline-flex items-center gap-1.5 rounded-xl border border-white/[0.1] bg-[#121216] hover:bg-white/[0.06] px-3 py-2 text-xs text-zinc-300"
            >
              <LogOut className="h-3.5 w-3.5" />
              Çıkış
            </button>
          </div>
        </div>
      </header>

      <main className="max-w-6xl mx-auto px-6 py-8 space-y-6">
        {/* KPI Row */}
        <div className="grid grid-cols-1 sm:grid-cols-4 gap-4">
          <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-5">
            <div className="text-xs text-zinc-500">Onay Bekleyen Başvuru</div>
            <div className="mt-2 font-mono text-3xl font-semibold text-white">
              {pendingApps}
            </div>
          </div>
          <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-5">
            <div className="text-xs text-zinc-500">Ödeme Bekleyen</div>
            <div className="mt-2 font-mono text-3xl font-semibold text-amber-300">
              {awaitingPay}
            </div>
          </div>
          <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-5">
            <div className="text-xs text-zinc-500">Aktif SMMM Ofisi</div>
            <div className="mt-2 font-mono text-3xl font-semibold text-emerald-400">
              {activeOffices}
            </div>
          </div>
          <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-5">
            <div className="text-xs text-zinc-500">Toplam Mükellef</div>
            <div className="mt-2 font-mono text-3xl font-semibold text-white">
              {tenants.reduce((acc, t) => acc + t.active_companies, 0)}
            </div>
          </div>
        </div>

        {error && (
          <div className="rounded-xl bg-rose-500/10 border border-rose-500/25 px-4 py-3 text-xs text-rose-300 flex items-center gap-2">
            <AlertCircle className="h-4 w-4 shrink-0" />
            <span>{error}</span>
          </div>
        )}

        {notice && (
          <div className="rounded-xl bg-emerald-500/10 border border-emerald-500/25 px-4 py-3 text-xs text-emerald-300 flex items-center gap-2">
            <ShieldCheck className="h-4 w-4 shrink-0" />
            <span>{notice}</span>
          </div>
        )}

        {/* TAB 1: APPLICATIONS */}
        {tab === "applications" && (
          <div className="space-y-3">
            {loading ? (
              <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-10 text-center text-xs text-zinc-500">
                Yükleniyor...
              </div>
            ) : apps.length === 0 ? (
              <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-12 text-center">
                <UserCheck className="h-7 w-7 text-zinc-600 mx-auto mb-3" />
                <div className="text-sm font-medium text-white">
                  Henüz üyelik başvurusu yok
                </div>
                <p className="mt-1 text-xs text-zinc-500">
                  merdiban.com.tr/basvuru üzerinden gelen tüm SMMM ofis
                  başvuruları burada listelenir
                </p>
              </div>
            ) : (
              apps.map((app) => (
                <div
                  key={app.id}
                  className="rounded-2xl bg-[#121216] border border-white/[0.08] p-5 flex flex-col lg:flex-row lg:items-center justify-between gap-4"
                >
                  <div className="space-y-1.5">
                    <div className="flex flex-wrap items-center gap-2.5">
                      {app.status === "pending_review" && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-amber-500/15 text-amber-300 px-2.5 py-0.5 text-[11px] font-medium">
                          <Clock className="h-3 w-3" /> Onay Bekliyor
                        </span>
                      )}
                      {app.status === "approved_awaiting_payment" && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-sky-500/15 text-sky-300 px-2.5 py-0.5 text-[11px] font-medium">
                          <CreditCard className="h-3 w-3" /> Ödeme Bekleniyor
                        </span>
                      )}
                      {app.status === "active" && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 text-emerald-400 px-2.5 py-0.5 text-[11px] font-medium">
                          <CheckCircle2 className="h-3 w-3" /> Aktif Ofis
                        </span>
                      )}
                      {app.status === "rejected" && (
                        <span className="inline-flex items-center gap-1 rounded-full bg-rose-500/15 text-rose-300 px-2.5 py-0.5 text-[11px] font-medium">
                          <XCircle className="h-3 w-3" /> Reddedildi
                        </span>
                      )}
                      <span className="font-mono text-xs text-zinc-400 bg-white/[0.05] px-2 py-0.5 rounded">
                        {app.tracking_code}
                      </span>
                      <span className="text-sm font-semibold text-white">
                        {app.office_name}
                      </span>
                    </div>

                    <div className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-zinc-400">
                      <span>{app.contact_name}</span>
                      <span className="font-mono text-zinc-300">{app.email}</span>
                      <span>{app.phone}</span>
                      <span className="font-mono">VKN: {app.tax_id}</span>
                      <span>{app.city}</span>
                    </div>

                    <div className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-zinc-500">
                      <span>
                        Paket:{" "}
                        <strong className="text-white">
                          {planName(app.requested_plan)}
                        </strong>{" "}
                        ({app.billing_cycle === "annual" ? "Yıllık" : "Aylık"})
                      </span>
                      <span>
                        Tutar:{" "}
                        <strong className="font-mono text-white">
                          {Number(app.quoted_amount_try).toLocaleString("tr-TR")}{" "}
                          ₺ + KDV
                        </strong>
                      </span>
                      {app.payment_reference && (
                        <span className="font-mono text-sky-300">
                          Ref: {app.payment_reference}
                        </span>
                      )}
                    </div>
                  </div>

                  <div className="flex flex-wrap items-center gap-2 shrink-0">
                    {app.status === "pending_review" && (
                      <>
                        <input
                          type="number"
                          placeholder="Özel tutar (₺)"
                          value={customAmounts[app.id] ?? ""}
                          onChange={(e) =>
                            setCustomAmounts((prev) => ({
                              ...prev,
                              [app.id]: e.target.value,
                            }))
                          }
                          className="w-32 rounded-xl bg-[#09090B] border border-white/[0.1] px-3 py-2 font-mono text-xs text-white placeholder:text-zinc-600 focus:outline-none"
                        />
                        <button
                          type="button"
                          disabled={busyId === app.id}
                          onClick={() => handleApproveApp(app)}
                          className="rounded-xl bg-white hover:bg-zinc-200 disabled:opacity-50 px-4 py-2 text-xs font-semibold text-[#09090B]"
                        >
                          Onayla
                        </button>
                        <button
                          type="button"
                          disabled={busyId === app.id}
                          onClick={() => handleRejectApp(app)}
                          className="rounded-xl border border-white/[0.12] hover:bg-rose-500/15 hover:text-rose-300 disabled:opacity-50 px-3.5 py-2 text-xs font-medium text-zinc-400"
                        >
                          Reddet
                        </button>
                      </>
                    )}

                    {app.status === "approved_awaiting_payment" && (
                      <button
                        type="button"
                        disabled={busyId === app.id}
                        onClick={() => handleConfirmPayment(app)}
                        className="rounded-xl bg-emerald-500 hover:bg-emerald-400 disabled:opacity-50 px-4 py-2 text-xs font-semibold text-[#09090B]"
                      >
                        Ödemeyi Onayla ve Hesabı Aç
                      </button>
                    )}
                  </div>
                </div>
              ))
            )}
          </div>
        )}

        {/* TAB 2: OFFICES, PLANS & OCR CREDITS */}
        {tab === "offices" && (
          <div className="space-y-3">
            {tenants.map((t) => {
              const ocrMax =
                t.effective_ocr_limit > 1_000_000_000
                  ? "Sınırsız"
                  : t.effective_ocr_limit.toLocaleString("tr-TR");
              const coMax =
                t.max_companies > 1_000_000_000 ? "Sınırsız" : t.max_companies;
              return (
                <div
                  key={t.id}
                  className="rounded-2xl bg-[#121216] border border-white/[0.08] p-5 flex flex-col lg:flex-row lg:items-center justify-between gap-5"
                >
                  <div className="space-y-1.5">
                    <div className="flex flex-wrap items-center gap-2.5">
                      <Building2 className="h-4 w-4 text-zinc-400" />
                      <span className="text-sm font-semibold text-white">
                        {t.name}
                      </span>
                      {t.suspended ? (
                        <span className="rounded-full bg-rose-500/15 text-rose-300 px-2.5 py-0.5 text-[11px] font-medium">
                          Askıda
                        </span>
                      ) : (
                        <span className="rounded-full bg-emerald-500/15 text-emerald-400 px-2.5 py-0.5 text-[11px] font-medium">
                          Aktif
                        </span>
                      )}
                    </div>
                    <div className="flex flex-wrap gap-x-4 gap-y-1 text-xs text-zinc-400">
                      <span className="font-mono">
                        {t.owner_email ?? "—"}
                      </span>
                      <span>
                        Mükellef:{" "}
                        <strong className="font-mono text-white">
                          {t.active_companies} / {coMax}
                        </strong>
                      </span>
                      <span>
                        OCR Kullanım:{" "}
                        <strong className="font-mono text-white">
                          {t.monthly_ocr_used.toLocaleString("tr-TR")} / {ocrMax}
                        </strong>
                        {t.extra_ocr_credits > 0 && (
                          <span className="text-emerald-400 ml-1">
                            (+{t.extra_ocr_credits.toLocaleString("tr-TR")} ek kredi)
                          </span>
                        )}
                      </span>
                    </div>
                  </div>

                  {/* Controls: Plan Selector + Grant OCR Credits + Suspend */}
                  <div className="flex flex-wrap items-center gap-2.5 shrink-0">
                    <select
                      value={t.plan_tier}
                      disabled={busyId === t.id}
                      onChange={(e) =>
                        handleChangePlan(t, e.target.value as PlanTier)
                      }
                      className="rounded-xl bg-[#09090B] border border-white/[0.12] px-3 py-2 text-xs text-white focus:outline-none"
                    >
                      {MERDIBAN_PLANS.map((p) => (
                        <option key={p.tier} value={p.tier}>
                          {p.name}
                        </option>
                      ))}
                    </select>

                    <div className="flex items-center gap-1">
                      <input
                        type="number"
                        placeholder="+OCR Kredi"
                        value={creditInputs[t.id] ?? ""}
                        onChange={(e) =>
                          setCreditInputs((prev) => ({
                            ...prev,
                            [t.id]: e.target.value,
                          }))
                        }
                        className="w-28 rounded-xl bg-[#09090B] border border-white/[0.12] px-3 py-2 font-mono text-xs text-white placeholder:text-zinc-600 focus:outline-none"
                      />
                      <button
                        type="button"
                        disabled={busyId === t.id}
                        onClick={() => {
                          const n = parseInt(creditInputs[t.id] || "500", 10);
                          if (!Number.isNaN(n) && n !== 0) {
                            void handleGrantCredits(t, n);
                          }
                        }}
                        className="inline-flex items-center gap-1 rounded-xl bg-white hover:bg-zinc-200 disabled:opacity-50 px-3 py-2 text-xs font-semibold text-[#09090B]"
                        title="Boş bırakırsanız +500 kredi ekler"
                      >
                        <Plus className="h-3.5 w-3.5" />
                        Kredi Ver
                      </button>
                    </div>

                    <button
                      type="button"
                      disabled={busyId === t.id}
                      onClick={() => handleToggleSuspend(t)}
                      className={`inline-flex items-center gap-1 rounded-xl border px-3 py-2 text-xs font-medium transition-colors ${
                        t.suspended
                          ? "border-emerald-500/30 text-emerald-400 hover:bg-emerald-500/10"
                          : "border-white/[0.12] text-zinc-400 hover:text-rose-300 hover:border-rose-500/30"
                      }`}
                    >
                      {t.suspended ? (
                        <>
                          <PlayCircle className="h-3.5 w-3.5" /> Aktif Et
                        </>
                      ) : (
                        <>
                          <PauseCircle className="h-3.5 w-3.5" /> Askıya Al
                        </>
                      )}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </main>
    </div>
  );
}
