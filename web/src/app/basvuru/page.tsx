"use client";

import React, { Suspense, useState } from "react";
import Link from "next/link";
import { useSearchParams } from "next/navigation";
import {
  AlertCircle,
  ArrowLeft,
  ArrowRight,
  Building2,
  CheckCircle2,
  Clock,
  CreditCard,
  Landmark,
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

function BasvuruContent() {
  const searchParams = useSearchParams();
  const initialPlanParam = searchParams.get("paket") as PlanTier | null;
  const initialCycleParam =
    searchParams.get("donem") === "annual" ? "annual" : "monthly";
  const initialMode = searchParams.get("takip") ? "track" : "apply";

  const [mode, setMode] = useState<"apply" | "track">(initialMode);

  // Application Form State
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

  // Tracking State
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
          : "Başvuru gönderilirken hata oluştu."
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
          : "Başvuru takip kodu bulunamadı."
      );
    } finally {
      setTrackingBusy(false);
    }
  }

  return (
    <div className="min-h-screen bg-[#F8FAFC]">
      {/* Top Bar */}
      <header className="bg-[#0A1628] text-white border-b border-white/10">
        <div className="max-w-5xl mx-auto px-6 h-16 flex items-center justify-between">
          <Link href="/" className="flex items-center gap-2.5">
            <div className="h-9 w-9 rounded-xl bg-gradient-to-br from-[#C89B3C] to-[#9A7222] flex items-center justify-center shadow-sm">
              <Landmark className="h-5 w-5 text-[#0A1628]" />
            </div>
            <div>
              <div className="text-base font-bold tracking-wide leading-none">
                MERDİBAN
              </div>
              <div className="text-[10px] text-[#E6C77E] tracking-widest uppercase mt-0.5">
                merdiban.com.tr
              </div>
            </div>
          </Link>

          <div className="flex items-center gap-3">
            <Link
              href="/"
              className="inline-flex items-center gap-1.5 text-xs text-slate-300 hover:text-white transition-colors"
            >
              <ArrowLeft className="h-3.5 w-3.5" />
              Ana Sayfa
            </Link>
            <Link
              href="/panel"
              className="rounded-xl bg-[#0D9488] hover:bg-[#14B8A6] px-4 py-2 text-xs font-semibold text-white transition-colors"
            >
              Üye Girişi
            </Link>
          </div>
        </div>
      </header>

      <main className="max-w-4xl mx-auto px-6 py-10 space-y-6">
        {/* Mode Switcher */}
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div>
            <h1 className="text-2xl font-bold text-[#0A1628] tracking-tight">
              Merdiban Ofis Üyelik Başvurusu
            </h1>
            <p className="text-sm text-slate-500 mt-1">
              Başvurunuz incelenip onaylandıktan ve ödeme doğrulandıktan sonra
              ofis hesabınız belirlediğiniz şifreyle anında aktif edilir.
            </p>
          </div>

          <div className="inline-flex rounded-xl bg-white border border-slate-200 p-1 shadow-sm">
            <button
              type="button"
              onClick={() => {
                setError(null);
                setMode("apply");
              }}
              className={`rounded-lg px-4 py-2 text-xs font-semibold transition-colors ${
                mode === "apply"
                  ? "bg-[#0A1628] text-white"
                  : "text-slate-600 hover:text-[#0A1628]"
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
              className={`rounded-lg px-4 py-2 text-xs font-semibold transition-colors ${
                mode === "track"
                  ? "bg-[#0A1628] text-white"
                  : "text-slate-600 hover:text-[#0A1628]"
              }`}
            >
              Başvuru &amp; Ödeme Takip
            </button>
          </div>
        </div>

        {error && (
          <div className="rounded-xl bg-rose-50 border border-rose-200 px-4 py-3 text-xs text-rose-800 flex items-center gap-2">
            <AlertCircle className="h-4 w-4 text-rose-600 shrink-0" />
            <span>{error}</span>
          </div>
        )}

        {/* APPLY MODE */}
        {mode === "apply" &&
          (submittedApp ? (
            <div className="bg-white rounded-2xl border border-teal-200 shadow-sm p-8 text-center space-y-4">
              <div className="h-14 w-14 rounded-2xl bg-teal-50 border border-teal-200 flex items-center justify-center mx-auto">
                <CheckCircle2 className="h-7 w-7 text-[#0D9488]" />
              </div>
              <h2 className="text-xl font-bold text-[#0A1628]">
                Başvurunuz Başarıyla Alındı!
              </h2>
              <p className="text-sm text-slate-600 max-w-lg mx-auto">
                <strong>{submittedApp.office_name}</strong> için üyelik talebiniz
                incelenmek üzere Merdiban onay ekibine iletildi.
              </p>
              <div className="inline-block rounded-2xl bg-[#0A1628] text-white px-6 py-4">
                <div className="text-[11px] uppercase tracking-widest text-[#E6C77E]">
                  Başvuru Takip Kodunuz
                </div>
                <div className="mt-1 font-mono text-2xl font-bold tracking-wider">
                  {submittedApp.tracking_code}
                </div>
              </div>
              <p className="text-xs text-slate-500 max-w-md mx-auto">
                Bu kod ile başvurunuzun onay ve ödeme durumunu dilediğiniz zaman
                sorgulayabilirsiniz. Ödeme onaylandığında{" "}
                <strong>{submittedApp.email}</strong> ve belirlediğiniz şifreyle
                doğrudan giriş yapabileceksiniz.
              </p>
              <div className="pt-2 flex flex-wrap items-center justify-center gap-3">
                <button
                  type="button"
                  onClick={() => {
                    setTrackedApp(submittedApp);
                    setMode("track");
                  }}
                  className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] px-5 py-2.5 text-xs font-semibold text-white"
                >
                  Durumu Takip Et
                  <ArrowRight className="h-4 w-4" />
                </button>
                <Link
                  href="/"
                  className="rounded-xl border border-slate-300 bg-white hover:bg-slate-50 px-5 py-2.5 text-xs font-semibold text-[#0A1628]"
                >
                  Ana Sayfaya Dön
                </Link>
              </div>
            </div>
          ) : (
            <form
              onSubmit={handleSubmit}
              className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-6 sm:p-8 space-y-6"
            >
              {/* Plan Selection */}
              <div className="space-y-3">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <label className="text-xs font-semibold uppercase tracking-wider text-slate-500">
                    1. Paket &amp; Dönem Seçimi
                  </label>
                  <div className="inline-flex rounded-lg bg-slate-100 p-0.5 text-xs">
                    <button
                      type="button"
                      onClick={() => setBillingCycle("monthly")}
                      className={`rounded-md px-3 py-1 font-semibold ${
                        billingCycle === "monthly"
                          ? "bg-white text-[#0A1628] shadow-sm"
                          : "text-slate-500"
                      }`}
                    >
                      Aylık
                    </button>
                    <button
                      type="button"
                      onClick={() => setBillingCycle("annual")}
                      className={`rounded-md px-3 py-1 font-semibold ${
                        billingCycle === "annual"
                          ? "bg-white text-[#0F766E] shadow-sm"
                          : "text-slate-500"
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
                        className={`text-left rounded-xl border p-3.5 transition-all ${
                          active
                            ? "border-[#0D9488] bg-teal-50/70 ring-2 ring-[#0D9488]/20"
                            : "border-slate-200 hover:border-slate-300 bg-white"
                        }`}
                      >
                        <div className="flex items-center justify-between gap-1">
                          <span className="text-xs font-bold text-[#0A1628]">
                            {plan.name}
                          </span>
                          {plan.popular && (
                            <span className="rounded bg-[#C89B3C]/20 text-[#8A6518] px-1.5 py-0.5 text-[10px] font-bold">
                              Popüler
                            </span>
                          )}
                        </div>
                        <div className="mt-1 text-sm font-bold text-[#0F766E] font-mono">
                          {priceText}
                        </div>
                        <div className="mt-0.5 text-[11px] text-slate-500">
                          {plan.ocrLimitLabel}
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Office Info */}
              <div className="space-y-3 pt-2 border-t border-slate-100">
                <div className="text-xs font-semibold uppercase tracking-wider text-slate-500">
                  2. SMMM Ofis &amp; Yetkili Bilgileri
                </div>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      SMMM Ofis / Şirket Unvanı *
                    </label>
                    <input
                      type="text"
                      required
                      value={officeName}
                      onChange={(e) => setOfficeName(e.target.value)}
                      placeholder="Ör. Güner Mali Müşavirlik"
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      Yetkili Ad Soyad *
                    </label>
                    <input
                      type="text"
                      required
                      value={contactName}
                      onChange={(e) => setContactName(e.target.value)}
                      placeholder="Ör. Ahmet Yılmaz, SMMM"
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      Ofis VKN / TCKN *
                    </label>
                    <input
                      type="text"
                      required
                      value={taxId}
                      onChange={(e) => setTaxId(e.target.value)}
                      placeholder="10 veya 11 haneli numara"
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 font-mono text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      Telefon *
                    </label>
                    <input
                      type="tel"
                      required
                      value={phone}
                      onChange={(e) => setPhone(e.target.value)}
                      placeholder="05XX XXX XX XX"
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      Şehir *
                    </label>
                    <input
                      type="text"
                      required
                      value={city}
                      onChange={(e) => setCity(e.target.value)}
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      Mevcut Mükellef Sayınız
                    </label>
                    <input
                      type="number"
                      min={1}
                      max={5000}
                      value={estimatedCompanies}
                      onChange={(e) =>
                        setEstimatedCompanies(Number(e.target.value) || 1)
                      }
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 font-mono text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                </div>
              </div>

              {/* Login Credentials */}
              <div className="space-y-3 pt-2 border-t border-slate-100">
                <div className="text-xs font-semibold uppercase tracking-wider text-slate-500">
                  3. Panel Giriş Bilgileriniz (Onay &amp; Ödeme Sonrası Aktif Olur)
                </div>
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      E-Posta Adresi *
                    </label>
                    <input
                      type="email"
                      required
                      value={email}
                      onChange={(e) => setEmail(e.target.value)}
                      placeholder="smmm@ofisiniz.com.tr"
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-xs font-medium text-slate-700 mb-1">
                      Panel Şifreniz (en az 8 karakter) *
                    </label>
                    <input
                      type="password"
                      required
                      minLength={8}
                      value={password}
                      onChange={(e) => setPassword(e.target.value)}
                      placeholder="••••••••"
                      className="w-full rounded-xl border border-slate-300 px-3.5 py-2.5 text-sm text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                    />
                  </div>
                </div>
                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">
                    Ek Notlar (Opsiyonel — 150+ Özel Anlaşma talepleri için)
                  </label>
                  <textarea
                    rows={2}
                    value={notes}
                    onChange={(e) => setNotes(e.target.value)}
                    placeholder="Kullandığınız muhasebe programı (Luca vb.), mükellef dağılımı veya özel talepleriniz..."
                    className="w-full rounded-xl border border-slate-300 px-3.5 py-2 text-xs text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                  />
                </div>
              </div>

              <div className="flex flex-wrap items-center justify-between gap-4 pt-3 border-t border-slate-100">
                <div className="text-xs text-slate-500">
                  Seçili Paket:{" "}
                  <strong className="text-[#0A1628]">
                    {selectedPlanInfo.name}
                  </strong>{" "}
                  —{" "}
                  <strong className="text-[#0F766E]">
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
                  className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] disabled:opacity-60 px-6 py-3 text-sm font-semibold text-white shadow-sm transition-colors"
                >
                  {submitting ? "Gönderiliyor..." : "Üyelik Başvurusunu Gönder"}
                  <ArrowRight className="h-4 w-4" />
                </button>
              </div>
            </form>
          ))}

        {/* TRACK MODE */}
        {mode === "track" && (
          <div className="space-y-5">
            <form
              onSubmit={handleTrack}
              className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-6 flex flex-col sm:flex-row gap-3"
            >
              <div className="relative flex-1">
                <Search className="h-4 w-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
                <input
                  type="text"
                  required
                  value={trackCode}
                  onChange={(e) => setTrackCode(e.target.value)}
                  placeholder="Başvuru takip kodunuzu girin (Ör. MRD-A1B2C3)"
                  className="w-full rounded-xl border border-slate-300 pl-10 pr-4 py-2.5 font-mono text-sm uppercase text-[#0A1628] focus:border-[#0D9488] focus:outline-none"
                />
              </div>
              <button
                type="submit"
                disabled={trackingBusy}
                className="rounded-xl bg-[#0A1628] hover:bg-slate-800 disabled:opacity-60 px-6 py-2.5 text-sm font-semibold text-white"
              >
                {trackingBusy ? "Sorgulanıyor..." : "Durumu Sorgula"}
              </button>
            </form>

            {trackedApp && (
              <div className="bg-white rounded-2xl border border-slate-200/90 shadow-sm p-6 space-y-5">
                <div className="flex flex-wrap items-center justify-between gap-3 pb-4 border-b border-slate-100">
                  <div>
                    <div className="text-xs font-mono text-slate-400">
                      {trackedApp.tracking_code}
                    </div>
                    <h3 className="text-lg font-bold text-[#0A1628]">
                      {trackedApp.office_name}
                    </h3>
                  </div>
                  <div className="text-right">
                    <div className="text-xs text-slate-500">
                      {MERDIBAN_PLANS.find(
                        (p) => p.tier === trackedApp.requested_plan
                      )?.name ?? trackedApp.requested_plan}
                    </div>
                    <div className="font-mono text-sm font-bold text-[#0F766E]">
                      {Number(trackedApp.quoted_amount_try).toLocaleString(
                        "tr-TR"
                      )}{" "}
                      ₺ + KDV
                    </div>
                  </div>
                </div>

                {/* 3-Step Progress Bar */}
                <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                  <div className="rounded-xl border border-teal-200 bg-teal-50/70 p-3.5">
                    <div className="flex items-center gap-2 text-xs font-bold text-[#0F766E]">
                      <CheckCircle2 className="h-4 w-4" />
                      1. Başvuru Alındı
                    </div>
                    <p className="text-[11px] text-slate-600 mt-1">
                      Ofis bilgileriniz kayıt altına alındı.
                    </p>
                  </div>

                  <div
                    className={`rounded-xl border p-3.5 ${
                      trackedApp.status === "approved_awaiting_payment" ||
                      trackedApp.status === "active"
                        ? "border-teal-200 bg-teal-50/70"
                        : trackedApp.status === "rejected"
                          ? "border-rose-200 bg-rose-50"
                          : "border-amber-200 bg-amber-50/70"
                    }`}
                  >
                    <div className="flex items-center gap-2 text-xs font-bold text-[#0A1628]">
                      {trackedApp.status === "rejected" ? (
                        <XCircle className="h-4 w-4 text-rose-600" />
                      ) : trackedApp.status === "pending_review" ? (
                        <Clock className="h-4 w-4 text-amber-600" />
                      ) : (
                        <CheckCircle2 className="h-4 w-4 text-[#0D9488]" />
                      )}
                      2. Onay &amp; Ödeme
                    </div>
                    <p className="text-[11px] text-slate-600 mt-1">
                      {trackedApp.status === "pending_review"
                        ? "Başvurunuz Merdiban ekibi tarafından inceleniyor."
                        : trackedApp.status === "approved_awaiting_payment"
                          ? "Başvurunuz onaylandı! Aşağıdaki bilgilerle ödemenizi tamamlayın."
                          : trackedApp.status === "active"
                            ? "Ödemeniz doğrulandı."
                            : "Başvuru onaylanmadı."}
                    </p>
                  </div>

                  <div
                    className={`rounded-xl border p-3.5 ${
                      trackedApp.status === "active"
                        ? "border-teal-300 bg-teal-50"
                        : "border-slate-200 bg-slate-50"
                    }`}
                  >
                    <div className="flex items-center gap-2 text-xs font-bold text-[#0A1628]">
                      <ShieldCheck
                        className={`h-4 w-4 ${
                          trackedApp.status === "active"
                            ? "text-[#0D9488]"
                            : "text-slate-400"
                        }`}
                      />
                      3. Sistem Girişi Aktif
                    </div>
                    <p className="text-[11px] text-slate-600 mt-1">
                      {trackedApp.status === "active"
                        ? "Hesabınız hazır! Hemen giriş yapabilirsiniz."
                        : "Ödeme onayı sonrası anında açılır."}
                    </p>
                  </div>
                </div>

                {/* Payment Box when Approved */}
                {trackedApp.status === "approved_awaiting_payment" && (
                  <div className="rounded-2xl bg-[#0A1628] text-white p-5 space-y-3">
                    <div className="flex items-center gap-2 text-sm font-semibold text-[#F4D58D]">
                      <CreditCard className="h-4 w-4" />
                      Ödeme Talimatı (Havale / EFT / FAST)
                    </div>
                    <div className="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
                      <div>
                        <div className="text-slate-400">Alıcı Unvanı</div>
                        <div className="font-semibold mt-0.5">
                          {trackedApp.payment_recipient}
                        </div>
                      </div>
                      <div>
                        <div className="text-slate-400">Ödenecek Tutar</div>
                        <div className="font-mono font-bold text-teal-300 mt-0.5">
                          {Number(trackedApp.quoted_amount_try).toLocaleString(
                            "tr-TR"
                          )}{" "}
                          ₺ + KDV
                        </div>
                      </div>
                      <div className="sm:col-span-2">
                        <div className="text-slate-400">IBAN</div>
                        <div className="font-mono font-semibold mt-0.5">
                          {trackedApp.payment_iban}
                        </div>
                      </div>
                      <div className="sm:col-span-2">
                        <div className="text-slate-400">
                          Açıklamaya Yazılacak Ödeme Referans Kodu
                        </div>
                        <div className="font-mono text-base font-bold text-[#F4D58D] mt-0.5">
                          {trackedApp.payment_reference}
                        </div>
                      </div>
                    </div>
                  </div>
                )}

                {/* Ready to Login CTA */}
                {trackedApp.status === "active" && (
                  <div className="rounded-2xl bg-teal-50 border border-teal-200 p-5 flex flex-wrap items-center justify-between gap-4">
                    <div>
                      <div className="text-sm font-bold text-[#0F766E]">
                        Merdiban Ofis Hesabınız Aktif!
                      </div>
                      <p className="text-xs text-slate-600 mt-0.5">
                        <strong>{trackedApp.email}</strong> ve başvuru sırasında
                        belirlediğiniz şifre ile hemen giriş yapabilirsiniz.
                      </p>
                    </div>
                    <Link
                      href="/panel"
                      className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#0F766E] px-5 py-2.5 text-xs font-semibold text-white shadow-sm"
                    >
                      <Building2 className="h-4 w-4" />
                      Merdiban Paneline Giriş Yap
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
        <div className="min-h-screen bg-[#0A1628] flex items-center justify-center text-white text-sm">
          Merdiban Başvuru Ekranı yükleniyor...
        </div>
      }
    >
      <BasvuruContent />
    </Suspense>
  );
}
