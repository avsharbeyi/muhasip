"use client";

import React, { useCallback, useEffect, useState } from "react";
import {
  AlertCircle,
  CheckCircle2,
  Clock,
  CreditCard,
  RefreshCw,
  ShieldCheck,
  UserCheck,
  XCircle,
} from "lucide-react";
import {
  ApiClientError,
  ApplicationView,
  approveApplicationAdmin,
  confirmPaymentAdmin,
  listApplicationsAdmin,
  MERDIBAN_PLANS,
  rejectApplicationAdmin,
} from "@/lib/api";

interface AdminApplicationsPanelProps {
  token: string;
}

function planLabel(tier: string): string {
  return MERDIBAN_PLANS.find((p) => p.tier === tier)?.name ?? tier;
}

function StatusPill({ status }: { status: ApplicationView["status"] }) {
  switch (status) {
    case "pending_review":
      return (
        <span className="inline-flex items-center gap-1 rounded-full bg-amber-50 border border-amber-200 px-2.5 py-0.5 text-[11px] font-semibold text-amber-800">
          <Clock className="h-3 w-3" />
          Onay Bekliyor
        </span>
      );
    case "approved_awaiting_payment":
      return (
        <span className="inline-flex items-center gap-1 rounded-full bg-sky-50 border border-sky-200 px-2.5 py-0.5 text-[11px] font-semibold text-sky-800">
          <CreditCard className="h-3 w-3" />
          Ödeme Bekleniyor
        </span>
      );
    case "active":
      return (
        <span className="inline-flex items-center gap-1 rounded-full bg-teal-50 border border-teal-200 px-2.5 py-0.5 text-[11px] font-semibold text-[#0F766E]">
          <CheckCircle2 className="h-3 w-3" />
          Aktif Üye
        </span>
      );
    case "rejected":
      return (
        <span className="inline-flex items-center gap-1 rounded-full bg-rose-50 border border-rose-200 px-2.5 py-0.5 text-[11px] font-semibold text-rose-700">
          <XCircle className="h-3 w-3" />
          Reddedildi
        </span>
      );
  }
}

