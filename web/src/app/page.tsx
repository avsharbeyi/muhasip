"use client";

import React, { useState } from "react";
import Link from "next/link";
import {
  ArrowRight,
  ArrowUpRight,
  Check,
  ChevronDown,
  Landmark,
  Play,
} from "lucide-react";
import { MERDIBAN_PLANS } from "@/lib/api";

type ScreenTab = "onay" | "banka" | "kasa" | "analiz";

const SCREEN_TABS: {
  id: ScreenTab;
  label: string;
  title: string;
  desc: string;
  image: string;
}[] = [
  {
    id: "onay",
    label: "Onay Kuyruğu",
    title: "Evraklar okunur, yevmiye fişleri onayınıza hazır gelir",
    desc: "GİB e-Fatura ZIP paketleri ve WhatsApp fiş fotoğrafları saniyeler içinde denk yevmiye fişine dönüşür — binek araç %70/%30 KKEG ve 950/951 nazım hesapları otomatik ayrılır",
    image: "/images/panel-onay.png",
  },
  {
    id: "banka",
    label: "Banka ve Mizan",
    title: "Yüzlerce banka hareketi tek seferde fişlenir, mizan anlık güncellenir",
    desc: "Bankadan inen ham Excel ekstreleri tek tıkla okunur — POS tahsilatları, komisyonlar ve havaleler günlük fişlere dönüşür, negatif kasa ve banka uyarıları anında görünür",
    image: "/images/panel-banka.png",
  },
  {
    id: "kasa",
    label: "Şifreli Kasa ve E-Tebligat",
    title: "GİB şifreleri, Mali Mühür ve e-Tebligat süreleri güvende",
    desc: "Tüm mükelleflerin portal şifrelerini şifreli kasada saklayın — Mali Mühür bitiş tarihlerini ve 5 ile 30 günlük e-Tebligat sürelerini tek ekrandan takip edin",
    image: "/images/panel-kasa.png",
  },
  {
    id: "analiz",
    label: "KDV İade ve Vergi Analizi",
    title: "KDV iade tabloları, Adat risk analizi ve vergi simülatörü",
    desc: "İndirilecek ve Yüklenilen KDV iade listelerini tek tıkla çıkarın — 100/131 Adat risklerini ve Şahıs vs. Limited vergi farkını anında görün",
    image: "/images/panel-analiz.png",
  },
];

const FAQS = [
  {
    q: "Merdiban ismi nereden geliyor?",
    a: "Osmanlı'da 500 yıl boyunca kullanılan sistemli devlet muhasebesi usulünün adıdır",
  },
  {
    q: "Mükellef verilerimiz yurtdışına çıkıyor mu?",
    a: "Hayır — tüm evraklar ve fiş okuma işlemleri yalnızca Türkiye içinde işlenir, KVKK'ya tam uyumludur",
  },
  {
    q: "e-Fatura ve banka ekstreleri kotadan düşer mi?",
    a: "Hayır — e-Fatura, banka ekstresi, mizan ve KDV beyanname hazırlığı tüm paketlerde sınırsızdır. Şirket başı aylık 100 belge kotası yalnızca fotoğraf ve PDF fişler içindir",
  },
  {
    q: "Üyelik süreci nasıl işliyor?",
    a: "Paketinizi seçip başvurunuzu gönderirsiniz. Onay ve ödeme doğrulaması sonrası ofis hesabınız belirlediğiniz şifreyle hemen açılır",
  },
];

