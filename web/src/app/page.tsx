"use client";

import React, { useState } from "react";
import Link from "next/link";
import {
  ArrowRight,
  Building2,
  Calculator,
  Check,
  CheckCircle2,
  CreditCard,
  FileCode2,
  FileSpreadsheet,
  KeyRound,
  Landmark,
  ScanLine,
  ShieldCheck,
  Sparkles,
  TrendingUp,
} from "lucide-react";
import { MERDIBAN_PLANS } from "@/lib/api";

const FEATURES = [
  {
    icon: FileCode2,
    title: "GİB e-Fatura ZIP → Anında Denk Fiş",
    desc: "GİB'den indirdiğiniz iç içe seçili faturalar ZIP paketlerini hiç açmadan yükleyin. UBL-TR XML verileri sıfır halüsinasyonla, kuruşu kuruşuna denk TDHP yevmiye fişine dönüşür.",
  },
  {
    icon: ScanLine,
    title: "Yerel Yapay Zekâ Vision OCR",
    desc: "WhatsApp'tan gelen ÖKC fiş fotoğrafları ve PDF faturalar yurtdışı buluta çıkmadan yerel GPU OCR motoruyla okunur; binek araç %70/%30 KKEG ve 950/951 nazım hesapları otomatik kesilir.",
  },
  {
    icon: Building2,
    title: "Türk Banka Ekstreleri & Günlük Fiş",
    desc: "Üst bilgi satırlı gerçek banka Excel (.xlsx/.xls), CSV ve MT940 ekstrelerini tek tıkla okuyun; 500+ hareketi anında günlük 102/108/120/320/780 TDHP fişlerine çevirin.",
  },
  {
    icon: FileSpreadsheet,
    title: "Luca Delta Aktarım & GİB BDP XML",
    desc: "Yalnızca onayladığınız yeni fişleri Luca .xlsx/.csv formatında aktarın. Bilanço, İşletme ve Serbest Meslek mükellefleri için KDV-1 ve KDV-2 GİB BDP XML dosyalarını tek tıkla üretin.",
  },
  {
    icon: Calculator,
    title: "Mizan, KDV İade, FGK & Asgari KV",
    desc: "Kümülatif mizan, negatif kasa/banka uyarıları, İndirilecek & Yüklenilen KDV İade Excel tabloları, 100/131 Adat risk analizi ve Şahıs vs. Ltd. vergi simülatörü tek panelde.",
  },
  {
    icon: KeyRound,
    title: "AES-256 Şifreli Kasa & E-Tebligat",
    desc: "Mükellef GİB/SGK şifrelerini ve Mali Mühür bitiş tarihlerini kurumsal kasada şifreli saklayın; VUK md. 107/A 5 günlük tebliğ ve 30 günlük itiraz sürelerini otomatik takip edin.",
  },
];

const FAQS = [
  {
    q: "Merdiban ismi nereden geliyor?",
    a: "Merdiban (Merdiven Usulü), Osmanlı Devleti'nin 500 yılı aşkın süre kullandığı, dünya muhasebe tarihine geçmiş sistematik devlet muhasebesi metodudur. Bu köklü disiplini modern Rust mühendisliği ve yerel yapay zekâ ile birleştiriyoruz.",
  },
  {
    q: "Mükellef verilerimiz yurtdışı yapay zekâ sunucularına gönderiliyor mu?",
    a: "Kesinlikle hayır. Merdiban hiçbir üçüncü parti bulut AI API'si kullanmaz. Hem deterministik XML/Banka motoru hem de Vision OCR yapay zekâsı %100 Türkiye içi yerel altyapıda çalışır; KVKK'ya tam uyumludur.",
  },
  {
    q: "e-Fatura XML ve Banka ekstreleri OCR kotamdan düşer mi?",
    a: "Hayır. e-Fatura XML/ZIP, Banka Ekstresi, Mizan, Luca Aktarım ve GİB BDP XML üretimi tüm paketlerde sınırsızdır. Her şirket için aylık 100 adetlik OCR kotası yalnızca fotoğraf/PDF fiş ve faturalar için geçerlidir (+%15 esnek aşım tamponu).",
  },
  {
    q: "Üyelik süreci nasıl işliyor?",
    a: "Paket seçip online başvurunuzu gönderirsiniz. Merdiban ekibi ofis bilgilerinizi doğrulayıp onayladıktan sonra ödeme bilgileri takip kodunuzla paylaşılır. Ödeme onayı yapıldığı anda ofis hesabınız belirlediğiniz şifreyle aktif olur.",
  },
];