export default function AdminApplicationsPanel({
  token,
}: AdminApplicationsPanelProps) {
  const [apps, setApps] = useState<ApplicationView[]>([]);
  const [loading, setLoading] = useState(true);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const [customAmounts, setCustomAmounts] = useState<Record<string, string>>(
    {}
  );

  const loadApps = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const list = await listApplicationsAdmin(token);
      setApps(list);
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Başvurular yüklenemedi."
      );
    } finally {
      setLoading(false);
    }
  }, [token]);

  useEffect(() => {
    void loadApps();
  }, [loadApps]);

  async function handleApprove(app: ApplicationView) {
    setBusyId(app.id);
    setError(null);
    setNotice(null);
    try {
      const customAmt = customAmounts[app.id]?.trim();
      const updated = await approveApplicationAdmin(token, app.id, {
        quoted_amount_try: customAmt || undefined,
        admin_note: "Başvurunuz onaylandı. Ödeme sonrası hesabınız aktif edilecektir.",
      });
      setApps((prev) => prev.map((a) => (a.id === updated.id ? updated : a)));
      setNotice(
        `${updated.office_name} başvurusu onaylandı. Ödeme referansı: ${updated.payment_reference}`
      );
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : "Onay işlemi başarısız."
      );
    } finally {
      setBusyId(null);
    }
  }

  async function handleConfirmPayment(app: ApplicationView) {
    setBusyId(app.id);
    setError(null);
    setNotice(null);
    try {
      const updated = await confirmPaymentAdmin(
        token,
        app.id,
        "Ödeme alındı ve Merdiban ofis hesabı aktif edildi."
      );
      setApps((prev) => prev.map((a) => (a.id === updated.id ? updated : a)));
      setNotice(
        `${updated.office_name} ödemesi onaylandı! ${updated.email} artık sisteme giriş yapabilir.`
      );
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Ödeme onaylanırken hata oluştu."
      );
    } finally {
      setBusyId(null);
    }
  }

  async function handleReject(app: ApplicationView) {
    setBusyId(app.id);
    setError(null);
    setNotice(null);
    try {
      const updated = await rejectApplicationAdmin(
        token,
        app.id,
        "Başvuru kriterleri karşılanamadığı için onaylanmadı."
      );
      setApps((prev) => prev.map((a) => (a.id === updated.id ? updated : a)));
      setNotice(`${updated.office_name} başvurusu reddedildi.`);
    } catch (err) {
      setError(
        err instanceof ApiClientError ? err.message : "Reddetme başarısız."
      );
    } finally {
      setBusyId(null);
    }
  }

  const pendingCount = apps.filter((a) => a.status === "pending_review").length;
  const awaitingPayCount = apps.filter(
    (a) => a.status === "approved_awaiting_payment"
  ).length;
  const activeCount = apps.filter((a) => a.status === "active").length;

  return (
    <div className="space-y-5">
      <div className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-5 flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 className="text-lg font-semibold text-[#0F1E36] flex items-center gap-2">
            <UserCheck className="h-5 w-5 text-[#0D9488]" />
            Merdiban Üyelik Başvuruları &amp; Ödeme Onay Paneli
          </h2>
          <p className="text-xs text-slate-500 mt-0.5">
            Web sitesinden gelen SMMM ofis başvurularını inceleyin, onaylayın ve
            ödeme gelince ofis hesabını tek tıkla aktif edin.
          </p>
        </div>
        <button
          type="button"
          onClick={() => void loadApps()}
          className="inline-flex items-center gap-1.5 rounded-xl border border-slate-300 bg-white hover:bg-slate-50 px-3.5 py-2 text-xs font-semibold text-[#0F1E36]"
        >
          <RefreshCw className="h-3.5 w-3.5" />
          Yenile
        </button>
      </div>

      {/* Summary KPIs */}
      <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <div className="bg-white rounded-2xl border border-amber-200/80 p-4 shadow-sm">
          <div className="text-[11px] font-semibold uppercase tracking-wider text-amber-700">
            İnceleme Bekleyen
          </div>
          <div className="mt-1 text-2xl font-bold text-[#0F1E36] tabular-nums">
            {pendingCount}
          </div>
        </div>
        <div className="bg-white rounded-2xl border border-sky-200/80 p-4 shadow-sm">
          <div className="text-[11px] font-semibold uppercase tracking-wider text-sky-700">
            Ödeme Bekleyen
          </div>
          <div className="mt-1 text-2xl font-bold text-[#0F1E36] tabular-nums">
            {awaitingPayCount}
          </div>
        </div>
        <div className="bg-white rounded-2xl border border-teal-200/80 p-4 shadow-sm">
          <div className="text-[11px] font-semibold uppercase tracking-wider text-[#0F766E]">
            Aktif Edilen Ofis
          </div>
          <div className="mt-1 text-2xl font-bold text-[#0F1E36] tabular-nums">
            {activeCount}
          </div>
        </div>
      </div>

      {error && (
        <div className="rounded-xl bg-rose-50 border border-rose-200 px-4 py-3 text-xs text-rose-800 flex items-center gap-2">
          <AlertCircle className="h-4 w-4 text-rose-600 shrink-0" />
          <span>{error}</span>
        </div>
      )}

      {notice && (
        <div className="rounded-xl bg-teal-50 border border-teal-200 px-4 py-3 text-xs text-[#0F766E] flex items-center gap-2">
          <ShieldCheck className="h-4 w-4 text-[#0D9488] shrink-0" />
          <span>{notice}</span>
        </div>
      )}

      {loading ? (
        <div className="bg-white rounded-2xl border border-slate-200 p-10 text-center text-xs text-slate-500">
          Başvurular yükleniyor...
        </div>
      ) : apps.length === 0 ? (
        <div className="bg-white rounded-2xl border border-slate-200 p-10 text-center">
          <p className="text-sm font-medium text-[#0F1E36]">
            Henüz üyelik başvurusu yok
          </p>
          <p className="text-xs text-slate-500 mt-1">
            <code>/basvuru</code> sayfasından gönderilen SMMM ofis başvuruları
            burada anında listelenir.
          </p>
        </div>
      ) : (
        <div className="space-y-3">
          {apps.map((app) => (
            <div
              key={app.id}
              className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-5 flex flex-col lg:flex-row lg:items-center lg:justify-between gap-4"
            >
              <div className="space-y-1.5">
                <div className="flex flex-wrap items-center gap-2">
                  <StatusPill status={app.status} />
                  <span className="font-mono text-xs font-semibold text-[#0F1E36] bg-slate-100 px-2 py-0.5 rounded">
                    {app.tracking_code}
                  </span>
                  <span className="text-sm font-semibold text-[#0F1E36]">
                    {app.office_name}
                  </span>
                </div>
                <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-slate-600">
                  <span>
                    Yetkili: <strong>{app.contact_name}</strong>
                  </span>
                  <span className="font-mono">{app.email}</span>
                  <span>{app.phone}</span>
                  <span>
                    VKN/TCKN: <strong className="font-mono">{app.tax_id}</strong>
                  </span>
                  <span>{app.city}</span>
                </div>
                <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-slate-500">
                  <span>
                    Paket:{" "}
                    <strong className="text-[#0F766E]">
                      {planLabel(app.requested_plan)}
                    </strong>{" "}
                    ({app.billing_cycle === "annual" ? "Yıllık Peşin" : "Aylık"})
                  </span>
                  <span>
                    Tutar:{" "}
                    <strong className="font-mono text-[#0F1E36]">
                      {Number(app.quoted_amount_try).toLocaleString("tr-TR")} ₺ + KDV
                    </strong>
                  </span>
                  <span>Tahmini Mükellef: {app.estimated_companies}</span>
                  {app.payment_reference && (
                    <span>
                      Ödeme Ref:{" "}
                      <strong className="font-mono text-sky-800">
                        {app.payment_reference}
                      </strong>
                    </span>
                  )}
                </div>
                {app.notes && (
                  <p className="text-xs text-slate-500 italic">
                    Not: &ldquo;{app.notes}&rdquo;
                  </p>
                )}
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
                      className="w-32 rounded-xl border border-slate-300 px-2.5 py-1.5 text-xs font-mono text-[#0F1E36] focus:border-[#0D9488] focus:outline-none"
                    />
                    <button
                      type="button"
                      disabled={busyId === app.id}
                      onClick={() => handleApprove(app)}
                      className="inline-flex items-center gap-1.5 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-50 px-3.5 py-2 text-xs font-semibold text-white"
                    >
                      <CheckCircle2 className="h-3.5 w-3.5" />
                      Başvuruyu Onayla
                    </button>
                    <button
                      type="button"
                      disabled={busyId === app.id}
                      onClick={() => handleReject(app)}
                      className="inline-flex items-center gap-1.5 rounded-xl border border-rose-200 bg-white hover:bg-rose-50 disabled:opacity-50 px-3 py-2 text-xs font-semibold text-rose-700"
                    >
                      <XCircle className="h-3.5 w-3.5" />
                      Reddet
                    </button>
                  </>
                )}

                {app.status === "approved_awaiting_payment" && (
                  <button
                    type="button"
                    disabled={busyId === app.id}
                    onClick={() => handleConfirmPayment(app)}
                    className="inline-flex items-center gap-1.5 rounded-xl bg-[#0A1628] hover:bg-slate-800 disabled:opacity-50 px-4 py-2 text-xs font-semibold text-[#F4D58D] shadow-sm"
                  >
                    <CreditCard className="h-3.5 w-3.5" />
                    Ödemeyi Onayla &amp; Hesabı Aktif Et
                  </button>
                )}

                {app.status === "active" && (
                  <span className="text-xs font-medium text-[#0F766E] bg-teal-50 border border-teal-200 rounded-xl px-3 py-1.5">
                    Ofis Hesabı Aktif
                  </span>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