export default function MerdibanLandingPage() {
  const [activeScreen, setActiveScreen] = useState<ScreenTab>("onay");
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">(
    "monthly"
  );
  const [openFaq, setOpenFaq] = useState<number | null>(0);

  const currentScreen =
    SCREEN_TABS.find((t) => t.id === activeScreen) ?? SCREEN_TABS[0];

  return (
    <div className="min-h-screen bg-[#F5F5F2] text-[#111318]">
      {/* Floating Translucent Pill Navbar */}
      <div className="fixed inset-x-0 top-4 z-50 px-4 flex justify-center">
        <header className="w-full max-w-5xl rounded-full bg-white/85 backdrop-blur-xl border border-black/[0.07] shadow-[0_8px_30px_rgba(0,0,0,0.06)] px-4 sm:px-6 h-14 flex items-center justify-between gap-4">
          <Link href="/" className="flex items-center gap-2.5">
            <span className="h-8 w-8 rounded-full bg-[#111318] text-white flex items-center justify-center">
              <Landmark className="h-4 w-4" />
            </span>
            <span className="text-[15px] font-semibold tracking-tight text-[#111318]">
              Merdiban
            </span>
          </Link>

          <nav className="hidden md:flex items-center gap-7 text-[13px] font-medium text-neutral-600">
            <a href="#tanitim-filmi" className="hover:text-[#111318] transition-colors">
              Tanıtım Filmi
            </a>
            <a href="#ekranlar" className="hover:text-[#111318] transition-colors">
              Sistem Ekranları
            </a>
            <a href="#paketler" className="hover:text-[#111318] transition-colors">
              Paketler
            </a>
            <Link
              href="/basvuru?takip=1"
              className="hover:text-[#111318] transition-colors"
            >
              Başvuru Takip
            </Link>
          </nav>

          <div className="flex items-center gap-2">
            <Link
              href="/panel"
              className="rounded-full px-4 py-1.5 text-[13px] font-medium text-neutral-700 hover:bg-neutral-100 transition-colors"
            >
              Üye Girişi
            </Link>
            <Link
              href="/basvuru"
              className="rounded-full bg-[#111318] hover:bg-neutral-800 px-4 py-1.5 text-[13px] font-medium text-white transition-colors"
            >
              Başvuru Yap
            </Link>
          </div>
        </header>
      </div>

      {/* Hero Section */}
      <section className="max-w-6xl mx-auto px-6 pt-32 pb-16 sm:pt-40 sm:pb-24">
        <div className="text-center max-w-3xl mx-auto">
          <p className="text-xs font-semibold uppercase tracking-[0.18em] text-[#0D7A6F] mb-4">
            merdiban.com.tr • SMMM Ofis Otomasyonu
          </p>
          <h1 className="text-4xl sm:text-6xl lg:text-[68px] font-semibold tracking-[-0.04em] leading-[1.04] text-[#111318]">
            Günlerce süren mesai
            <br />
            dakikalara iniyor
          </h1>
          <p className="mt-5 text-base sm:text-lg text-neutral-600 leading-relaxed max-w-xl mx-auto">
            Toplu e-Fatura paketleri, WhatsApp fiş fotoğrafları, banka ekstreleri
            ve KDV beyannameleri tek panelde otomatik hazırlanır
          </p>

          <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
            <Link
              href="/basvuru"
              className="inline-flex items-center gap-2 rounded-full bg-[#111318] hover:bg-neutral-800 px-7 py-3.5 text-sm font-medium text-white shadow-[0_10px_28px_rgba(17,19,24,0.18)] transition-all hover:-translate-y-0.5"
            >
              Üyelik Başvurusu Yap
              <ArrowRight className="h-4 w-4" />
            </Link>
            <a
              href="#tanitim-filmi"
              className="inline-flex items-center gap-2 rounded-full border border-neutral-300 bg-white hover:bg-neutral-50 px-7 py-3.5 text-sm font-medium text-[#111318] transition-all hover:-translate-y-0.5"
            >
              <Play className="h-3.5 w-3.5 fill-current" />
              2 Dakikalık Tanıtım Filmi
            </a>
          </div>
        </div>

        {/* 2-Minute Promotional Film Player */}
        <div
          id="tanitim-filmi"
          className="mt-14 rounded-[28px] overflow-hidden border border-black/[0.09] bg-[#111318] shadow-[0_30px_90px_rgba(17,19,24,0.18)]"
        >
          <div className="px-5 py-3 border-b border-white/10 flex items-center justify-between text-xs text-neutral-400">
            <div className="flex items-center gap-2">
              <span className="h-2 w-2 rounded-full bg-[#4FD1C5]" />
              <span className="font-medium text-white">
                Merdiban Tanıtım Filmi
              </span>
            </div>
            <span className="font-mono text-[11px]">02:00 • Full HD</span>
          </div>
          <div className="aspect-video w-full bg-[#0B0E14]">
            <video
              controls
              playsInline
              preload="metadata"
              poster="/images/panel-onay.png"
              className="h-full w-full object-cover"
            >
              <source src="/video/merdiban-tanitim.mp4" type="video/mp4" />
            </video>
          </div>
        </div>
      </section>

      {/* Real System Screenshots — Interactive Switcher */}
      <section id="ekranlar" className="max-w-6xl mx-auto px-6 py-16 sm:py-24">
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-6 mb-8">
          <div className="max-w-xl">
            <p className="text-xs font-semibold uppercase tracking-[0.16em] text-[#0D7A6F]">
              Sistemin İçinden
            </p>
            <h2 className="mt-2 text-3xl sm:text-4xl font-semibold tracking-tight text-[#111318]">
              Gerçek Merdiban ekranları
            </h2>
          </div>

          <div className="inline-flex flex-wrap gap-1.5 rounded-full bg-white border border-black/[0.08] p-1.5 shadow-sm self-start">
            {SCREEN_TABS.map((tab) => (
              <button
                key={tab.id}
                type="button"
                onClick={() => setActiveScreen(tab.id)}
                className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors ${
                  activeScreen === tab.id
                    ? "bg-[#111318] text-white"
                    : "text-neutral-600 hover:text-[#111318]"
                }`}
              >
                {tab.label}
              </button>
            ))}
          </div>
        </div>

        <div className="rounded-[28px] bg-white border border-black/[0.08] shadow-[0_24px_70px_rgba(17,19,24,0.08)] overflow-hidden">
          <div className="p-6 sm:p-8 border-b border-neutral-100 flex flex-col md:flex-row md:items-center justify-between gap-4">
            <div>
              <h3 className="text-xl font-semibold text-[#111318]">
                {currentScreen.title}
              </h3>
              <p className="mt-1.5 text-sm text-neutral-600 max-w-2xl leading-relaxed">
                {currentScreen.desc}
              </p>
            </div>
            <Link
              href="/panel"
              className="inline-flex items-center gap-1.5 rounded-full border border-neutral-300 px-4 py-2 text-xs font-medium text-[#111318] hover:bg-neutral-50 shrink-0 self-start"
            >
              Paneli Aç
              <ArrowUpRight className="h-3.5 w-3.5" />
            </Link>
          </div>
          <div className="bg-[#EEF1F5] p-3 sm:p-6">
            <div className="rounded-2xl overflow-hidden border border-black/[0.08] shadow-md bg-white">
              <img
                src={currentScreen.image}
                alt={currentScreen.title}
                className="w-full h-auto block"
              />
            </div>
          </div>
        </div>

        {/* 2-Up Real System Gallery Below */}
        <div className="mt-8 grid grid-cols-1 lg:grid-cols-2 gap-6">
          <div className="group rounded-[24px] bg-white border border-black/[0.07] overflow-hidden shadow-[0_12px_36px_rgba(17,19,24,0.05)]">
            <div className="p-6 pb-4">
              <span className="text-xs font-semibold uppercase tracking-[0.12em] text-[#0D7A6F]">
                Banka ve Mizan
              </span>
              <h3 className="mt-1.5 text-xl font-semibold text-[#111318]">
                Ekstreyi yükleyin, günlük fişler ve mizan anında oluşsun
              </h3>
            </div>
            <div className="px-4 pb-4">
              <div className="rounded-xl overflow-hidden border border-black/[0.07]">
                <img
                  src="/images/panel-banka.png"
                  alt="Merdiban Banka ve Mizan ekranı"
                  className="w-full h-auto block transition-transform duration-500 group-hover:scale-[1.02]"
                />
              </div>
            </div>
          </div>

          <div className="group rounded-[24px] bg-white border border-black/[0.07] overflow-hidden shadow-[0_12px_36px_rgba(17,19,24,0.05)]">
            <div className="p-6 pb-4">
              <span className="text-xs font-semibold uppercase tracking-[0.12em] text-[#9A7222]">
                Şifreli Kasa ve E-Tebligat
              </span>
              <h3 className="mt-1.5 text-xl font-semibold text-[#111318]">
                Mükellef şifreleri, Mali Mühür ve tebligat süreleri tek yerde
              </h3>
            </div>
            <div className="px-4 pb-4">
              <div className="rounded-xl overflow-hidden border border-black/[0.07]">
                <img
                  src="/images/panel-kasa.png"
                  alt="Merdiban Şifreli Kasa ve E-Tebligat ekranı"
                  className="w-full h-auto block transition-transform duration-500 group-hover:scale-[1.02]"
                />
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Dark Contrast Band — 3-Step Onboarding */}
      <section className="bg-[#111318] text-white py-20">
        <div className="max-w-6xl mx-auto px-6">
          <div className="flex flex-col md:flex-row md:items-end justify-between gap-4 mb-12">
            <div>
              <p className="text-xs font-semibold uppercase tracking-[0.16em] text-[#4FD1C5]">
                Üyelik Süreci
              </p>
              <h2 className="mt-2 text-3xl sm:text-4xl font-semibold tracking-tight">
                3 adımda ofisiniz yayında
              </h2>
            </div>
            <Link
              href="/basvuru?takip=1"
              className="text-xs font-medium text-neutral-300 hover:text-white underline underline-offset-4"
            >
              Mevcut başvuruyu takip et
            </Link>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
            <div className="rounded-2xl bg-white/[0.04] border border-white/[0.08] p-7">
              <div className="font-mono text-xs text-[#E6C77E] mb-3">01</div>
              <h3 className="text-lg font-semibold">Başvuru</h3>
              <p className="mt-2 text-sm text-neutral-400 leading-relaxed">
                Paketinizi seçin, ofis bilgilerinizi ve panel şifrenizi girin
              </p>
            </div>
            <div className="rounded-2xl bg-white/[0.04] border border-white/[0.08] p-7">
              <div className="font-mono text-xs text-[#4FD1C5] mb-3">02</div>
              <h3 className="text-lg font-semibold">Onay ve Ödeme</h3>
              <p className="mt-2 text-sm text-neutral-400 leading-relaxed">
                Başvurunuz onaylandığında takip kodunuzla ödeme bilgisi açılır
              </p>
            </div>
            <div className="rounded-2xl bg-white/[0.04] border border-white/[0.08] p-7">
              <div className="font-mono text-xs text-white mb-3">03</div>
              <h3 className="text-lg font-semibold">Anında Giriş</h3>
              <p className="mt-2 text-sm text-neutral-400 leading-relaxed">
                Ödeme doğrulandığı saniye ofis hesabınız açılır ve giriş
                yaparsınız
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Pricing — 6 Clean Packages */}
      <section id="paketler" className="max-w-6xl mx-auto px-6 py-24">
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-6 mb-12">
          <div>
            <p className="text-xs font-semibold uppercase tracking-[0.16em] text-[#0D7A6F]">
              Paketler
            </p>
            <h2 className="mt-2 text-3xl sm:text-5xl font-semibold tracking-[-0.03em] text-[#111318]">
              Mükellef sayınıza göre paketler
            </h2>
            <p className="mt-3 text-sm text-neutral-600">
              e-Fatura, banka ekstresi, mizan ve KDV beyannameleri sınırsız —
              fiş okuma kotası her şirket için aylık 100 belge
            </p>
          </div>

          <div className="inline-flex rounded-full border border-neutral-300 bg-white p-1 self-start shadow-sm">
            <button
              type="button"
              onClick={() => setBillingCycle("monthly")}
              className={`rounded-full px-5 py-2 text-xs font-medium transition-colors ${
                billingCycle === "monthly"
                  ? "bg-[#111318] text-white"
                  : "text-neutral-600 hover:text-[#111318]"
              }`}
            >
              Aylık
            </button>
            <button
              type="button"
              onClick={() => setBillingCycle("annual")}
              className={`rounded-full px-5 py-2 text-xs font-medium transition-colors ${
                billingCycle === "annual"
                  ? "bg-[#111318] text-white"
                  : "text-neutral-600 hover:text-[#111318]"
              }`}
            >
              Yıllık (2 Ay Hediye)
            </button>
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
          {MERDIBAN_PLANS.map((plan) => {
            const isPopular = Boolean(plan.popular);
            const displayPrice = plan.isCustomAgreement
              ? "Özel Anlaşma"
              : billingCycle === "annual"
                ? `${plan.annualPriceTry?.toLocaleString("tr-TR")} ₺`
                : `${plan.monthlyPriceTry?.toLocaleString("tr-TR")} ₺`;

            return (
              <div
                key={plan.tier}
                className={`rounded-[24px] p-7 flex flex-col justify-between border transition-all hover:-translate-y-0.5 ${
                  isPopular
                    ? "bg-[#111318] text-white border-[#111318] shadow-[0_20px_50px_rgba(17,19,24,0.18)]"
                    : "bg-white text-[#111318] border-black/[0.07] shadow-[0_6px_24px_rgba(17,19,24,0.04)]"
                }`}
              >
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <h3 className="text-base font-semibold">{plan.name}</h3>
                    {isPopular && (
                      <span className="rounded-full bg-white/15 px-2.5 py-0.5 text-[11px] font-medium text-white">
                        Önerilen
                      </span>
                    )}
                  </div>

                  <div className="mt-5 flex items-baseline gap-1.5">
                    <span className="font-mono text-3xl font-semibold tracking-tight">
                      {displayPrice}
                    </span>
                    {!plan.isCustomAgreement && (
                      <span
                        className={`text-xs ${
                          isPopular ? "text-neutral-400" : "text-neutral-500"
                        }`}
                      >
                        + KDV / {billingCycle === "annual" ? "yıl" : "ay"}
                      </span>
                    )}
                  </div>

                  <div
                    className={`mt-1 text-xs ${
                      isPopular ? "text-neutral-400" : "text-neutral-500"
                    }`}
                  >
                    {plan.perCompanyTry
                      ? `Mükellef başı ~${plan.perCompanyTry} ₺ / ay`
                      : "150+ mükellef için özel anlaşma"}
                  </div>

                  <ul
                    className={`mt-6 space-y-2.5 text-xs border-t pt-5 ${
                      isPopular
                        ? "border-white/10 text-neutral-300"
                        : "border-neutral-100 text-neutral-600"
                    }`}
                  >
                    <li className="flex items-center gap-2">
                      <Check className="h-3.5 w-3.5 text-[#0D7A6F] shrink-0" />
                      <span>{plan.companiesLabel}</span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-3.5 w-3.5 text-[#0D7A6F] shrink-0" />
                      <span>{plan.ocrLimitLabel}</span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-3.5 w-3.5 text-[#0D7A6F] shrink-0" />
                      <span>Sınırsız e-Fatura ve Banka Ekstresi</span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-3.5 w-3.5 text-[#0D7A6F] shrink-0" />
                      <span>KDV-1/2 Beyanname ve Mizan</span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-3.5 w-3.5 text-[#0D7A6F] shrink-0" />
                      <span>Şifreli Kasa, E-Tebligat ve KDV İade</span>
                    </li>
                  </ul>
                </div>

                <Link
                  href={`/basvuru?paket=${plan.tier}&donem=${billingCycle}`}
                  className={`mt-7 w-full inline-flex items-center justify-center gap-2 rounded-full px-4 py-2.5 text-xs font-medium transition-colors ${
                    isPopular
                      ? "bg-white hover:bg-neutral-200 text-[#111318]"
                      : "bg-[#111318] hover:bg-neutral-800 text-white"
                  }`}
                >
                  {plan.isCustomAgreement
                    ? "Özel Anlaşma Başvurusu"
                    : "Başvuru Yap"}
                  <ArrowRight className="h-3.5 w-3.5" />
                </Link>
              </div>
            );
          })}
        </div>
      </section>

      {/* FAQ */}
      <section className="max-w-3xl mx-auto px-6 pb-24">
        <h2 className="text-2xl font-semibold tracking-tight text-[#111318] mb-6">
          Sıkça Sorulan Sorular
        </h2>
        <div className="rounded-[24px] bg-white border border-black/[0.07] divide-y divide-neutral-100 px-7">
          {FAQS.map((item, idx) => {
            const isOpen = openFaq === idx;
            return (
              <div key={item.q} className="py-5">
                <button
                  type="button"
                  onClick={() => setOpenFaq(isOpen ? null : idx)}
                  className="w-full flex items-center justify-between gap-4 text-left"
                >
                  <span className="text-sm font-medium text-[#111318]">
                    {item.q}
                  </span>
                  <ChevronDown
                    className={`h-4 w-4 text-neutral-400 shrink-0 transition-transform ${
                      isOpen ? "rotate-180 text-[#111318]" : ""
                    }`}
                  />
                </button>
                {isOpen && (
                  <p className="mt-2.5 text-sm text-neutral-600 leading-relaxed pr-8">
                    {item.a}
                  </p>
                )}
              </div>
            );
          })}
        </div>
      </section>

      {/* Footer */}
      <footer className="border-t border-neutral-200/80 bg-white py-10">
        <div className="max-w-6xl mx-auto px-6 flex flex-col sm:flex-row items-center justify-between gap-4 text-xs text-neutral-500">
          <div className="flex items-center gap-2 text-[#111318]">
            <Landmark className="h-4 w-4 text-[#0D7A6F]" />
            <span className="font-semibold">Merdiban</span>
            <span className="text-neutral-300">•</span>
            <span>merdiban.com.tr</span>
          </div>
          <div className="flex items-center gap-6">
            <Link href="/basvuru" className="hover:text-[#111318]">
              Başvuru
            </Link>
            <Link href="/basvuru?takip=1" className="hover:text-[#111318]">
              Başvuru Takip
            </Link>
            <Link href="/panel" className="hover:text-[#111318]">
              Üye Girişi
            </Link>
          </div>
          <div>%100 Türkiye İçi • KVKK Uyumlu</div>
        </div>
      </footer>
    </div>
  );
}