export default function MerdibanLandingPage() {
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">(
    "monthly"
  );

  return (
    <div className="min-h-screen bg-[#F8FAFC] text-[#0A1628]">
      {/* Sticky Navigation */}
      <header className="sticky top-0 z-40 bg-[#0A1628]/95 backdrop-blur border-b border-white/10 text-white">
        <div className="max-w-6xl mx-auto px-6 h-16 flex items-center justify-between gap-4">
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

          <nav className="hidden md:flex items-center gap-7 text-xs font-medium text-slate-300">
            <a href="#ozellikler" className="hover:text-white transition-colors">
              Özellikler
            </a>
            <a href="#nasil-calisir" className="hover:text-white transition-colors">
              Üyelik Süreci
            </a>
            <a href="#paketler" className="hover:text-white transition-colors">
              Paketler
            </a>
            <a href="#sss" className="hover:text-white transition-colors">
              SSS
            </a>
            <Link
              href="/basvuru?takip=1"
              className="hover:text-[#E6C77E] transition-colors"
            >
              Başvuru Takip
            </Link>
          </nav>

          <div className="flex items-center gap-2.5">
            <Link
              href="/panel"
              className="rounded-xl border border-white/20 hover:bg-white/10 px-4 py-2 text-xs font-semibold text-white transition-colors"
            >
              Üye Girişi
            </Link>
            <Link
              href="/basvuru"
              className="rounded-xl bg-[#0D9488] hover:bg-[#14B8A6] px-4 py-2 text-xs font-semibold text-white shadow-sm transition-colors"
            >
              Başvuru Yap
            </Link>
          </div>
        </div>
      </header>

      {/* Hero Section */}
      <section className="relative overflow-hidden bg-[#0A1628] text-white">
        <div
          className="pointer-events-none absolute -top-32 right-0 h-[420px] w-[420px] rounded-full opacity-20"
          style={{
            background: "radial-gradient(circle, #C89B3C 0%, transparent 70%)",
          }}
        />
        <div
          className="pointer-events-none absolute -bottom-40 -left-20 h-[460px] w-[460px] rounded-full opacity-20"
          style={{
            background: "radial-gradient(circle, #0D9488 0%, transparent 70%)",
          }}
        />

        <div className="relative z-10 max-w-6xl mx-auto px-6 py-16 lg:py-24 grid grid-cols-1 lg:grid-cols-12 gap-12 items-center">
          <div className="lg:col-span-7 space-y-6">
            <div className="inline-flex items-center gap-2 rounded-full border border-[#C89B3C]/40 bg-[#C89B3C]/10 px-3.5 py-1 text-xs font-medium text-[#F4D58D]">
              <Sparkles className="h-3.5 w-3.5" />
              500 Yıllık Merdiban Geleneği • %100 Yerli &amp; KVKK Uyumlu
            </div>

            <h1 className="text-3xl sm:text-5xl font-bold tracking-tight leading-[1.12]">
              SMMM Ofisleri İçin{" "}
              <span className="text-transparent bg-clip-text bg-gradient-to-r from-[#F4D58D] to-[#2DD4BF]">
                Kuruşu Kuruşuna Denk
              </span>{" "}
              Muhasebe Otomasyonu
            </h1>

            <p className="text-sm sm:text-base text-slate-300 leading-relaxed max-w-xl">
              GİB e-Fatura ZIP paketlerini, WhatsApp fiş fotoğraflarını ve Türk
              banka ekstrelerini saniyeler içinde TDHP yevmiye fişine, Luca
              aktarım dosyasına ve GİB BDP KDV-1/2 beyannamesine dönüştürün.
            </p>

            <div className="flex flex-wrap items-center gap-3 pt-2">
              <Link
                href="/basvuru"
                className="inline-flex items-center gap-2 rounded-xl bg-[#0D9488] hover:bg-[#14B8A6] px-6 py-3.5 text-sm font-semibold text-white shadow-lg shadow-teal-950/50 transition-colors"
              >
                Üyelik Başvurusu Yap
                <ArrowRight className="h-4 w-4" />
              </Link>
              <a
                href="#paketler"
                className="inline-flex items-center gap-2 rounded-xl border border-white/20 hover:bg-white/10 px-6 py-3.5 text-sm font-semibold text-white transition-colors"
              >
                Paketleri İncele (5.000 ₺&apos;den)
              </a>
            </div>

            <div className="pt-4 grid grid-cols-3 gap-4 max-w-lg border-t border-white/10">
              <div>
                <div className="font-mono text-xl font-bold text-[#F4D58D]">
                  0,00 ₺
                </div>
                <div className="text-[11px] text-slate-400 mt-0.5">
                  UBL-TR e-Fatura sapması
                </div>
              </div>
              <div>
                <div className="font-mono text-xl font-bold text-teal-300">
                  100 / şkt
                </div>
                <div className="text-[11px] text-slate-400 mt-0.5">
                  Aylık Yerel AI Vision OCR
                </div>
              </div>
              <div>
                <div className="font-mono text-xl font-bold text-white">
                  %100 TR
                </div>
                <div className="text-[11px] text-slate-400 mt-0.5">
                  Yurtdışı bulut API yok
                </div>
              </div>
            </div>
          </div>

          {/* Live Voucher Preview Card */}
          <div className="lg:col-span-5">
            <div className="rounded-2xl bg-[#11223D] border border-white/15 shadow-2xl overflow-hidden">
              <div className="px-5 py-3.5 bg-white/5 border-b border-white/10 flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <span className="h-2.5 w-2.5 rounded-full bg-teal-400" />
                  <span className="text-xs font-semibold text-white">
                    Otomatik TDHP Yevmiye Fişi
                  </span>
                </div>
                <span className="rounded-md bg-teal-500/20 border border-teal-400/30 px-2 py-0.5 font-mono text-[10px] text-teal-200">
                  GVK 40/5 %70/%30
                </span>
              </div>

              <div className="p-5 space-y-3 text-xs">
                <div className="flex items-center justify-between text-slate-300">
                  <span className="font-medium">
                    OPET PETROLCÜLÜK A.Ş. • ÖKC Fişi
                  </span>
                  <span className="font-mono text-[#F4D58D]">2.400,00 ₺</span>
                </div>

                <div className="rounded-xl bg-[#0A1628]/80 border border-white/10 divide-y divide-white/5 font-mono text-[11px]">
                  <div className="px-3.5 py-2 flex justify-between">
                    <span className="text-teal-300">770 • Akaryakıt (%70)</span>
                    <span>1.400,00 B</span>
                  </div>
                  <div className="px-3.5 py-2 flex justify-between">
                    <span className="text-amber-300">770.99 • KKEG (%30)</span>
                    <span>600,00 B</span>
                  </div>
                  <div className="px-3.5 py-2 flex justify-between">
                    <span className="text-teal-300">191.20 • İnd. KDV</span>
                    <span>280,00 B</span>
                  </div>
                  <div className="px-3.5 py-2 flex justify-between">
                    <span className="text-amber-300">770.99 • KKEG KDV</span>
                    <span>120,00 B</span>
                  </div>
                  <div className="px-3.5 py-2 flex justify-between text-slate-400">
                    <span>950.01 / 951.01 • Nazım</span>
                    <span>720,00 B/A</span>
                  </div>
                  <div className="px-3.5 py-2 flex justify-between text-white font-semibold">
                    <span>100.01 • Merkez Kasa</span>
                    <span>2.400,00 A</span>
                  </div>
                </div>

                <div className="flex items-center justify-between pt-1 text-[11px]">
                  <span className="inline-flex items-center gap-1.5 text-teal-300 font-medium">
                    <CheckCircle2 className="h-3.5 w-3.5" />
                    Borç = Alacak (2.400,00 ₺)
                  </span>
                  <span className="text-slate-400">4 sn • Yerel GPU OCR</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Capabilities Grid */}
      <section id="ozellikler" className="max-w-6xl mx-auto px-6 py-20">
        <div className="max-w-2xl">
          <div className="text-xs font-bold uppercase tracking-widest text-[#0D9488]">
            Neden Merdiban?
          </div>
          <h2 className="mt-2 text-2xl sm:text-3xl font-bold tracking-tight text-[#0A1628]">
            Gerçek Türk Vergi Mevzuatı ve SMMM Ofis Pratiği İçin İnşa Edildi
          </h2>
          <p className="mt-3 text-sm text-slate-600 leading-relaxed">
            Yalnızca fatura okuyan genel araçlar değil; VUK, KDV-1/2, 7491
            tevkifat, binek araç kısıtı, FGK, Yurt İçi Asgari KV ve Luca
            aktarımını uçtan uca yöneten tek platform.
          </p>
        </div>

        <div className="mt-12 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {FEATURES.map((f) => {
            const Icon = f.icon;
            return (
              <div
                key={f.title}
                className="bg-white rounded-2xl border border-slate-200/90 p-6 shadow-sm hover:shadow-md transition-shadow"
              >
                <div className="h-11 w-11 rounded-xl bg-[#0A1628] text-[#F4D58D] flex items-center justify-center mb-4">
                  <Icon className="h-5 w-5" />
                </div>
                <h3 className="text-base font-bold text-[#0A1628]">{f.title}</h3>
                <p className="mt-2 text-xs text-slate-600 leading-relaxed">
                  {f.desc}
                </p>
              </div>
            );
          })}
        </div>
      </section>

      {/* 3-Step Onboarding Flow */}
      <section
        id="nasil-calisir"
        className="bg-white border-y border-slate-200/80 py-20"
      >
        <div className="max-w-6xl mx-auto px-6">
          <div className="text-center max-w-xl mx-auto">
            <div className="text-xs font-bold uppercase tracking-widest text-[#0D9488]">
              Üyelik ve Aktivasyon Akışı
            </div>
            <h2 className="mt-2 text-2xl sm:text-3xl font-bold tracking-tight text-[#0A1628]">
              3 Adımda Ofisinizi Merdiban&apos;a Taşıyın
            </h2>
          </div>

          <div className="mt-12 grid grid-cols-1 md:grid-cols-3 gap-6">
            <div className="rounded-2xl border border-slate-200 bg-[#F8FAFC] p-6 space-y-3">
              <div className="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-[#0A1628] text-[#F4D58D] font-mono font-bold text-sm">
                01
              </div>
              <h3 className="text-base font-bold text-[#0A1628]">
                Online Üyelik Başvurusu
              </h3>
              <p className="text-xs text-slate-600 leading-relaxed">
                Ofisinize uygun mükellef paketini seçip temel ofis bilgileriniz
                ve panel şifrenizle başvurunuzu oluşturun; anında takip kodunuzu
                alın.
              </p>
            </div>

            <div className="rounded-2xl border border-slate-200 bg-[#F8FAFC] p-6 space-y-3">
              <div className="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-[#0D9488] text-white font-mono font-bold text-sm">
                02
              </div>
              <h3 className="text-base font-bold text-[#0A1628]">
                Ofis Onayı &amp; Ödeme Doğrulama
              </h3>
              <p className="text-xs text-slate-600 leading-relaxed">
                Merdiban ekibi başvurunuzu onayladığında takip ekranınızda
                ödeme referans kodunuz ve IBAN bilgileri açılır.
              </p>
            </div>

            <div className="rounded-2xl border border-slate-200 bg-[#F8FAFC] p-6 space-y-3">
              <div className="inline-flex h-10 w-10 items-center justify-center rounded-xl bg-[#C89B3C] text-[#0A1628] font-mono font-bold text-sm">
                03
              </div>
              <h3 className="text-base font-bold text-[#0A1628]">
                Anında Giriş &amp; Kullanım
              </h3>
              <p className="text-xs text-slate-600 leading-relaxed">
                Ödemeniz onaylandığı saniye ofisinize özel izole veritabanı
                otomatik açılır; belirlediğiniz e-posta ve şifreyle hemen giriş
                yaparsınız.
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Pricing Section — 6 Tiers */}
      <section id="paketler" className="max-w-6xl mx-auto px-6 py-20">
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-6">
          <div>
            <div className="text-xs font-bold uppercase tracking-widest text-[#0D9488]">
              Şeffaf Paketler
            </div>
            <h2 className="mt-2 text-2xl sm:text-3xl font-bold tracking-tight text-[#0A1628]">
              Ofisinizin Büyüklüğüne Göre Esnek Üyelikler
            </h2>
            <p className="mt-2 text-sm text-slate-600">
              Tüm paketlerde <strong>e-Fatura XML/ZIP, Banka Ekstresi, Mizan, Luca Aktarım ve GİB BDP XML sınırsız</strong>; fotoğraf/PDF AI OCR limiti <strong>her şirket için aylık 100 belge</strong>dir.
            </p>
          </div>

          <div className="inline-flex rounded-xl bg-white border border-slate-200 p-1 shadow-sm self-start">
            <button
              type="button"
              onClick={() => setBillingCycle("monthly")}
              className={`rounded-lg px-4 py-2 text-xs font-semibold transition-colors ${
                billingCycle === "monthly"
                  ? "bg-[#0A1628] text-white"
                  : "text-slate-600"
              }`}
            >
              Aylık Ödeme
            </button>
            <button
              type="button"
              onClick={() => setBillingCycle("annual")}
              className={`rounded-lg px-4 py-2 text-xs font-semibold transition-colors ${
                billingCycle === "annual"
                  ? "bg-[#0D9488] text-white"
                  : "text-slate-600"
              }`}
            >
              Yıllık Peşin (2 Ay Hediye)
            </button>
          </div>
        </div>

        <div className="mt-10 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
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
                className={`rounded-2xl p-6 flex flex-col justify-between transition-all ${
                  isPopular
                    ? "bg-[#0A1628] text-white border-2 border-[#C89B3C] shadow-xl"
                    : "bg-white text-[#0A1628] border border-slate-200/90 shadow-sm hover:shadow-md"
                }`}
              >
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <h3 className="text-lg font-bold">{plan.name}</h3>
                    {isPopular && (
                      <span className="rounded-full bg-[#C89B3C] px-2.5 py-0.5 text-[10px] font-bold uppercase tracking-wider text-[#0A1628]">
                        En Çok Tercih Edilen
                      </span>
                    )}
                    {plan.isCustomAgreement && (
                      <span className="rounded-full bg-slate-100 px-2.5 py-0.5 text-[10px] font-bold uppercase tracking-wider text-slate-700">
                        150+ Mükellef
                      </span>
                    )}
                  </div>

                  <div className="mt-4 flex items-baseline gap-1.5">
                    <span
                      className={`font-mono text-3xl font-bold ${
                        isPopular ? "text-[#F4D58D]" : "text-[#0A1628]"
                      }`}
                    >
                      {displayPrice}
                    </span>
                    {!plan.isCustomAgreement && (
                      <span
                        className={`text-xs ${
                          isPopular ? "text-slate-300" : "text-slate-500"
                        }`}
                      >
                        + KDV / {billingCycle === "annual" ? "yıl" : "ay"}
                      </span>
                    )}
                  </div>

                  {plan.perCompanyTry && (
                    <div
                      className={`mt-1 text-xs ${
                        isPopular ? "text-teal-300" : "text-[#0F766E]"
                      }`}
                    >
                      Mükellef başı ~{plan.perCompanyTry} ₺ / ay
                    </div>
                  )}

                  <ul
                    className={`mt-6 space-y-2.5 text-xs ${
                      isPopular ? "text-slate-200" : "text-slate-600"
                    }`}
                  >
                    <li className="flex items-center gap-2">
                      <Check className="h-4 w-4 text-[#0D9488] shrink-0" />
                      <span>
                        <strong>{plan.companiesLabel}</strong> kapasitesi
                      </span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-4 w-4 text-[#0D9488] shrink-0" />
                      <span>
                        <strong>{plan.ocrLimitLabel}</strong> (+%15 esnek
                        tampon)
                      </span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-4 w-4 text-[#0D9488] shrink-0" />
                      <span>Sınırsız e-Fatura XML/ZIP &amp; Banka Ekstresi</span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-4 w-4 text-[#0D9488] shrink-0" />
                      <span>Luca Aktarım, GİB BDP KDV-1/2 &amp; Mizan</span>
                    </li>
                    <li className="flex items-center gap-2">
                      <Check className="h-4 w-4 text-[#0D9488] shrink-0" />
                      <span>
                        {plan.isCustomAgreement
                          ? "Yüksek hacimli ofisler için özel fiyat ve kota anlaşması"
                          : "Şifreli Kasa, E-Tebligat & KDV İade modülleri dahil"}
                      </span>
                    </li>
                  </ul>
                </div>

                <Link
                  href={`/basvuru?paket=${plan.tier}&donem=${billingCycle}`}
                  className={`mt-7 w-full inline-flex items-center justify-center gap-2 rounded-xl px-4 py-2.5 text-xs font-semibold transition-colors ${
                    isPopular
                      ? "bg-[#C89B3C] hover:bg-[#D9AC4A] text-[#0A1628]"
                      : "bg-[#0A1628] hover:bg-slate-800 text-white"
                  }`}
                >
                  {plan.isCustomAgreement
                    ? "Özel Anlaşma Başvurusu"
                    : "Bu Paketle Başvur"}
                  <ArrowRight className="h-3.5 w-3.5" />
                </Link>
              </div>
            );
          })}
        </div>
      </section>

      {/* FAQ */}
      <section
        id="sss"
        className="bg-white border-t border-slate-200/80 py-20"
      >
        <div className="max-w-4xl mx-auto px-6">
          <div className="text-center">
            <div className="text-xs font-bold uppercase tracking-widest text-[#0D9488]">
              Sıkça Sorulan Sorular
            </div>
            <h2 className="mt-2 text-2xl font-bold text-[#0A1628]">
              Merak Edilenler
            </h2>
          </div>

          <div className="mt-10 grid grid-cols-1 md:grid-cols-2 gap-6">
            {FAQS.map((item) => (
              <div
                key={item.q}
                className="rounded-2xl border border-slate-200 bg-[#F8FAFC] p-5"
              >
                <h3 className="text-sm font-bold text-[#0A1628]">{item.q}</h3>
                <p className="mt-2 text-xs text-slate-600 leading-relaxed">
                  {item.a}
                </p>
              </div>
            ))}
          </div>
        </div>
      </section>

      {/* Footer */}
      <footer className="bg-[#0A1628] text-slate-400 border-t border-white/10">
        <div className="max-w-6xl mx-auto px-6 py-10 flex flex-col sm:flex-row items-center justify-between gap-4 text-xs">
          <div className="flex items-center gap-2.5 text-white">
            <Landmark className="h-4 w-4 text-[#C89B3C]" />
            <span className="font-bold tracking-wide">MERDİBAN</span>
            <span className="text-slate-400">• merdiban.com.tr</span>
          </div>
          <div className="flex items-center gap-5">
            <Link href="/basvuru" className="hover:text-white">
              Üyelik Başvurusu
            </Link>
            <Link href="/basvuru?takip=1" className="hover:text-white">
              Başvuru Takip
            </Link>
            <Link href="/panel" className="hover:text-white">
              Üye Girişi
            </Link>
          </div>
          <div className="flex items-center gap-1.5 text-[11px]">
            <ShieldCheck className="h-3.5 w-3.5 text-[#0D9488]" />
            %100 Türkiye İçi • KVKK Uyumlu
          </div>
        </div>
      </footer>
    </div>
  );
}
