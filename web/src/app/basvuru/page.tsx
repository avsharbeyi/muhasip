"use client";

import React, { Suspense, useState } from "react";
import Link from "next/link";
import { useSearchParams } from "next/navigation";
import {
  AlertCircle,
  ArrowLeft,
  ArrowRight,
  CheckCircle2,
  Clock,
  CreditCard,
  Search,
  ShieldCheck,
  XCircle,
} from "lucide-react";
import {
  ApiClientError,
  ApplicationView,
  getApplicationStatus,
  MERDIBAN_PLANS,
  PlanTier,
  submitApplication,
} from "@/lib/api";
import MerdibanBrand from "@/components/MerdibanBrand";

function BasvuruContent() {
  const searchParams = useSearchParams();
  const initialPlanParam = searchParams.get("paket") as PlanTier | null;
  const initialCycleParam =
    searchParams.get("donem") === "annual" ? "annual" : "monthly";
  const initialMode = searchParams.get("takip") ? "track" : "apply";

  const [mode, setMode] = useState<"apply" | "track">(initialMode);

  const [officeName, setOfficeName] = useState("");
  const [contactName, setContactName] = useState("");
  const [email, setEmail] = useState("");
  const [phone, setPhone] = useState("");
  const [taxId, setTaxId] = useState("");
  const [city, setCity] = useState("İstanbul");
  const [selectedPlan, setSelectedPlan] = useState<PlanTier>(
    MERDIBAN_PLANS.some((p) => p.tier === initialPlanParam)
      ? (initialPlanParam as PlanTier)
      : "Ofis75"
  );
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">(
    initialCycleParam
  );
  const [estimatedCompanies, setEstimatedCompanies] = useState<number>(30);
  const [password, setPassword] = useState("");
  const [notes, setNotes] = useState("");

  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [submittedApp, setSubmittedApp] = useState<ApplicationView | null>(
    null
  );

  const [trackCode, setTrackCode] = useState(searchParams.get("takip") ?? "");
  const [trackedApp, setTrackedApp] = useState<ApplicationView | null>(null);
  const [trackingBusy, setTrackingBusy] = useState(false);

  const selectedPlanInfo =
    MERDIBAN_PLANS.find((p) => p.tier === selectedPlan) ?? MERDIBAN_PLANS[0];

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const res = await submitApplication({
        office_name: officeName,
        contact_name: contactName,
        email,
        phone,
        tax_id: taxId,
        city,
        requested_plan: selectedPlan,
        billing_cycle: billingCycle,
        estimated_companies: estimatedCompanies,
        notes: notes.trim() || undefined,
        password,
      });
      setSubmittedApp(res);
      setTrackCode(res.tracking_code);
    } catch (err) {
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Başvuru gönderilirken hata oluştu"
      );
    } finally {
      setSubmitting(false);
    }
  }

  async function handleTrack(e: React.FormEvent) {
    e.preventDefault();
    if (!trackCode.trim()) return;
    setError(null);
    setTrackingBusy(true);
    try {
      const res = await getApplicationStatus(trackCode.trim());
      setTrackedApp(res);
    } catch (err) {
      setTrackedApp(null);
      setError(
        err instanceof ApiClientError
          ? err.message
          : "Başvuru takip kodu bulunamadı"
      );
    } finally {
      setTrackingBusy(false);
    }
  }

  return (
    <div className="min-h-screen bg-[#09090B] text-[#FAFAFA]">
      <header className="sticky top-0 z-40 bg-[#09090B]/90 backdrop-blur-xl border-b border-white/[0.08]">
        <div className="max-w-5xl mx-auto px-6 h-16 flex items-center justify-between">
          <Link href="/">
            <MerdibanBrand subtitle="üyelik başvurusu" size="sm" />
          </Link>
          <div className="flex items-center gap-3">
            <Link
              href="/"
              className="inline-flex items-center gap-1.5 text-xs text-zinc-400 hover:text-white transition-colors"
            >
              <ArrowLeft className="h-3.5 w-3.5" />
              Ana Sayfa
            </Link>
            <Link
              href="/panel"
              className="rounded-full bg-white hover:bg-zinc-200 px-4 py-1.5 text-xs font-semibold text-[#09090B] transition-colors"
            >
              Üye Girişi
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-4xl mx-auto px-6 py-12 space-y-6">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div>
            <h1 className="text-2xl sm:text-3xl font-semibold tracking-tight text-white">
              Ofis Üyelik Başvurusu
            </h1>
            <p className="text-sm text-zinc-400 mt-1">
              Onay ve ödeme doğrulaması sonrası ofis hesabınız belirlediğiniz
              şifreyle hemen açılır
            </p>
          </div>

          <div className="inline-flex rounded-full bg-[#121216] border border-white/[0.08] p-1">
            <button
              type="button"
              onClick={() => {
                setError(null);
                setMode("apply");
              }}
              className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors ${
                mode === "apply"
                  ? "bg-white text-[#09090B]"
                  : "text-zinc-400 hover:text-white"
              }`}
            >
              Yeni Başvuru
            </button>
            <button
              type="button"
              onClick={() => {
                setError(null);
                setMode("track");
              }}
              className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors ${
                mode === "track"
                  ? "bg-white text-[#09090B]"
                  : "text-zinc-400 hover:text-white"
              }`}
            >
              Başvuru Takip
            </button>
          </div>
        </div>

        {error && (
          <div className="rounded-xl bg-rose-500/10 border border-rose-500/25 px-4 py-3 text-xs text-rose-300 flex items-center gap-2">
            <AlertCircle className="h-4 w-4 shrink-0" />
            <span>{error}</span>
          </div>
        )}

        {mode === "apply" &&
          (submittedApp ? (
            <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-8 text-center space-y-5">
              <CheckCircle2 className="h-10 w-10 text-emerald-400 mx-auto" />
              <h2 className="text-xl font-semibold text-white">
                Başvurunuz Alındı
              </h2>
              <p className="text-sm text-zinc-400 max-w-md mx-auto">
                <strong className="text-white">
                  {submittedApp.office_name}
                </strong>{" "}
                için talebiniz incelemeye alındı
              </p>
              <div className="inline-block rounded-2xl bg-[#09090B] border border-white/[0.1] px-7 py-4">
                <div className="text-[11px] font-mono uppercase tracking-[0.16em] text-zinc-500">
                  Takip Kodunuz
                </div>
                <div className="mt-1 font-mono text-2xl font-semibold text-white tracking-wider">
                  {submittedApp.tracking_code}
                </div>
              </div>
              <div className="pt-2 flex flex-wrap justify-center gap-3">
                <button
                  type="button"
                  onClick={() => {
                    setTrackedApp(submittedApp);
                    setMode("track");
                  }}
                  className="inline-flex items-center gap-2 rounded-full bg-white hover:bg-zinc-200 px-5 py-2.5 text-xs font-semibold text-[#09090B]"
                >
                  Durumu Takip Et
                  <ArrowRight className="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          ) : (
            <form
              onSubmit={handleSubmit}
              className="rounded-2xl bg-[#121216] border border-white/[0.08] p-6 sm:p-8 space-y-6"
            >
              <div className="space-y-3">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <span className="text-xs font-mono uppercase tracking-[0.14em] text-zinc-500">
                    1 • Paket Seçimi
                  </span>
                  <div className="inline-flex rounded-full bg-[#09090B] border border-white/[0.08] p-0.5 text-xs">
                    <button
                      type="button"
                      onClick={() => setBillingCycle("monthly")}
                      className={`rounded-full px-3.5 py-1 font-medium ${
                        billingCycle === "monthly"
                          ? "bg-white text-[#09090B]"
                          : "text-zinc-400"
                      }`}
                    >
                      Aylık
                    </button>
                    <button
                      type="button"
                      onClick={() => setBillingCycle("annual")}
                      className={`rounded-full px-3.5 py-1 font-medium ${
                        billingCycle === "annual"
                          ? "bg-white text-[#09090B]"
                          : "text-zinc-400"
                      }`}
                    >
                      Yıllık (2 Ay Hediye)
                    </button>
                  </div>
                </div>

                <div className="grid grid-cols-2 sm:grid-cols-3 gap-2.5">
                  {MERDIBAN_PLANS.map((plan) => {
                    const active = selectedPlan === plan.tier;
                    const priceText = plan.isCustomAgreement
                      ? "Özel Anlaşma"
                      : billingCycle === "annual"
                        ? `${plan.annualPriceTry?.toLocaleString("tr-TR")} ₺ / yıl`
                        : `${plan.monthlyPriceTry?.toLocaleString("tr-TR")} ₺ / ay`;
                    return (
                      <button
                        key={plan.tier}
                        type="button"
                        onClick={() => {
                          setSelectedPlan(plan.tier);
                          if (plan.maxCompanies) {
                            setEstimatedCompanies(plan.maxCompanies);
                          }
                        }}
                        className={`text-left rounded-xl border p-3.5 transition-colors ${
                          active
                            ? "border-white bg-white/[0.08]"
                            : "border-white/[0.08] bg-[#09090B] hover:border-white/20"
                        }`}
                      >
                        <div className="text-xs font-semibold text-white">
                          {plan.name}
                        </div>
                        <div className="mt-1 font-mono text-sm font-semibold text-emerald-400">
                          {priceText}
                        </div>
                        <div className="mt-0.5 text-[11px] text-zinc-500">
                          {plan.ocrLimitLabel}
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>

              <div className="space-y-3 pt-4 border-t border-white/[0.07]">
                <span className="text-xs font-mono uppercase tracking-[0.14em] text-zinc-500">
                  2 • Ofis Bilgileri
                </span>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      SMMM Ofis Unvanı *
                    </label>
                    <input
                      type="text"
                      required
                      value={officeName}
                      onChange={(e) => setOfficeName(e.target.value)}
                      placeholder="Ör. Güner Mali Müşavirlik"
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      Yetkili Ad Soyad *
                    </label>
                    <input
                      type="text"
                      required
                      value={contactName}
                      onChange={(e) => setContactName(e.target.value)}
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white focus:border-white/30 focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      VKN / TCKN *
                    </label>
                    <input
                      type="text"
                      required
                      value={taxId}
                      onChange={(e) => setTaxId(e.target.value)}
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 font-mono text-sm text-white focus:border-white/30 focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      Telefon *
                    </label>
                    <input
                      type="tel"
                      required
                      value={phone}
                      onChange={(e) => setPhone(e.target.value)}
                      placeholder="05XX XXX XX XX"
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      Şehir *
                    </label>
                    <input
                      type="text"
                      required
                      value={city}
                      onChange={(e) => setCity(e.target.value)}
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white focus:border-white/30 focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      Mükellef Sayınız
                    </label>
                    <input
                      type="number"
                      min={1}
                      max={5000}
                      value={estimatedCompanies}
                      onChange={(e) =>
                        setEstimatedCompanies(Number(e.target.value) || 1)
                      }
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 font-mono text-sm text-white focus:border-white/30 focus:outline-none"
                    />
                  </div>
                </div>
              </div>

              <div className="space-y-3 pt-4 border-t border-white/[0.07]">
                <span className="text-xs font-mono uppercase tracking-[0.14em] text-zinc-500">
                  3 • Panel Giriş Bilgileriniz
                </span>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      E-Posta Adresi *
                    </label>
                    <input
                      type="email"
                      required
                      value={email}
                      onChange={(e) => setEmail(e.target.value)}
                      placeholder="smmm@ofisiniz.com.tr"
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs text-zinc-400 mb-1.5">
                      Panel Şifreniz (en az 8 karakter) *
                    </label>
                    <input
                      type="password"
                      required
                      minLength={8}
                      value={password}
                      onChange={(e) => setPassword(e.target.value)}
                      placeholder="••••••••"
                      className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2.5 text-sm text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                    />
                  </div>
                </div>
                <div>
                  <label className="block text-xs text-zinc-400 mb-1.5">
                    Notlar (Opsiyonel)
                  </label>
                  <textarea
                    rows={2}
                    value={notes}
                    onChange={(e) => setNotes(e.target.value)}
                    className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] px-3.5 py-2 text-xs text-white focus:border-white/30 focus:outline-none"
                  />
                </div>
              </div>

              <div className="flex flex-wrap items-center justify-between gap-4 pt-4 border-t border-white/[0.07]">
                <div className="text-xs text-zinc-400">
                  Seçili:{" "}
                  <strong className="text-white">
                    {selectedPlanInfo.name}
                  </strong>{" "}
                  —{" "}
                  <strong className="text-emerald-400">
                    {selectedPlanInfo.isCustomAgreement
                      ? "Özel Anlaşma"
                      : billingCycle === "annual"
                        ? `${selectedPlanInfo.annualPriceTry?.toLocaleString("tr-TR")} ₺ + KDV / yıl`
                        : `${selectedPlanInfo.monthlyPriceTry?.toLocaleString("tr-TR")} ₺ + KDV / ay`}
                  </strong>
                </div>
                <button
                  type="submit"
                  disabled={submitting}
                  className="inline-flex items-center gap-2 rounded-full bg-white hover:bg-zinc-200 disabled:opacity-60 px-6 py-3 text-xs font-semibold text-[#09090B]"
                >
                  {submitting ? "Gönderiliyor..." : "Başvuruyu Gönder"}
                  <ArrowRight className="h-3.5 w-3.5" />
                </button>
              </div>
            </form>
          ))}

        {mode === "track" && (
          <div className="space-y-5">
            <form
              onSubmit={handleTrack}
              className="rounded-2xl bg-[#121216] border border-white/[0.08] p-5 flex flex-col sm:flex-row gap-3"
            >
              <div className="relative flex-1">
                <Search className="h-4 w-4 text-zinc-500 absolute left-3.5 top-1/2 -translate-y-1/2" />
                <input
                  type="text"
                  required
                  value={trackCode}
                  onChange={(e) => setTrackCode(e.target.value)}
                  placeholder="Takip kodunuz (Ör. MRD-A1B2C3)"
                  className="w-full rounded-xl bg-[#09090B] border border-white/[0.1] pl-10 pr-4 py-2.5 font-mono text-sm uppercase text-white placeholder:text-zinc-600 focus:border-white/30 focus:outline-none"
                />
              </div>
              <button
                type="submit"
                disabled={trackingBusy}
                className="rounded-xl bg-white hover:bg-zinc-200 disabled:opacity-60 px-6 py-2.5 text-xs font-semibold text-[#09090B]"
              >
                {trackingBusy ? "Sorgulanıyor..." : "Sorgula"}
              </button>
            </form>

            {trackedApp && (
              <div className="rounded-2xl bg-[#121216] border border-white/[0.08] p-6 space-y-5">
                <div className="flex flex-wrap items-center justify-between gap-3 pb-4 border-b border-white/[0.07]">
                  <div>
                    <div className="font-mono text-xs text-zinc-500">
                      {trackedApp.tracking_code}
                    </div>
                    <h3 className="text-lg font-semibold text-white">
                      {trackedApp.office_name}
                    </h3>
                  </div>
                  <div className="text-right">
                    <div className="text-xs text-zinc-400">
                      {MERDIBAN_PLANS.find(
                        (p) => p.tier === trackedApp.requested_plan
                      )?.name ?? trackedApp.requested_plan}
                    </div>
                    <div className="font-mono text-sm font-semibold text-emerald-400">
                      {Number(trackedApp.quoted_amount_try).toLocaleString(
                        "tr-TR"
                      )}{" "}
                      ₺ + KDV
                    </div>
                  </div>
                </div>

                <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                  <div className="rounded-xl bg-[#09090B] border border-emerald-500/30 p-4">
                    <div className="flex items-center gap-2 text-xs font-semibold text-emerald-400">
                      <CheckCircle2 className="h-4 w-4" /> 1. Başvuru Alındı
                    </div>
                  </div>
                  <div className="rounded-xl bg-[#09090B] border border-white/[0.08] p-4">
                    <div className="flex items-center gap-2 text-xs font-semibold text-white">
                      {trackedApp.status === "rejected" ? (
                        <XCircle className="h-4 w-4 text-rose-400" />
                      ) : trackedApp.status === "pending_review" ? (
                        <Clock className="h-4 w-4 text-amber-300" />
                      ) : (
                        <CheckCircle2 className="h-4 w-4 text-emerald-400" />
                      )}
                      2. Onay &amp; Ödeme
                    </div>
                  </div>
                  <div className="rounded-xl bg-[#09090B] border border-white/[0.08] p-4">
                    <div className="flex items-center gap-2 text-xs font-semibold text-white">
                      <ShieldCheck
                        className={`h-4 w-4 ${
                          trackedApp.status === "active"
                            ? "text-emerald-400"
                            : "text-zinc-600"
                        }`}
                      />
                      3. Giriş Aktif
                    </div>
                  </div>
                </div>

                {trackedApp.status === "approved_awaiting_payment" && (
                  <div className="rounded-xl bg-[#09090B] border border-white/[0.1] p-5 space-y-3 text-xs">
                    <div className="flex items-center gap-2 font-semibold text-white">
                      <CreditCard className="h-4 w-4 text-emerald-400" />
                      Ödeme Talimatı (Havale / EFT / FAST)
                    </div>
                    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                      <div>
                        <div className="text-zinc-500">Alıcı</div>
                        <div className="mt-0.5 text-white font-medium">
                          {trackedApp.payment_recipient}
                        </div>
                      </div>
                      <div>
                        <div className="text-zinc-500">Ödeme Referansı</div>
                        <div className="mt-0.5 font-mono text-emerald-400 font-semibold">
                          {trackedApp.payment_reference}
                        </div>
                      </div>
                      <div className="sm:col-span-2">
                        <div className="text-zinc-500">IBAN</div>
                        <div className="mt-0.5 font-mono text-white">
                          {trackedApp.payment_iban}
                        </div>
                      </div>
                    </div>
                  </div>
                )}

                {trackedApp.status === "active" && (
                  <div className="rounded-xl bg-emerald-500/10 border border-emerald-500/25 p-5 flex flex-wrap items-center justify-between gap-4">
                    <div className="text-xs text-emerald-200">
                      Hesabınız aktif! <strong>{trackedApp.email}</strong> ile
                      hemen giriş yapabilirsiniz
                    </div>
                    <Link
                      href="/panel"
                      className="rounded-full bg-white hover:bg-zinc-200 px-5 py-2 text-xs font-semibold text-[#09090B]"
                    >
                      Panele Giriş Yap
                    </Link>
                  </div>
                )}
              </div>
            )}
          </div>
        )}
      </main>
    </div>
  );
}

export default function BasvuruPage() {
  return (
    <Suspense
      fallback={
        <div className="min-h-screen bg-[#09090B] flex items-center justify-center text-zinc-400 text-sm">
          Yükleniyor...
        </div>
      }
    >
      <BasvuruContent />
    </Suspense>
  );
}
