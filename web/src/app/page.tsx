"use client";

import React, { useState } from "react";
import Link from "next/link";
import {
  ArrowRight,
  ArrowUpRight,
  Check,
  ChevronDown,
  FileSpreadsheet,
  KeyRound,
  Landmark,
  Receipt,
  ScanLine,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { MERDIBAN_PLANS } from "@/lib/api";

type ShowcaseTab = "efatura" | "ocr" | "banka" | "bdp";

const SHOWCASE_TABS: {
  id: ShowcaseTab;
  label: string;
}[] = [
  { id: "efatura", label: "e-Fatura ZIP" },
  { id: "ocr", label: "Fiş Fotoğrafı" },
  { id: "banka", label: "Banka Ekstresi" },
  { id: "bdp", label: "KDV Beyannamesi" },
];

const FAQS = [
  {
    q: "Merdiban ismi nereden geliyor?",
    a: "Merdiban, Osmanlı'da 500 yıl boyunca kullanılan sistemli devlet muhasebesi usulünün adıdır",
  },
  {
    q: "Mükellef verilerimiz yurtdışına çıkıyor mu?",
    a: "Hayır — tüm belgeler ve yapay zekâ işlemleri yalnızca Türkiye içinde işlenir, KVKK'ya tam uyumludur",
  },
  {
    q: "e-Fatura ve banka ekstreleri kotadan düşer mi?",
    a: "Hayır — e-Fatura, banka ekstresi, mizan ve Luca aktarımı tüm paketlerde sınırsızdır. Aylık şirket başı 100 belge kotası sadece fotoğraf ve PDF fişler içindir",
  },
  {
    q: "Üyelik nasıl başlıyor?",
    a: "Paketinizi seçip başvurunuzu gönderirsiniz. Onay ve ödeme sonrası ofis hesabınız belirlediğiniz şifreyle hemen açılır",
  },
];

export default function MerdibanLandingPage() {
  const [activeTab, setActiveTab] = useState<ShowcaseTab>("efatura");
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">(
    "monthly"
  );
  const [openFaq, setOpenFaq] = useState<number | null>(0);

  return (
    <div className="min-h-screen bg-[#F6F8FB] text-[#0B1324] relative overflow-x-hidden">
      {/* Vibrant Multi-Tone Studio Aurora Mesh Background */}
      <div
        className="pointer-events-none absolute inset-x-0 top-0 h-[820px]"
        style={{
          background:
            "radial-gradient(ellipse 60% 50% at 15% 10%, rgba(13,148,136,0.18), transparent 65%), radial-gradient(ellipse 55% 45% at 85% 12%, rgba(200,155,60,0.22), transparent 65%), radial-gradient(ellipse 50% 45% at 50% 35%, rgba(56,189,248,0.14), transparent 70%), linear-gradient(180deg, #FFFFFF 0%, #F6F8FB 100%)",
        }}
      />

      {/* Floating Frosted-Glass Pill Navbar */}
      <div className="fixed inset-x-0 top-4 z-50 px-4 flex justify-center">
        <header className="w-full max-w-4xl rounded-full bg-white/80 backdrop-blur-xl border border-slate-200/80 shadow-[0_10px_35px_rgba(15,23,42,0.08)] px-3 sm:px-5 h-14 flex items-center justify-between gap-4">
          <Link href="/" className="flex items-center gap-2.5 pl-1">
            <div className="h-8 w-8 rounded-full bg-gradient-to-br from-[#0D9488] via-[#0F1E36] to-[#C89B3C] flex items-center justify-center shadow-sm">
              <Landmark className="h-4 w-4 text-white" />
            </div>
            <span className="text-sm font-bold tracking-tight text-[#0B1324]">
              Merdiban
            </span>
          </Link>

          <nav className="hidden md:flex items-center gap-6 text-xs font-medium text-slate-600">
            <a href="#onizleme" className="hover:text-[#0B1324] transition-colors">
              Nasıl Çalışır
            </a>
            <a href="#ozellikler" className="hover:text-[#0B1324] transition-colors">
              Özellikler
            </a>
            <a href="#paketler" className="hover:text-[#0B1324] transition-colors">
              Paketler
            </a>
            <Link
              href="/basvuru?takip=1"
              className="hover:text-[#0B1324] transition-colors"
            >
              Başvuru Takip
            </Link>
          </nav>

          <div className="flex items-center gap-2">
            <Link
              href="/panel"
              className="rounded-full px-3.5 py-1.5 text-xs font-semibold text-slate-700 hover:bg-slate-100 transition-colors"
            >
              Üye Girişi
            </Link>
            <Link
              href="/basvuru"
              className="rounded-full bg-[#0B1324] hover:bg-slate-800 px-4 py-1.5 text-xs font-semibold text-white transition-colors"
            >
              Başvuru Yap
            </Link>
          </div>
        </header>
      </div>

      {/* Hero Section */}
      <section className="relative z-10 max-w-6xl mx-auto px-6 pt-36 pb-16 sm:pt-44 sm:pb-24 text-center">
        <div className="inline-flex items-center gap-2 rounded-full border border-teal-200/80 bg-white/80 backdrop-blur px-4 py-1.5 text-xs font-semibold text-[#0F766E] shadow-sm mb-7">
          <Sparkles className="h-3.5 w-3.5 text-[#C89B3C]" />
          SMMM Ofisleri İçin Yeni Nesil Muhasebe Otomasyonu
        </div>

        <h1 className="mx-auto max-w-4xl text-4xl sm:text-6xl lg:text-[66px] font-bold tracking-[-0.035em] leading-[1.06] text-[#0B1324]">
          Evrakları bırakın
          <br />
          <span className="bg-gradient-to-r from-[#0D9488] via-[#1D4ED8] to-[#C89B3C] bg-clip-text text-transparent">
            Fişleriniz hazır olsun
          </span>
        </h1>

        <p className="mx-auto mt-6 max-w-xl text-base sm:text-lg text-slate-600 leading-relaxed">
          GİB e-Fatura paketlerini, WhatsApp fiş fotoğraflarını ve banka
          ekstrelerini saniyeler içinde yevmiye fişine çevirin — tek tıkla
          Luca&apos;ya aktarın
        </p>

        <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
          <Link
            href="/basvuru"
            className="inline-flex items-center gap-2 rounded-full bg-[#0B1324] hover:bg-slate-800 px-7 py-3.5 text-sm font-semibold text-white shadow-[0_12px_30px_rgba(11,19,36,0.22)] transition-all"
          >
            Üyelik Başvurusu Yap
            <ArrowRight className="h-4 w-4" />
          </Link>
          <Link
            href="/panel"
            className="inline-flex items-center gap-2 rounded-full border border-slate-300 bg-white/90 hover:bg-white px-7 py-3.5 text-sm font-semibold text-[#0B1324] shadow-sm transition-all"
          >
            Üye Girişi
            <ArrowUpRight className="h-4 w-4 text-slate-500" />
          </Link>
        </div>

        {/* Interactive Product Stage — Deep Luminous Indigo/Teal Glass Showcase */}
        <div id="onizleme" className="mt-16 sm:mt-20 mx-auto max-w-5xl">
          <div className="inline-flex flex-wrap justify-center gap-1.5 rounded-full bg-white border border-slate-200/90 shadow-sm p-1.5 mb-6">
            {SHOWCASE_TABS.map((tab) => {
              const active = activeTab === tab.id;
              return (
                <button
                  key={tab.id}
                  type="button"
                  onClick={() => setActiveTab(tab.id)}
                  className={`rounded-full px-5 py-2 text-xs font-semibold transition-all ${
                    active
                      ? "bg-[#0B1324] text-white shadow-sm"
                      : "text-slate-600 hover:text-[#0B1324]"
                  }`}
                >
                  {tab.label}
                </button>
              );
            })}
          </div>

          <div
            className="rounded-[28px] p-1.5 shadow-[0_30px_90px_rgba(15,23,42,0.18)]"
            style={{
              background:
                "linear-gradient(135deg, rgba(13,148,136,0.55) 0%, rgba(30,58,138,0.65) 50%, rgba(200,155,60,0.55) 100%)",
            }}
          >
            <div
              className="rounded-[24px] overflow-hidden text-left text-white relative"
              style={{
                background:
                  "radial-gradient(ellipse 80% 70% at 85% 15%, rgba(13,148,136,0.22), transparent 60%), radial-gradient(ellipse 60% 60% at 10% 90%, rgba(200,155,60,0.18), transparent 60%), linear-gradient(160deg, #101B33 0%, #0C1426 100%)",
              }}
            >
              {/* Window Top Bar */}
              <div className="px-5 py-3.5 border-b border-white/10 bg-white/[0.03] flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <span className="h-2.5 w-2.5 rounded-full bg-rose-400/80" />
                  <span className="h-2.5 w-2.5 rounded-full bg-amber-400/80" />
                  <span className="h-2.5 w-2.5 rounded-full bg-emerald-400/80" />
                </div>
                <div className="rounded-full bg-white/[0.07] px-3.5 py-1 font-mono text-[11px] text-slate-300">
                  merdiban.com.tr/panel
                </div>
                <div className="text-[11px] font-medium text-teal-300">
                  Canlı Önizleme
                </div>
              </div>

              <div className="p-6 sm:p-9 min-h-[300px]">
                {activeTab === "efatura" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-7 items-center">
                    <div className="lg:col-span-5 space-y-3">
                      <span className="inline-block rounded-full bg-teal-400/15 border border-teal-400/30 px-3 py-1 text-[11px] font-semibold text-teal-200">
                        Toplu e-Fatura
                      </span>
                      <h3 className="text-2xl font-bold tracking-tight">
                        GİB ZIP paketini açmadan sürükleyin
                      </h3>
                      <p className="text-sm text-slate-300 leading-relaxed">
                        Onlarca alış ve satış faturası saniyeler içinde kontrol
                        edilir, KDV oranlarına göre ayrılır ve onayınıza hazır
                        hale gelir
                      </p>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#091020]/80 border border-white/10 p-5 space-y-2.5 font-mono text-xs">
                      <div className="flex justify-between text-slate-400 pb-2 border-b border-white/10">
                        <span>Ekim_Faturalari.zip • 76 Fatura</span>
                        <span className="text-emerald-300 font-semibold">
                          Tam Denk ✓
                        </span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>600 • Yurtiçi Satışlar</span>
                        <span className="text-emerald-300">432.792,01 ₺</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>391 • Hesaplanan KDV</span>
                        <span>9.271,33 ₺</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>191 • İndirilecek KDV (%1 / %10 / %20)</span>
                        <span className="text-[#F4D58D]">30.997,33 ₺</span>
                      </div>
                    </div>
                  </div>
                )}

                {activeTab === "ocr" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-7 items-center">
                    <div className="lg:col-span-5 space-y-3">
                      <span className="inline-block rounded-full bg-amber-400/15 border border-amber-400/30 px-3 py-1 text-[11px] font-semibold text-[#F4D58D]">
                        Akıllı Fiş Okuma
                      </span>
                      <h3 className="text-2xl font-bold tracking-tight">
                        WhatsApp fişini atın, KKEG&apos;si otomatik kesilsin
                      </h3>
                      <p className="text-sm text-slate-300 leading-relaxed">
                        Akaryakıt ve binek araç giderlerinde %70/%30 gider-KKEG
                        ayrımı ve 950/951 nazım hesapları elle uğraşmadan
                        oluşur
                      </p>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#091020]/80 border border-white/10 p-5 space-y-2 font-mono text-xs">
                      <div className="flex justify-between text-slate-400 pb-2 border-b border-white/10">
                        <span>OPET Akaryakıt Fişi</span>
                        <span className="text-[#F4D58D]">2.400,00 ₺</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-xl bg-white/[0.04]">
                        <span className="text-teal-300">770 • Gider (%70)</span>
                        <span>1.400,00 B</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-xl bg-white/[0.04]">
                        <span className="text-amber-300">
                          770.99 • KKEG + KDV (%30)
                        </span>
                        <span>720,00 B</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-xl bg-white/[0.04]">
                        <span className="text-teal-300">191.20 • KDV (%70)</span>
                        <span>280,00 B</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-xl bg-white/[0.06] font-semibold">
                        <span>100.01 • Kasa</span>
                        <span>2.400,00 A</span>
                      </div>
                    </div>
                  </div>
                )}

                {activeTab === "banka" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-7 items-center">
                    <div className="lg:col-span-5 space-y-3">
                      <span className="inline-block rounded-full bg-sky-400/15 border border-sky-400/30 px-3 py-1 text-[11px] font-semibold text-sky-200">
                        Banka Ekstreleri
                      </span>
                      <h3 className="text-2xl font-bold tracking-tight">
                        Yüzlerce banka hareketini tek seferde fişleyin
                      </h3>
                      <p className="text-sm text-slate-300 leading-relaxed">
                        Bankadan indirdiğiniz Excel ekstresini olduğu gibi
                        yükleyin — POS tahsilatları, komisyonlar ve havaleler
                        günlük fişlere dönüşsün
                      </p>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#091020]/80 border border-white/10 p-5 space-y-2.5 font-mono text-xs">
                      <div className="flex justify-between text-slate-400 pb-2 border-b border-white/10">
                        <span>Aylık Banka Ekstresi</span>
                        <span className="text-sky-300">583 Hareket → 32 Fiş</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>102 ↔ 108 • POS Tahsilatları</span>
                        <span className="text-emerald-300">+28.842,00 ₺</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>780 • Banka &amp; POS Komisyonu</span>
                        <span className="text-amber-300">-597,68 ₺</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>335 • Personel Maaş Ödemeleri</span>
                        <span>-175.520,20 ₺</span>
                      </div>
                    </div>
                  </div>
                )}

                {activeTab === "bdp" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-7 items-center">
                    <div className="lg:col-span-5 space-y-3">
                      <span className="inline-block rounded-full bg-emerald-400/15 border border-emerald-400/30 px-3 py-1 text-[11px] font-semibold text-emerald-200">
                        Beyanname &amp; Luca
                      </span>
                      <h3 className="text-2xl font-bold tracking-tight">
                        Tek tıkla Luca aktarımı ve KDV-1 XML
                      </h3>
                      <p className="text-sm text-slate-300 leading-relaxed">
                        Onayladığınız fişler hiç mükerrer kayıt olmadan
                        Luca&apos;ya aktarılır, KDV-1 ve KDV-2 beyanname
                        taslağınız anında indirilir
                      </p>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#091020]/80 border border-white/10 p-5 space-y-2.5 font-mono text-xs">
                      <div className="flex justify-between text-slate-400 pb-2 border-b border-white/10">
                        <span>KDV-1 Beyanname Özeti</span>
                        <span className="text-emerald-300">GİB BDP Hazır</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>Toplam Matrah</span>
                        <span>45.000,00 ₺</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>Hesaplanan KDV</span>
                        <span className="text-emerald-300">9.000,00 ₺</span>
                      </div>
                      <div className="flex justify-between py-2 px-3 rounded-xl bg-white/[0.04]">
                        <span>Sonraki Döneme Devreden KDV</span>
                        <span className="text-[#F4D58D]">42.041,76 ₺</span>
                      </div>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Bento Feature Grid — Clean Bright Cards with Soft Color Depth */}
      <section id="ozellikler" className="relative z-10 max-w-6xl mx-auto px-6 py-20">
        <div className="text-center max-w-2xl mx-auto mb-14">
          <p className="text-xs font-bold uppercase tracking-[0.2em] text-[#0D9488]">
            Tek Panelde Her Şey
          </p>
          <h2 className="mt-2.5 text-3xl sm:text-4xl font-bold tracking-tight text-[#0B1324]">
            Ofisinizin günlük iş yükünü saatlerden dakikalara indirin
          </h2>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-6 gap-5">
          <div className="md:col-span-4 rounded-[26px] bg-white border border-slate-200/90 shadow-sm p-8 flex flex-col justify-between">
            <div className="max-w-lg">
              <div className="h-11 w-11 rounded-2xl bg-teal-50 border border-teal-200 flex items-center justify-center mb-5">
                <ShieldCheck className="h-5 w-5 text-[#0D9488]" />
              </div>
              <h3 className="text-2xl font-bold tracking-tight text-[#0B1324]">
                Verileriniz sadece Türkiye&apos;de kalır
              </h3>
              <p className="mt-2.5 text-sm text-slate-600 leading-relaxed">
                Mükellef faturaları, banka ekstreleri ve şifreler yurtdışı
                servislere gönderilmez — her ofis tamamen kendine özel izole
                alanda çalışır
              </p>
            </div>
            <div className="mt-7 flex flex-wrap gap-2.5 text-xs font-semibold">
              <span className="rounded-full bg-slate-100 text-slate-700 px-3.5 py-1.5">
                KVKK Tam Uyumlu
              </span>
              <span className="rounded-full bg-teal-50 text-[#0F766E] px-3.5 py-1.5">
                Ofislere Özel İzolasyon
              </span>
              <span className="rounded-full bg-amber-50 text-amber-800 px-3.5 py-1.5">
                Tam Denetim İzi
              </span>
            </div>
          </div>

          <div
            className="md:col-span-2 rounded-[26px] p-8 text-white flex flex-col justify-between shadow-md"
            style={{
              background:
                "linear-gradient(155deg, #0F1E36 0%, #134E4A 100%)",
            }}
          >
            <div>
              <div className="h-11 w-11 rounded-2xl bg-white/10 flex items-center justify-center mb-5">
                <ScanLine className="h-5 w-5 text-[#F4D58D]" />
              </div>
              <h3 className="text-xl font-bold">Şirket Başı 100 OCR</h3>
              <p className="mt-2 text-xs text-slate-200 leading-relaxed">
                Her mükellef için aylık 100 fiş/fatura okuma kotası — e-Fatura
                ve banka ekstreleri tamamen sınırsız
              </p>
            </div>
            <div className="mt-6 font-mono text-3xl font-bold text-[#F4D58D]">
              100 <span className="text-xs font-normal text-slate-300">/ şirket</span>
            </div>
          </div>

          <div className="md:col-span-3 rounded-[26px] bg-white border border-slate-200/90 shadow-sm p-8">
            <div className="h-11 w-11 rounded-2xl bg-amber-50 border border-amber-200 flex items-center justify-center mb-5">
              <KeyRound className="h-5 w-5 text-[#B4831D]" />
            </div>
            <h3 className="text-xl font-bold text-[#0B1324]">
              Şifreli Kasa &amp; E-Tebligat Takibi
            </h3>
            <p className="mt-2 text-sm text-slate-600 leading-relaxed">
              Mükellef GİB/SGK şifrelerini ve Mali Mühür bitiş tarihlerini
              güvende tutun, e-Tebligat 5 ve 30 günlük sürelerini kaçırmayın
            </p>
          </div>

          <div className="md:col-span-3 rounded-[26px] bg-white border border-slate-200/90 shadow-sm p-8">
            <div className="h-11 w-11 rounded-2xl bg-sky-50 border border-sky-200 flex items-center justify-center mb-5">
              <Receipt className="h-5 w-5 text-sky-600" />
            </div>
            <h3 className="text-xl font-bold text-[#0B1324]">
              Mizan, KDV İade &amp; Vergi Simülatörü
            </h3>
            <p className="mt-2 text-sm text-slate-600 leading-relaxed">
              Negatif kasa/banka uyarıları, KDV İade Excel tabloları, Adat risk
              analizi ve Şahıs vs. Limited karşılaştırması elinizin altında
            </p>
          </div>
        </div>
      </section>

      {/* 3-Step Onboarding Strip */}
      <section className="relative z-10 max-w-6xl mx-auto px-6 py-10">
        <div
          className="rounded-[28px] p-8 sm:p-12 text-white shadow-lg"
          style={{
            background:
              "radial-gradient(ellipse 60% 80% at 90% 20%, rgba(200,155,60,0.22), transparent 60%), linear-gradient(135deg, #0D192E 0%, #162847 100%)",
          }}
        >
          <div className="flex flex-col md:flex-row md:items-end justify-between gap-4 mb-9">
            <div>
              <p className="text-xs font-bold uppercase tracking-[0.2em] text-[#F4D58D]">
                Üyelik Süreci
              </p>
              <h2 className="mt-2 text-2xl sm:text-3xl font-bold tracking-tight">
                3 adımda ofisinizi açın
              </h2>
            </div>
            <Link
              href="/basvuru?takip=1"
              className="text-xs font-semibold text-teal-300 hover:text-white inline-flex items-center gap-1"
            >
              Başvurunuzu takip edin
              <ArrowUpRight className="h-3.5 w-3.5" />
            </Link>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-5">
            <div className="rounded-2xl bg-white/[0.06] border border-white/10 p-6">
              <div className="font-mono text-xs font-bold text-[#F4D58D] mb-2">
                01
              </div>
              <h3 className="text-base font-bold">Online Başvuru</h3>
              <p className="mt-1.5 text-xs text-slate-300 leading-relaxed">
                Paketinizi seçin, ofis bilgilerinizi ve şifrenizi girip takip
                kodunuzu alın
              </p>
            </div>
            <div className="rounded-2xl bg-white/[0.06] border border-white/10 p-6">
              <div className="font-mono text-xs font-bold text-teal-300 mb-2">
                02
              </div>
              <h3 className="text-base font-bold">Onay &amp; Ödeme</h3>
              <p className="mt-1.5 text-xs text-slate-300 leading-relaxed">
                Başvurunuz onaylandığında takip ekranınızda ödeme bilgileriniz
                açılır
              </p>
            </div>
            <div className="rounded-2xl bg-white/[0.06] border border-white/10 p-6">
              <div className="font-mono text-xs font-bold text-white mb-2">
                03
              </div>
              <h3 className="text-base font-bold">Anında Giriş</h3>
              <p className="mt-1.5 text-xs text-slate-300 leading-relaxed">
                Ödeme onaylandığı saniye ofis hesabınız aktif olur ve giriş
                yaparsınız
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Pricing — 6 Clean Light-Studio Cards */}
      <section id="paketler" className="relative z-10 max-w-6xl mx-auto px-6 py-24">
        <div className="text-center max-w-2xl mx-auto">
          <p className="text-xs font-bold uppercase tracking-[0.2em] text-[#0D9488]">
            Paketler
          </p>
          <h2 className="mt-2.5 text-3xl sm:text-5xl font-bold tracking-tight text-[#0B1324]">
            Ofisinize göre esnek paketler
          </h2>
          <p className="mt-3 text-sm text-slate-600">
            e-Fatura, banka ekstresi, mizan ve Luca aktarımı tüm paketlerde
            sınırsız — fotoğraf OCR limiti şirket başı aylık 100 belge
          </p>

          <div className="mt-8 inline-flex rounded-full bg-white border border-slate-200 p-1 shadow-sm">
            <button
              type="button"
              onClick={() => setBillingCycle("monthly")}
              className={`rounded-full px-5 py-2 text-xs font-semibold transition-all ${
                billingCycle === "monthly"
                  ? "bg-[#0B1324] text-white"
                  : "text-slate-600 hover:text-[#0B1324]"
              }`}
            >
              Aylık
            </button>
            <button
              type="button"
              onClick={() => setBillingCycle("annual")}
              className={`rounded-full px-5 py-2 text-xs font-semibold transition-all ${
                billingCycle === "annual"
                  ? "bg-[#0D9488] text-white"
                  : "text-slate-600 hover:text-[#0B1324]"
              }`}
            >
              Yıllık Peşin (2 Ay Hediye)
            </button>
          </div>
        </div>

        <div className="mt-12 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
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
                className={`rounded-[26px] p-7 flex flex-col justify-between transition-all ${
                  isPopular
                    ? "bg-[#0B1324] text-white border-2 border-[#C89B3C] shadow-[0_20px_60px_rgba(11,19,36,0.22)]"
                    : "bg-white text-[#0B1324] border border-slate-200/90 shadow-sm hover:shadow-md"
                }`}
              >
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <h3 className="text-base font-bold">{plan.name}</h3>
                    {isPopular && (
                      <span className="rounded-full bg-[#C89B3C] px-2.5 py-0.5 text-[10px] font-bold text-[#0B1324]">
                        Önerilen
                      </span>
                    )}
                  </div>

                  <div className="mt-5 flex items-baseline gap-1.5">
                    <span className="font-mono text-3xl font-bold tracking-tight">
                      {displayPrice}
                    </span>
                    {!plan.isCustomAgreement && (
                      <span
                        className={`text-xs ${
                          isPopular ? "text-slate-400" : "text-slate-500"
                        }`}
                      >
                        + KDV / {billingCycle === "annual" ? "yıl" : "ay"}
                      </span>
                    )}
                  </div>

                  <div
                    className={`mt-1.5 text-xs ${
                      isPopular ? "text-teal-300" : "text-[#0F766E]"
                    }`}
                  >
                    {plan.perCompanyTry
                      ? `Mükellef başı ~${plan.perCompanyTry} ₺ / ay`
                      : "150+ mükellef için özel anlaşma"}
                  </div>

                  <ul
                    className={`mt-6 space-y-2.5 text-xs border-t pt-5 ${
                      isPopular
                        ? "border-white/10 text-slate-200"
                        : "border-slate-100 text-slate-600"
                    }`}
                  >
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-[#0D9488] shrink-0" />
                      <span>{plan.companiesLabel}</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-[#0D9488] shrink-0" />
                      <span>{plan.ocrLimitLabel}</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-[#0D9488] shrink-0" />
                      <span>Sınırsız e-Fatura &amp; Banka Ekstresi</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-[#0D9488] shrink-0" />
                      <span>Luca Aktarım, KDV-1/2 &amp; Mizan</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-[#0D9488] shrink-0" />
                      <span>Şifreli Kasa, E-Tebligat &amp; KDV İade</span>
                    </li>
                  </ul>
                </div>

                <Link
                  href={`/basvuru?paket=${plan.tier}&donem=${billingCycle}`}
                  className={`mt-7 w-full inline-flex items-center justify-center gap-2 rounded-full px-4 py-2.5 text-xs font-semibold transition-all ${
                    isPopular
                      ? "bg-white hover:bg-slate-100 text-[#0B1324]"
                      : "bg-[#0B1324] hover:bg-slate-800 text-white"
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

      {/* Clean Accordion FAQ */}
      <section className="relative z-10 max-w-3xl mx-auto px-6 py-16">
        <h2 className="text-center text-2xl sm:text-3xl font-bold tracking-tight text-[#0B1324] mb-10">
          Sıkça Sorulan Sorular
        </h2>
        <div className="bg-white rounded-[24px] border border-slate-200/90 shadow-sm divide-y divide-slate-100 px-6">
          {FAQS.map((item, idx) => {
            const isOpen = openFaq === idx;
            return (
              <div key={item.q} className="py-5">
                <button
                  type="button"
                  onClick={() => setOpenFaq(isOpen ? null : idx)}
                  className="w-full flex items-center justify-between gap-4 text-left"
                >
                  <span className="text-sm font-semibold text-[#0B1324]">
                    {item.q}
                  </span>
                  <ChevronDown
                    className={`h-4 w-4 text-slate-400 shrink-0 transition-transform ${
                      isOpen ? "rotate-180 text-[#0B1324]" : ""
                    }`}
                  />
                </button>
                {isOpen && (
                  <p className="mt-2.5 text-xs sm:text-sm text-slate-600 leading-relaxed pr-8">
                    {item.a}
                  </p>
                )}
              </div>
            );
          })}
        </div>
      </section>

      {/* Footer */}
      <footer className="relative z-10 border-t border-slate-200 bg-white py-10 mt-10">
        <div className="max-w-6xl mx-auto px-6 flex flex-col sm:flex-row items-center justify-between gap-4 text-xs text-slate-500">
          <div className="flex items-center gap-2 text-[#0B1324]">
            <Landmark className="h-4 w-4 text-[#C89B3C]" />
            <span className="font-bold">Merdiban</span>
            <span className="text-slate-300">•</span>
            <span>merdiban.com.tr</span>
          </div>
          <div className="flex items-center gap-6 font-medium">
            <Link href="/basvuru" className="hover:text-[#0B1324]">
              Başvuru
            </Link>
            <Link href="/basvuru?takip=1" className="hover:text-[#0B1324]">
              Başvuru Takip
            </Link>
            <Link href="/panel" className="hover:text-[#0B1324]">
              Üye Girişi
            </Link>
          </div>
          <div>%100 Türkiye İçi • KVKK Uyumlu</div>
        </div>
      </footer>
    </div>
  );
}
