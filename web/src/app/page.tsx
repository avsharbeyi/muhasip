"use client";

import React, { useState } from "react";
import Link from "next/link";
import {
  ArrowRight,
  ArrowUpRight,
  Check,
  ChevronDown,
  Cpu,
  FileCode2,
  FileSpreadsheet,
  KeyRound,
  Landmark,
  Lock,
  ScanLine,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { MERDIBAN_PLANS } from "@/lib/api";

type ShowcaseTab = "efatura" | "ocr" | "banka" | "bdp";

const SHOWCASE_TABS: {
  id: ShowcaseTab;
  label: string;
  badge: string;
}[] = [
  { id: "efatura", label: "e-Fatura ZIP", badge: "0,00 ₺ Sapma" },
  { id: "ocr", label: "Vision OCR", badge: "4 sn • Yerel GPU" },
  { id: "banka", label: "Banka Ekstresi", badge: "583 Hareket" },
  { id: "bdp", label: "GİB BDP XML", badge: "KDV-1 & KDV-2" },
];

const FAQS = [
  {
    q: "Merdiban ismi nereden geliyor?",
    a: "Merdiban (Merdiven Usulü), Osmanlı Devleti'nin 500 yılı aşkın süre kullandığı sistematik devlet muhasebesi metodudur. Bu köklü disiplini modern Rust mühendisliği ve yerel yapay zekâ ile birleştiriyoruz.",
  },
  {
    q: "Verilerimiz yurtdışı yapay zekâ bulutlarına gidiyor mu?",
    a: "Hayır. Merdiban hiçbir üçüncü parti bulut AI API'si kullanmaz. Deterministik XML/Banka motoru ve Vision OCR yapay zekâsı %100 Türkiye içi yerel altyapıda çalışır; KVKK'ya tam uyumludur.",
  },
  {
    q: "e-Fatura XML ve Banka ekstreleri OCR kotasından düşer mi?",
    a: "Hayır. e-Fatura XML/ZIP, Banka Ekstresi, Mizan, Luca Aktarım ve GİB BDP XML üretimi tüm paketlerde sınırsızdır. Şirket başı aylık 100 adetlik OCR kotası yalnızca fotoğraf/PDF fiş ve faturalar içindir (+%15 esnek aşım tamponu).",
  },
  {
    q: "Başvuru, onay ve ödeme süreci nasıl işliyor?",
    a: "Paket seçip online başvurunuzu gönderirsiniz. Onay sonrası takip kodunuzla ödeme referansınız açılır. Ödeme doğrulandığı anda ofisinize özel izole veritabanı aktif olur ve belirlediğiniz şifreyle hemen giriş yaparsınız.",
  },
];

export default function MerdibanLandingPage() {
  const [activeTab, setActiveTab] = useState<ShowcaseTab>("efatura");
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">(
    "monthly"
  );
  const [openFaq, setOpenFaq] = useState<number | null>(0);

  return (
    <div className="min-h-screen bg-[#050608] text-[#F5F7FA] selection:bg-white selection:text-[#050608]">
      {/* Subtle Ambient Top Spotlight */}
      <div
        className="pointer-events-none fixed inset-x-0 top-0 h-[560px] opacity-60"
        style={{
          background:
            "radial-gradient(ellipse 65% 45% at 50% -5%, rgba(200,155,60,0.16), rgba(13,148,136,0.08) 45%, transparent 75%)",
        }}
      />

      {/* Umbrel-Style Floating Frosted-Glass Pill Navbar */}
      <div className="fixed inset-x-0 top-4 z-50 px-4 flex justify-center">
        <header className="w-full max-w-4xl rounded-full bg-[#0C0F16]/75 backdrop-blur-xl border border-white/[0.09] shadow-[0_12px_40px_rgba(0,0,0,0.55)] px-3 sm:px-5 h-14 flex items-center justify-between gap-4">
          <Link href="/" className="flex items-center gap-2.5 pl-1">
            <div className="h-8 w-8 rounded-full bg-gradient-to-b from-[#E6C77E] to-[#A67C24] flex items-center justify-center shadow-inner">
              <Landmark className="h-4 w-4 text-[#050608]" />
            </div>
            <span className="text-sm font-semibold tracking-tight text-white">
              Merdiban
            </span>
          </Link>

          <nav className="hidden md:flex items-center gap-6 text-xs font-medium text-zinc-400">
            <a href="#platform" className="hover:text-white transition-colors">
              Platform
            </a>
            <a href="#bento" className="hover:text-white transition-colors">
              Özellikler
            </a>
            <a href="#paketler" className="hover:text-white transition-colors">
              Paketler
            </a>
            <Link
              href="/basvuru?takip=1"
              className="hover:text-white transition-colors"
            >
              Başvuru Takip
            </Link>
          </nav>

          <div className="flex items-center gap-2">
            <Link
              href="/panel"
              className="rounded-full px-3.5 py-1.5 text-xs font-medium text-zinc-300 hover:text-white hover:bg-white/[0.08] transition-colors"
            >
              Üye Girişi
            </Link>
            <Link
              href="/basvuru"
              className="rounded-full bg-white hover:bg-zinc-200 px-4 py-1.5 text-xs font-semibold text-[#050608] transition-colors"
            >
              Başvuru Yap
            </Link>
          </div>
        </header>
      </div>

      {/* Hero Section — Centered Massive Typography */}
      <section
        id="platform"
        className="relative z-10 max-w-6xl mx-auto px-6 pt-36 pb-20 sm:pt-44 sm:pb-28 text-center"
      >
        <div className="inline-flex items-center gap-2 rounded-full border border-white/[0.1] bg-white/[0.04] backdrop-blur px-3.5 py-1.5 text-[11px] font-medium text-zinc-300 mb-8">
          <span className="h-1.5 w-1.5 rounded-full bg-emerald-400 animate-pulse" />
          500 Yıllık Merdiban Geleneği • merdiban.com.tr
        </div>

        <h1 className="mx-auto max-w-4xl text-4xl sm:text-6xl lg:text-[68px] font-semibold tracking-[-0.04em] leading-[1.04] bg-gradient-to-b from-white via-white to-zinc-400 bg-clip-text text-transparent">
          Verileriniz sizin.
          <br />
          Muhasebeniz otonom.
        </h1>

        <p className="mx-auto mt-6 max-w-2xl text-base sm:text-lg text-zinc-400 leading-relaxed font-normal">
          SMMM ofisleri için sıfır halüsinasyonlu Rust TDHP motoru ve yerel GPU
          Vision OCR. GİB e-Fatura ZIP&apos;lerini, fiş fotoğraflarını ve banka
          ekstrelerini saniyeler içinde onaylı yevmiye fişine dönüştürün.
        </p>

        <div className="mt-9 flex flex-wrap items-center justify-center gap-3">
          <Link
            href="/basvuru"
            className="inline-flex items-center gap-2 rounded-full bg-white hover:bg-zinc-200 px-7 py-3.5 text-sm font-semibold text-[#050608] shadow-[0_0_40px_rgba(255,255,255,0.18)] transition-all"
          >
            Üyelik Başvurusu Yap
            <ArrowRight className="h-4 w-4" />
          </Link>
          <Link
            href="/panel"
            className="inline-flex items-center gap-2 rounded-full border border-white/[0.14] bg-white/[0.04] hover:bg-white/[0.09] px-7 py-3.5 text-sm font-medium text-white backdrop-blur transition-all"
          >
            Üye Girişi
            <ArrowUpRight className="h-4 w-4 text-zinc-400" />
          </Link>
        </div>

        {/* Cinematic Framed Software Stage (UmbrelOS-Inspired Interactive Window) */}
        <div className="mt-16 sm:mt-20 mx-auto max-w-5xl">
          {/* Pill Switcher Above Stage */}
          <div className="inline-flex flex-wrap justify-center gap-1.5 rounded-full bg-white/[0.04] border border-white/[0.08] p-1.5 mb-6">
            {SHOWCASE_TABS.map((tab) => {
              const active = activeTab === tab.id;
              return (
                <button
                  key={tab.id}
                  type="button"
                  onClick={() => setActiveTab(tab.id)}
                  className={`rounded-full px-4 py-1.5 text-xs font-medium transition-all flex items-center gap-2 ${
                    active
                      ? "bg-white text-[#050608] shadow-sm"
                      : "text-zinc-400 hover:text-white"
                  }`}
                >
                  <span>{tab.label}</span>
                  <span
                    className={`text-[10px] font-mono px-1.5 py-0.5 rounded-full ${
                      active
                        ? "bg-[#050608]/10 text-[#050608]"
                        : "bg-white/[0.06] text-zinc-400"
                    }`}
                  >
                    {tab.badge}
                  </span>
                </button>
              );
            })}
          </div>

          {/* macOS-Style Glassmorphic Stage Frame */}
          <div className="relative rounded-[28px] p-[1px] bg-gradient-to-b from-white/[0.22] via-white/[0.06] to-transparent shadow-[0_32px_100px_rgba(0,0,0,0.85)]">
            <div className="rounded-[27px] bg-[#0B0E14] overflow-hidden text-left">
              {/* Window Chrome */}
              <div className="px-5 py-3.5 border-b border-white/[0.07] bg-white/[0.02] flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <span className="h-2.5 w-2.5 rounded-full bg-zinc-700" />
                  <span className="h-2.5 w-2.5 rounded-full bg-zinc-700" />
                  <span className="h-2.5 w-2.5 rounded-full bg-zinc-700" />
                </div>
                <div className="rounded-full bg-white/[0.05] border border-white/[0.06] px-3.5 py-1 font-mono text-[11px] text-zinc-400 flex items-center gap-1.5">
                  <Lock className="h-3 w-3 text-emerald-400" />
                  merdiban.com.tr/panel
                </div>
                <div className="text-[11px] font-mono text-emerald-400">
                  ● CANLI MOTOR
                </div>
              </div>

              {/* Dynamic Stage Content */}
              <div className="p-6 sm:p-8 min-h-[340px]">
                {activeTab === "efatura" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-center">
                    <div className="lg:col-span-5 space-y-4">
                      <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/10 border border-emerald-500/20 px-2.5 py-0.5 text-[11px] font-medium text-emerald-300">
                        <FileCode2 className="h-3 w-3" />
                        Katman 1 • Deterministik Rust Motoru
                      </span>
                      <h3 className="text-xl sm:text-2xl font-semibold tracking-tight text-white">
                        GİB ZIP paketini açmadan bırakın. 76 fatura 3 saniyede
                        fişlensin.
                      </h3>
                      <p className="text-xs sm:text-sm text-zinc-400 leading-relaxed">
                        İç içe gelen <code>secili_faturalar.zip</code>{" "}
                        arşivlerini otomatik açar, VKN/TCKN doğrulaması yapar,
                        %1/%10/%20 KDV ve tevkifatı kuruşu kuruşuna TDHP
                        hesaplarına dağıtır.
                      </p>
                      <div className="grid grid-cols-2 gap-3 pt-1">
                        <div className="rounded-2xl bg-white/[0.03] border border-white/[0.07] p-3">
                          <div className="font-mono text-lg font-semibold text-white">
                            76 / 76
                          </div>
                          <div className="text-[11px] text-zinc-500">
                            Gerçek GİB XML başarısı
                          </div>
                        </div>
                        <div className="rounded-2xl bg-white/[0.03] border border-white/[0.07] p-3">
                          <div className="font-mono text-lg font-semibold text-emerald-400">
                            0,00 ₺
                          </div>
                          <div className="text-[11px] text-zinc-500">
                            Matrah sapması
                          </div>
                        </div>
                      </div>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#07090E] border border-white/[0.08] p-5 space-y-3 font-mono text-xs">
                      <div className="flex items-center justify-between text-zinc-400 pb-2 border-b border-white/[0.06]">
                        <span>secili_faturalar.zip → 76 UBL-TR XML</span>
                        <span className="text-emerald-400">DENK ✓</span>
                      </div>
                      <div className="space-y-2 text-[11px]">
                        <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.03]">
                          <span className="text-zinc-300">
                            120.01 • Alıcılar (Satış e-Faturaları)
                          </span>
                          <span className="text-white">442.063,34 B</span>
                        </div>
                        <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.02]">
                          <span className="text-emerald-300">
                            600 • Yurtiçi Satışlar (%1 + %20)
                          </span>
                          <span className="text-emerald-300">432.792,01 A</span>
                        </div>
                        <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.02]">
                          <span className="text-zinc-400">
                            391.01 / 391.20 • Hesaplanan KDV
                          </span>
                          <span className="text-zinc-200">9.271,33 A</span>
                        </div>
                        <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.03]">
                          <span className="text-[#E6C77E]">
                            191.01 / 191.10 / 191.20 • İnd. KDV (69 Alış)
                          </span>
                          <span className="text-[#E6C77E]">30.997,33 B</span>
                        </div>
                      </div>
                    </div>
                  </div>
                )}

                {activeTab === "ocr" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-center">
                    <div className="lg:col-span-5 space-y-4">
                      <span className="inline-flex items-center gap-1.5 rounded-full bg-[#C89B3C]/15 border border-[#C89B3C]/30 px-2.5 py-0.5 text-[11px] font-medium text-[#F4D58D]">
                        <ScanLine className="h-3 w-3" />
                        Yerel GPU Vision OCR • KVKK %100
                      </span>
                      <h3 className="text-xl sm:text-2xl font-semibold tracking-tight text-white">
                        WhatsApp fiş fotoğrafı yükleyin. %70/%30 KKEG otomatik
                        kesilsin.
                      </h3>
                      <p className="text-xs sm:text-sm text-zinc-400 leading-relaxed">
                        Binek araç akaryakıt ve bakım fişlerinde GVK md. 40/5
                        uyarınca matrah ve KDV&apos;yi %70 gider, %30 KKEG
                        olarak ayırır; 950.01 / 951.01 nazım hesaplarını anında
                        oluşturur.
                      </p>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#07090E] border border-white/[0.08] p-5 space-y-2 font-mono text-[11px]">
                      <div className="flex items-center justify-between text-zinc-400 pb-2 border-b border-white/[0.06]">
                        <span>OPET PETROLCÜLÜK A.Ş. • ÖKC Fiş #0100</span>
                        <span className="text-[#F4D58D]">2.400,00 ₺</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.03]">
                        <span className="text-emerald-300">
                          770 • Akaryakıt Gideri (%70)
                        </span>
                        <span>1.400,00 B</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.02]">
                        <span className="text-amber-300">
                          770.99 • KKEG Gider + KDV (%30)
                        </span>
                        <span>720,00 B</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.02]">
                        <span className="text-emerald-300">
                          191.20 • İndirilecek KDV (%70)
                        </span>
                        <span>280,00 B</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.02] text-zinc-400">
                        <span>950.01 / 951.01 • KKEG Nazım</span>
                        <span>720,00 B / A</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.04] text-white font-semibold">
                        <span>100.01 • Merkez Kasa</span>
                        <span>2.400,00 A</span>
                      </div>
                    </div>
                  </div>
                )}

                {activeTab === "banka" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-center">
                    <div className="lg:col-span-5 space-y-4">
                      <span className="inline-flex items-center gap-1.5 rounded-full bg-sky-500/10 border border-sky-500/20 px-2.5 py-0.5 text-[11px] font-medium text-sky-300">
                        <FileSpreadsheet className="h-3 w-3" />
                        Akıllı Türk Banka Antet Tarayıcı
                      </span>
                      <h3 className="text-xl sm:text-2xl font-semibold tracking-tight text-white">
                        Ham banka Excel&apos;ini atın. 583 hareket 32 günlük
                        fişe dönüşsün.
                      </h3>
                      <p className="text-xs sm:text-sm text-zinc-400 leading-relaxed">
                        VakıfBank, Garanti, İş Bankası, Ziraat vb. üst bilgi
                        satırlı ekstrelerden işlem tablosunu otomatik algılar;
                        POS batch, komisyon, EFT/FAST ve vergi ödemelerini
                        ayrıştırır.
                      </p>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#07090E] border border-white/[0.08] p-5 space-y-2.5 font-mono text-[11px]">
                      <div className="flex justify-between text-zinc-400 pb-2 border-b border-white/[0.06]">
                        <span>HesapEkstresi_Ekim.xlsx</span>
                        <span className="text-sky-300">
                          583 Hareket → 32 Fiş
                        </span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.03]">
                        <span>102.01 ↔ 108.01 • POS Batch Tahsilatı</span>
                        <span className="text-emerald-400">+28.842,00 ₺</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.02]">
                        <span>780.01 • POS &amp; EFT Komisyon Gideri</span>
                        <span className="text-amber-300">-597,68 ₺</span>
                      </div>
                      <div className="flex justify-between py-1.5 px-3 rounded-lg bg-white/[0.02]">
                        <span>335.01 • Aylık Bordro FAST Ödemeleri</span>
                        <span className="text-zinc-300">-175.520,20 ₺</span>
                      </div>
                    </div>
                  </div>
                )}

                {activeTab === "bdp" && (
                  <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-center">
                    <div className="lg:col-span-5 space-y-4">
                      <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/10 border border-emerald-500/20 px-2.5 py-0.5 text-[11px] font-medium text-emerald-300">
                        <ShieldCheck className="h-3 w-3" />
                        GİB BDP &amp; Luca Delta Hazır
                      </span>
                      <h3 className="text-xl sm:text-2xl font-semibold tracking-tight text-white">
                        Onayladığınız fişlerden tek tıkla KDV-1 XML ve Luca
                        Excel üretin.
                      </h3>
                      <p className="text-xs sm:text-sm text-zinc-400 leading-relaxed">
                        7491 sayılı Kanun ödeme şartlı KDV-2 tevkifat ayrımı,
                        önceki dönemden devreden KDV ve yalnızca henüz
                        aktarılmamış fişleri çıkaran delta-only Luca ihracı.
                      </p>
                    </div>

                    <div className="lg:col-span-7 rounded-2xl bg-[#07090E] border border-white/[0.08] p-5 font-mono text-[11px] text-zinc-300 space-y-1.5">
                      <div className="text-zinc-500">
                        &lt;beyanname kodVer=&quot;KDV1_35&quot;&gt;
                      </div>
                      <div className="pl-4">
                        &lt;toplamMatrah&gt;
                        <span className="text-white font-semibold">
                          45000.00
                        </span>
                        &lt;/toplamMatrah&gt;
                      </div>
                      <div className="pl-4">
                        &lt;hesaplananKdv&gt;
                        <span className="text-emerald-400 font-semibold">
                          9000.00
                        </span>
                        &lt;/hesaplananKdv&gt;
                      </div>
                      <div className="pl-4">
                        &lt;oncekiDonemdenDevredenKdv&gt;
                        <span className="text-[#F4D58D]">50966.76</span>
                        &lt;/oncekiDonemdenDevredenKdv&gt;
                      </div>
                      <div className="pl-4">
                        &lt;sonrakiDonemeDevredenKdv&gt;
                        <span className="text-sky-300">42041.76</span>
                        &lt;/sonrakiDonemeDevredenKdv&gt;
                      </div>
                      <div className="text-zinc-500">&lt;/beyanname&gt;</div>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Apple / Umbrel Bento Grid */}
      <section id="bento" className="relative z-10 max-w-6xl mx-auto px-6 py-24">
        <div className="text-center max-w-2xl mx-auto mb-16">
          <p className="text-xs font-semibold uppercase tracking-[0.2em] text-[#E6C77E]">
            Bütünleşik Mimari
          </p>
          <h2 className="mt-3 text-3xl sm:text-5xl font-semibold tracking-[-0.03em] text-white">
            Ofisinizin tüm mali iş akışı, tek kusursuz yüzeyde.
          </h2>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-6 gap-5">
          {/* Large Bento 1 */}
          <div className="md:col-span-4 rounded-[28px] bg-[#0B0E14] border border-white/[0.08] p-8 flex flex-col justify-between overflow-hidden relative">
            <div className="max-w-md">
              <div className="h-10 w-10 rounded-2xl bg-white/[0.06] border border-white/[0.08] flex items-center justify-center mb-5">
                <Cpu className="h-5 w-5 text-[#E6C77E]" />
              </div>
              <h3 className="text-2xl font-semibold tracking-tight text-white">
                Sıfır Yurtdışı Bulut. %100 Yerel Yapay Zekâ.
              </h3>
              <p className="mt-3 text-sm text-zinc-400 leading-relaxed">
                Mükellef faturalarınız, banka ekstreleriniz ve kimlik
                bilgileriniz hiçbir dış AI servisine gönderilmez. Her ofis kendi
                izole veritabanı katmanında (PostgreSQL RLS) çalışır.
              </p>
            </div>
            <div className="mt-8 grid grid-cols-3 gap-3 font-mono text-xs">
              <div className="rounded-2xl bg-white/[0.03] border border-white/[0.06] p-3.5">
                <div className="text-emerald-400 font-semibold">AES-256-GCM</div>
                <div className="text-[11px] text-zinc-500 mt-0.5">
                  Şifreli Portal Kasası
                </div>
              </div>
              <div className="rounded-2xl bg-white/[0.03] border border-white/[0.06] p-3.5">
                <div className="text-[#F4D58D] font-semibold">Argon2id</div>
                <div className="text-[11px] text-zinc-500 mt-0.5">
                  Yetki &amp; Şifre Koruması
                </div>
              </div>
              <div className="rounded-2xl bg-white/[0.03] border border-white/[0.06] p-3.5">
                <div className="text-white font-semibold">KVKK %100</div>
                <div className="text-[11px] text-zinc-500 mt-0.5">
                  Türkiye İçi Altyapı
                </div>
              </div>
            </div>
          </div>

          {/* Small Bento 2 */}
          <div className="md:col-span-2 rounded-[28px] bg-gradient-to-b from-[#131926] to-[#0B0E14] border border-white/[0.08] p-8 flex flex-col justify-between">
            <div>
              <div className="h-10 w-10 rounded-2xl bg-emerald-500/15 border border-emerald-500/20 flex items-center justify-center mb-5">
                <Sparkles className="h-5 w-5 text-emerald-300" />
              </div>
              <h3 className="text-xl font-semibold tracking-tight text-white">
                Şirket Başı 100 OCR
              </h3>
              <p className="mt-2.5 text-sm text-zinc-400 leading-relaxed">
                Her mükellef için aylık 100 fotoğraf/PDF fiş okuma kotası + %15
                esnek aşım tamponu. XML ve banka ekstreleri tamamen sınırsız.
              </p>
            </div>
            <div className="mt-6 font-mono text-3xl font-semibold text-emerald-300">
              100<span className="text-sm text-zinc-500 font-normal"> / şkt</span>
            </div>
          </div>

          {/* Small Bento 3 */}
          <div className="md:col-span-3 rounded-[28px] bg-[#0B0E14] border border-white/[0.08] p-8">
            <div className="h-10 w-10 rounded-2xl bg-white/[0.06] border border-white/[0.08] flex items-center justify-center mb-5">
              <KeyRound className="h-5 w-5 text-sky-300" />
            </div>
            <h3 className="text-xl font-semibold tracking-tight text-white">
              Mali Mühür &amp; E-Tebligat Takibi
            </h3>
            <p className="mt-2.5 text-sm text-zinc-400 leading-relaxed">
              VUK md. 107/A uyarınca 5 günlük tebliğ sayılma ve 30 günlük itiraz
              sürelerini kaçırmayın; GİB/SGK şifrelerini denetim izli kasada
              saklayın.
            </p>
          </div>

          {/* Small Bento 4 */}
          <div className="md:col-span-3 rounded-[28px] bg-[#0B0E14] border border-white/[0.08] p-8">
            <div className="h-10 w-10 rounded-2xl bg-white/[0.06] border border-white/[0.08] flex items-center justify-center mb-5">
              <ShieldCheck className="h-5 w-5 text-[#E6C77E]" />
            </div>
            <h3 className="text-xl font-semibold tracking-tight text-white">
              Mizan, KDV İade, FGK &amp; Asgari KV
            </h3>
            <p className="mt-2.5 text-sm text-zinc-400 leading-relaxed">
              Negatif kasa/banka uyarıları, 100/131 Adat risk raporu, İndirilecek
              &amp; Yüklenilen KDV İade Excel tabloları ve Şahıs vs. Ltd.
              simülatörü tek panelde.
            </p>
          </div>
        </div>
      </section>

      {/* 3-Step Onboarding Strip */}
      <section className="relative z-10 max-w-6xl mx-auto px-6 py-16">
        <div className="rounded-[28px] bg-[#0B0E14] border border-white/[0.08] p-8 sm:p-12">
          <div className="flex flex-col md:flex-row md:items-end justify-between gap-4 mb-10">
            <div>
              <p className="text-xs font-semibold uppercase tracking-[0.2em] text-emerald-400">
                Üyelik Süreci
              </p>
              <h2 className="mt-2 text-2xl sm:text-3xl font-semibold tracking-tight text-white">
                Onaylı ofis üyeliği, 3 net adımda.
              </h2>
            </div>
            <Link
              href="/basvuru?takip=1"
              className="text-xs font-medium text-zinc-400 hover:text-white inline-flex items-center gap-1"
            >
              Mevcut başvurunuzu takip edin
              <ArrowUpRight className="h-3.5 w-3.5" />
            </Link>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
            <div className="rounded-2xl bg-white/[0.025] border border-white/[0.06] p-6">
              <div className="font-mono text-xs text-[#E6C77E] mb-3">01</div>
              <h3 className="text-base font-semibold text-white">
                Online Başvuru
              </h3>
              <p className="mt-2 text-xs text-zinc-400 leading-relaxed">
                Paketinizi seçin, ofis bilgilerinizi ve panel şifrenizi girin.
                Anında takip kodunuzu alın.
              </p>
            </div>
            <div className="rounded-2xl bg-white/[0.025] border border-white/[0.06] p-6">
              <div className="font-mono text-xs text-emerald-400 mb-3">02</div>
              <h3 className="text-base font-semibold text-white">
                Onay &amp; Ödeme
              </h3>
              <p className="mt-2 text-xs text-zinc-400 leading-relaxed">
                Başvurunuz onaylandığında takip ekranınızda ödeme referansınız
                ve IBAN bilgisi görünür.
              </p>
            </div>
            <div className="rounded-2xl bg-white/[0.025] border border-white/[0.06] p-6">
              <div className="font-mono text-xs text-white mb-3">03</div>
              <h3 className="text-base font-semibold text-white">
                Anında Aktivasyon
              </h3>
              <p className="mt-2 text-xs text-zinc-400 leading-relaxed">
                Ödeme doğrulandığı saniye ofis hesabınız açılır; belirlediğiniz
                şifreyle hemen giriş yaparsınız.
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Pricing — 6 Clean Minimalist Cards */}
      <section
        id="paketler"
        className="relative z-10 max-w-6xl mx-auto px-6 py-24"
      >
        <div className="text-center max-w-2xl mx-auto">
          <p className="text-xs font-semibold uppercase tracking-[0.2em] text-[#E6C77E]">
            Paketler &amp; Fiyatlandırma
          </p>
          <h2 className="mt-3 text-3xl sm:text-5xl font-semibold tracking-[-0.03em] text-white">
            Sade, ölçeklenen ofis paketleri.
          </h2>
          <p className="mt-4 text-sm text-zinc-400">
            e-Fatura XML/ZIP, Banka Ekstresi, Mizan ve GİB BDP XML tüm
            paketlerde sınırsızdır. Fotoğraf/PDF OCR limiti şirket başı aylık
            100 belgedir.
          </p>

          <div className="mt-8 inline-flex rounded-full bg-white/[0.05] border border-white/[0.09] p-1">
            <button
              type="button"
              onClick={() => setBillingCycle("monthly")}
              className={`rounded-full px-5 py-2 text-xs font-semibold transition-all ${
                billingCycle === "monthly"
                  ? "bg-white text-[#050608]"
                  : "text-zinc-400 hover:text-white"
              }`}
            >
              Aylık
            </button>
            <button
              type="button"
              onClick={() => setBillingCycle("annual")}
              className={`rounded-full px-5 py-2 text-xs font-semibold transition-all ${
                billingCycle === "annual"
                  ? "bg-white text-[#050608]"
                  : "text-zinc-400 hover:text-white"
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
                    ? "bg-gradient-to-b from-[#151C2C] to-[#0B0E14] border border-[#E6C77E]/60 shadow-[0_20px_70px_rgba(200,155,60,0.12)]"
                    : "bg-[#0B0E14] border border-white/[0.08] hover:border-white/[0.16]"
                }`}
              >
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <h3 className="text-base font-semibold text-white">
                      {plan.name}
                    </h3>
                    {isPopular && (
                      <span className="rounded-full bg-[#E6C77E]/15 border border-[#E6C77E]/40 px-2.5 py-0.5 text-[10px] font-semibold text-[#F4D58D]">
                        Önerilen
                      </span>
                    )}
                  </div>

                  <div className="mt-5 flex items-baseline gap-1.5">
                    <span className="font-mono text-3xl font-semibold tracking-tight text-white">
                      {displayPrice}
                    </span>
                    {!plan.isCustomAgreement && (
                      <span className="text-xs text-zinc-500">
                        + KDV / {billingCycle === "annual" ? "yıl" : "ay"}
                      </span>
                    )}
                  </div>

                  <div className="mt-1.5 text-xs text-zinc-400">
                    {plan.perCompanyTry
                      ? `Mükellef başı ~${plan.perCompanyTry} ₺ / ay`
                      : "150+ mükellef için özel anlaşma"}
                  </div>

                  <ul className="mt-6 space-y-2.5 text-xs text-zinc-300 border-t border-white/[0.06] pt-5">
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                      <span>{plan.companiesLabel}</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                      <span>{plan.ocrLimitLabel}</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                      <span>Sınırsız e-Fatura ZIP &amp; Banka Ekstresi</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                      <span>Luca Aktarım, GİB BDP XML &amp; Mizan</span>
                    </li>
                    <li className="flex items-center gap-2.5">
                      <Check className="h-3.5 w-3.5 text-emerald-400 shrink-0" />
                      <span>Şifreli Kasa, E-Tebligat &amp; KDV İade</span>
                    </li>
                  </ul>
                </div>

                <Link
                  href={`/basvuru?paket=${plan.tier}&donem=${billingCycle}`}
                  className={`mt-7 w-full inline-flex items-center justify-center gap-2 rounded-full px-4 py-2.5 text-xs font-semibold transition-all ${
                    isPopular
                      ? "bg-white hover:bg-zinc-200 text-[#050608]"
                      : "bg-white/[0.08] hover:bg-white/[0.14] text-white"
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

      {/* Minimalist Accordion FAQ */}
      <section className="relative z-10 max-w-3xl mx-auto px-6 py-20">
        <h2 className="text-center text-2xl sm:text-3xl font-semibold tracking-tight text-white mb-10">
          Sıkça Sorulan Sorular
        </h2>
        <div className="divide-y divide-white/[0.08] border-y border-white/[0.08]">
          {FAQS.map((item, idx) => {
            const isOpen = openFaq === idx;
            return (
              <div key={item.q} className="py-5">
                <button
                  type="button"
                  onClick={() => setOpenFaq(isOpen ? null : idx)}
                  className="w-full flex items-center justify-between gap-4 text-left"
                >
                  <span className="text-sm font-medium text-white">
                    {item.q}
                  </span>
                  <ChevronDown
                    className={`h-4 w-4 text-zinc-400 shrink-0 transition-transform ${
                      isOpen ? "rotate-180 text-white" : ""
                    }`}
                  />
                </button>
                {isOpen && (
                  <p className="mt-3 text-xs sm:text-sm text-zinc-400 leading-relaxed pr-8">
                    {item.a}
                  </p>
                )}
              </div>
            );
          })}
        </div>
      </section>

      {/* Bottom CTA */}
      <section className="relative z-10 max-w-4xl mx-auto px-6 py-20 text-center">
        <h2 className="text-3xl sm:text-5xl font-semibold tracking-[-0.03em] text-white">
          Ofisinizi geleceğe taşımaya hazır mısınız?
        </h2>
        <p className="mt-4 text-sm text-zinc-400">
          500 yıllık Merdiban disipliniyle hatasız, hızlı ve KVKK uyumlu
          muhasebe otomasyonu.
        </p>
        <div className="mt-8 flex flex-wrap justify-center gap-3">
          <Link
            href="/basvuru"
            className="inline-flex items-center gap-2 rounded-full bg-white hover:bg-zinc-200 px-7 py-3.5 text-sm font-semibold text-[#050608] transition-colors"
          >
            Üyelik Başvurusu Yap
            <ArrowRight className="h-4 w-4" />
          </Link>
          <Link
            href="/panel"
            className="inline-flex items-center gap-2 rounded-full border border-white/[0.14] bg-white/[0.04] hover:bg-white/[0.09] px-7 py-3.5 text-sm font-medium text-white transition-colors"
          >
            Üye Girişi
          </Link>
        </div>
      </section>

      {/* Ultra-Clean Footer */}
      <footer className="relative z-10 border-t border-white/[0.07] py-10">
        <div className="max-w-6xl mx-auto px-6 flex flex-col sm:flex-row items-center justify-between gap-4 text-xs text-zinc-500">
          <div className="flex items-center gap-2 text-zinc-300">
            <Landmark className="h-4 w-4 text-[#E6C77E]" />
            <span className="font-semibold">Merdiban</span>
            <span className="text-zinc-600">•</span>
            <span>merdiban.com.tr</span>
          </div>
          <div className="flex items-center gap-6">
            <Link href="/basvuru" className="hover:text-white transition-colors">
              Başvuru
            </Link>
            <Link
              href="/basvuru?takip=1"
              className="hover:text-white transition-colors"
            >
              Başvuru Takip
            </Link>
            <Link href="/panel" className="hover:text-white transition-colors">
              Üye Girişi
            </Link>
          </div>
          <div>%100 Türkiye İçi • KVKK Uyumlu</div>
        </div>
      </footer>
    </div>
  );
}
