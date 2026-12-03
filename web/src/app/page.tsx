"use client";

import React, { useEffect, useState } from "react";
import Link from "next/link";
import {
  ArrowRight,
  Building2,
  Calculator,
  Check,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  FileSpreadsheet,
  FileText,
  Landmark,
  Lock,
  Play,
  Receipt,
  Scale,
  ShieldCheck,
  Sparkles,
  TrendingUp,
} from "lucide-react";
import MerdibanBrand from "@/components/MerdibanBrand";

interface ShowcaseSlide {
  id: string;
  tab: string;
  title: string;
  caption: string;
  image: string;
  urlPath: string;
}

const HERO_SLIDES: ShowcaseSlide[] = [
  {
    id: "onay",
    tab: "Onay Kuyruğu",
    title: "Yevmiye fişleri tek ekranda denetlenir",
    caption:
      "Gelen e-Fatura paketleri ve fiş görselleri otomatik ayrıştırılır, binek araç %70/%30 ve 950/951 nazım satırları hazır gelir",
    image: "/images/panel-onay.png",
    urlPath: "panel.merdiban.com.tr/onay-kuyrugu",
  },
  {
    id: "banka",
    tab: "Banka ve Mizan",
    title: "Banka ekstrelerinden anlık denk mizan",
    caption:
      "Yüzlerce banka hareketi tek seferde günlük fişlere çevrilir, borç ve alacak dengesi anında kontrol edilir",
    image: "/images/panel-banka.png",
    urlPath: "panel.merdiban.com.tr/banka-mizan",
  },
  {
    id: "kasa",
    tab: "Şifreli Kasa",
    title: "Mükellef şifreleri ve e-Tebligat tek yerde",
    caption:
      "Her mükellefin vergi dairesi erişimleri ofis içinde şifreli saklanır, tebligat süreleri yaklaşmadan uyarı verilir",
    image: "/images/panel-kasa.png",
    urlPath: "panel.merdiban.com.tr/sifreli-kasa",
  },
  {
    id: "analiz",
    tab: "KDV İade ve Risk",
    title: "KDV iade listeleri, adat ve vergi simülatörü",
    caption:
      "İndirilecek ve yüklenilen KDV listeleri saniyeler içinde hazırlanır, kasa adat riski ve dönem sonu vergi yükü önceden görülür",
    image: "/images/panel-analiz.png",
    urlPath: "panel.merdiban.com.tr/analiz-risk",
  },
];

interface MarqueeCard {
  icon: React.ComponentType<{ className?: string }>;
  tag: string;
  title: string;
  detail: string;
}

const MARQUEE_CARDS: MarqueeCard[] = [
  {
    icon: FileText,
    tag: "e-Fatura ZIP",
    title: "Toplu fatura paketleri saniyeler içinde fişlenir",
    detail: "Yüzlerce e-Fatura dosyasını tek sürükle-bırak ile taslak yevmiye kaydına dönüştürür",
  },
  {
    icon: Receipt,
    tag: "Fiş Okuma",
    title: "WhatsApp fiş ve fatura fotoğrafları otomatik okunur",
    detail: "Mükellefin gönderdiği akaryakıt, market ve masraf fişlerinden tarih, VKN, matrah ve KDV ayrıştırılır",
  },
  {
    icon: Scale,
    tag: "Binek Araç",
    title: "%70 gider %30 KKEG ve 950/951 nazım ayrımı",
    detail: "Binek araç akaryakıt, bakım ve kira giderlerinde kanunen kabul edilmeyen kısım hatasız bölünür",
  },
  {
    icon: Landmark,
    tag: "Banka Ekstresi",
    title: "Banka hareketlerinden günlük yevmiye fişleri",
    detail: "Excel banka ekstrelerindeki havale, EFT, POS ve komisyon satırları cari hesaplarla eşleşir",
  },
  {
    icon: FileSpreadsheet,
    tag: "Beyanname Hazırlık",
    title: "Anlık mizan, KDV-1 ve KDV-2 taslakları",
    detail: "Ay sonunu beklemeden tüm mükelleflerin KDV ve geçici vergi tablosu güncel olarak takip edilir",
  },
  {
    icon: Lock,
    tag: "Şifreli Kasa",
    title: "Ofise özel mükellef şifre kasası",
    detail: "GİB, e-Devlet ve SGK erişim bilgileri karmaşık Excel tabloları yerine güvenli kasada durur",
  },
  {
    icon: ShieldCheck,
    tag: "E-Tebligat",
    title: "15 günlük yasal süre için erken hatırlatma",
    detail: "Kritik tebligat tarihleri tek takvimde izlenir, gözden kaçan süre ve ceza riski ortadan kalkar",
  },
  {
    icon: TrendingUp,
    tag: "KDV İade",
    title: "İndirilecek ve yüklenilen KDV listeleri",
    detail: "İade dosyaları için gereken tablolar GİB formatına uygun şekilde tek tıkla dışa aktarılır",
  },
  {
    icon: Calculator,
    tag: "Vergi Simülatörü",
    title: "Dönem sonu vergi yükü ve adat risk kontrolü",
    detail: "Kasa fazlası, ortaklar cari hesabı ve olası vergi tutarı dönem kapanmadan mükellefe raporlanır",
  },
];

interface PlanTier {
  id: string;
  name: string;
  companies: string;
  ocrQuota: string;
  monthlyPrice: number | null;
  highlight?: boolean;
  note: string;
}

const PLAN_TIERS: PlanTier[] = [
  {
    id: "Ofis30",
    name: "Merdiban 30",
    companies: "30 mükellefe kadar",
    ocrQuota: "Aylık 3.000 belge okuma",
    monthlyPrice: 5000,
    note: "Butik mali müşavirlik ofisleri için",
  },
  {
    id: "Ofis50",
    name: "Merdiban 50",
    companies: "50 mükellefe kadar",
    ocrQuota: "Aylık 5.000 belge okuma",
    monthlyPrice: 7500,
    note: "Büyüyen SMMM ofisleri için",
  },
  {
    id: "Ofis75",
    name: "Merdiban 75",
    companies: "75 mükellefe kadar",
    ocrQuota: "Aylık 7.500 belge okuma",
    monthlyPrice: 10500,
    highlight: true,
    note: "En çok tercih edilen ofis paketi",
  },
  {
    id: "Ofis100",
    name: "Merdiban 100",
    companies: "100 mükellefe kadar",
    ocrQuota: "Aylık 10.000 belge okuma",
    monthlyPrice: 13000,
    note: "Çok personelli müşavirlik ofisleri için",
  },
  {
    id: "Ofis150",
    name: "Merdiban 150",
    companies: "150 mükellefe kadar",
    ocrQuota: "Aylık 15.000 belge okuma",
    monthlyPrice: 18000,
    note: "Yüksek hacimli müşavirlik ofisleri için",
  },
  {
    id: "Kurumsal",
    name: "Merdiban 150+",
    companies: "150 üzeri mükellef",
    ocrQuota: "Mükellef başına 100+ belge okuma",
    monthlyPrice: null,
    note: "Büyük ölçekli ofisler için özel anlaşma",
  },
];

const FAQ_ITEMS = [
  {
    q: "Mükellef verilerimiz başka bir yere veya yurt dışına çıkıyor mu",
    a: "Hayır. Tüm fatura, fiş, mizan ve şifre kayıtları ofisinize ayrılmış güvenli ortamda işlenir ve üçüncü taraflarla paylaşılmaz.",
  },
  {
    q: "Başvuru yaptıktan sonra ne kadar sürede kullanmaya başlarız",
    a: "Başvuru formunuz incelenip ödeme onaylandığı anda ofis hesabınız açılır, giriş bilgileriniz e-posta ile iletilir ve hemen çalışmaya başlayabilirsiniz.",
  },
  {
    q: "Aylık belge okuma kotamız dolarsa işlemlerimiz durur mu",
    a: "Hayır. e-Fatura XML paketleri ve banka ekstreleri kotadan düşmez; yalnızca fotoğraf ve PDF fiş okumalarında kota kullanılır. İhtiyaç halinde ofisinize ek okuma paketi anında tanımlanır.",
  },
  {
    q: "Binek araç %70 / %30 KKEG ayrımı nasıl çalışıyor",
    a: "Mükellef kartında binek araç gider kuralı tanımlandığında akaryakıt, bakım ve benzeri masraflarda %70 gider, %30 KKEG ve 950/951 nazım satırları otomatik oluşturulur; onay öncesi dilediğiniz satırı düzenleyebilirsiniz.",
  },
  {
    q: "Mevcut muhasebe yazılımımızla birlikte kullanabilir miyiz",
    a: "Evet. Onayladığınız yevmiye fişlerini, mizanı ve KDV tablolarını tek tıkla Excel, CSV ve GİB BDP uyumlu XML formatında dışa aktarabilirsiniz.",
  },
];

function formatTl(amount: number): string {
  return new Intl.NumberFormat("tr-TR").format(amount);
}

export default function LandingPage() {
  const [activeSlide, setActiveSlide] = useState(0);
  const [sliderPaused, setSliderPaused] = useState(false);
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">("monthly");
  const [openFaq, setOpenFaq] = useState<number | null>(0);

  useEffect(() => {
    if (sliderPaused) return;
    const timer = setInterval(() => {
      setActiveSlide((prev) => (prev + 1) % HERO_SLIDES.length);
    }, 5200);
    return () => clearInterval(timer);
  }, [sliderPaused]);

  const currentSlide = HERO_SLIDES[activeSlide];

  return (
    <div className="min-h-screen bg-[#09090B] text-[#FAFAFA] selection:bg-white selection:text-[#09090B]">
      {/* Floating Umbrel-style Top Pill Navbar */}
      <header className="sticky top-4 z-40 px-4 sm:px-6">
        <div className="mx-auto max-w-6xl rounded-full border border-white/[0.08] bg-[#121216]/90 backdrop-blur-md px-5 py-3 flex items-center justify-between gap-4">
          <Link href="/" className="shrink-0">
            <MerdibanBrand size="md" />
          </Link>

          <nav className="hidden md:flex items-center gap-7 text-sm text-[#A1A1AA]">
            <a href="#ekranlar" className="hover:text-white transition-colors">
              Ekranlar
            </a>
            <a href="#moduller" className="hover:text-white transition-colors">
              Modüller
            </a>
            <a href="#tanitim-filmi" className="hover:text-white transition-colors">
              Tanıtım Filmi
            </a>
            <a href="#paketler" className="hover:text-white transition-colors">
              Paketler
            </a>
            <a href="#sss" className="hover:text-white transition-colors">
              SSS
            </a>
          </nav>

          <div className="flex items-center gap-2.5">
            <Link
              href="/panel"
              className="rounded-full border border-white/[0.12] bg-transparent hover:bg-white/[0.06] px-4 py-2 text-xs sm:text-sm font-medium text-[#FAFAFA] transition-colors"
            >
              Üye Girişi
            </Link>
            <Link
              href="/basvuru"
              className="rounded-full bg-white hover:bg-zinc-200 px-4 py-2 text-xs sm:text-sm font-semibold text-[#09090B] transition-colors"
            >
              Başvuru Yap
            </Link>
          </div>
        </div>
      </header>

      <main>
        {/* 1. SECTION: HERO + UMBREL-STYLE INTERACTIVE SLIDING SCREEN SHOWCASE */}
        <section id="ekranlar" className="pt-16 pb-20 sm:pt-24 sm:pb-28 px-4 sm:px-6">
          <div className="mx-auto max-w-6xl">
            <div className="mx-auto max-w-3xl text-center">
              <div className="inline-flex items-center gap-2 rounded-full border border-white/[0.08] bg-[#121216] px-3.5 py-1.5 text-xs text-[#A1A1AA]">
                <span className="h-1.5 w-1.5 rounded-full bg-[#10B981]" />
                Mali müşavirlik ofisleri için yeni nesil otomasyon
              </div>

              <h1 className="mt-6 text-4xl sm:text-6xl font-semibold tracking-tight text-white leading-[1.08]">
                Günlerce süren mesai dakikalara iniyor
              </h1>

              <p className="mt-6 text-base sm:text-lg text-[#A1A1AA] leading-relaxed max-w-2xl mx-auto">
                e-Fatura paketleri, WhatsApp fişleri ve banka ekstreleri otomatik yevmiye
                fişine dönüşür. Mizan, KDV ve mükellef takibi tek ekranda toplanır.
              </p>

              <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
                <Link
                  href="/basvuru"
                  className="inline-flex items-center gap-2 rounded-full bg-white hover:bg-zinc-200 px-6 py-3 text-sm font-semibold text-[#09090B] transition-colors"
                >
                  Ofisinizi Kaydedin
                  <ArrowRight className="h-4 w-4" />
                </Link>
                <a
                  href="#tanitim-filmi"
                  className="inline-flex items-center gap-2 rounded-full border border-white/[0.12] bg-[#121216] hover:bg-[#18181D] px-6 py-3 text-sm font-medium text-white transition-colors"
                >
                  <Play className="h-4 w-4 fill-white" />
                  2 Dakikalık Tanıtım Filmi
                </a>
              </div>
            </div>

            {/* Umbrel-style Interactive Sliding Screen */}
            <div
              className="mt-14 sm:mt-16"
              onMouseEnter={() => setSliderPaused(true)}
              onMouseLeave={() => setSliderPaused(false)}
            >
              {/* Slide Selector Pills */}
              <div className="flex flex-wrap items-center justify-center gap-2 mb-5">
                {HERO_SLIDES.map((slide, idx) => {
                  const isActive = idx === activeSlide;
                  return (
                    <button
                      key={slide.id}
                      type="button"
                      onClick={() => setActiveSlide(idx)}
                      className={`rounded-full px-4 py-2 text-xs sm:text-sm font-medium transition-colors border ${
                        isActive
                          ? "bg-white text-[#09090B] border-white"
                          : "bg-[#121216] text-[#A1A1AA] border-white/[0.08] hover:text-white hover:border-white/[0.16]"
                      }`}
                    >
                      {slide.tab}
                    </button>
                  );
                })}
              </div>

              {/* Sliding Screen Frame */}
              <div className="relative rounded-2xl border border-white/[0.08] bg-[#121216] overflow-hidden shadow-2xl shadow-black/60">
                {/* Browser Top Bar */}
                <div className="flex items-center justify-between border-b border-white/[0.08] bg-[#0D0D11] px-4 py-3">
                  <div className="flex items-center gap-2">
                    <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                    <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                    <span className="h-2.5 w-2.5 rounded-full bg-white/15" />
                  </div>
                  <div className="rounded-full border border-white/[0.08] bg-[#121216] px-4 py-1 text-[11px] font-mono text-[#A1A1AA]">
                    {currentSlide.urlPath}
                  </div>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      aria-label="Önceki ekran"
                      onClick={() =>
                        setActiveSlide(
                          (prev) => (prev - 1 + HERO_SLIDES.length) % HERO_SLIDES.length
                        )
                      }
                      className="h-7 w-7 rounded-full border border-white/[0.08] bg-[#121216] hover:bg-white/[0.08] flex items-center justify-center text-[#A1A1AA] hover:text-white transition-colors"
                    >
                      <ChevronLeft className="h-4 w-4" />
                    </button>
                    <button
                      type="button"
                      aria-label="Sonraki ekran"
                      onClick={() =>
                        setActiveSlide((prev) => (prev + 1) % HERO_SLIDES.length)
                      }
                      className="h-7 w-7 rounded-full border border-white/[0.08] bg-[#121216] hover:bg-white/[0.08] flex items-center justify-center text-[#A1A1AA] hover:text-white transition-colors"
                    >
                      <ChevronRight className="h-4 w-4" />
                    </button>
                  </div>
                </div>

                {/* Horizontal Sliding Viewport */}
                <div className="overflow-hidden bg-[#09090B]">
                  <div
                    className="flex transition-transform duration-700 ease-out"
                    style={{ transform: `translateX(-${activeSlide * 100}%)` }}
                  >
                    {HERO_SLIDES.map((slide) => (
                      <div key={slide.id} className="w-full shrink-0">
                        <img
                          src={slide.image}
                          alt={slide.title}
                          className="w-full h-auto block object-cover"
                        />
                      </div>
                    ))}
                  </div>
                </div>

                {/* Bottom Caption Bar */}
                <div className="border-t border-white/[0.08] bg-[#121216] px-6 py-4 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
                  <div>
                    <p className="text-sm font-semibold text-white">{currentSlide.title}</p>
                    <p className="text-xs sm:text-sm text-[#A1A1AA] mt-0.5">
                      {currentSlide.caption}
                    </p>
                  </div>
                  <div className="flex items-center gap-1.5 shrink-0">
                    {HERO_SLIDES.map((slide, idx) => (
                      <button
                        key={slide.id}
                        type="button"
                        aria-label={slide.tab}
                        onClick={() => setActiveSlide(idx)}
                        className={`h-1.5 rounded-full transition-all ${
                          idx === activeSlide ? "w-6 bg-white" : "w-1.5 bg-white/25"
                        }`}
                      />
                    ))}
                  </div>
                </div>
              </div>
            </div>
          </div>
        </section>

        {/* 2. SECTION: UMBREL-STYLE ANIMATED CONTINUOUS SLIDING SHOWCASE STRIP */}
        <section
          id="moduller"
          className="py-20 sm:py-24 border-y border-white/[0.06] bg-[#0C0C0F] overflow-hidden"
        >
          <div className="mx-auto max-w-6xl px-4 sm:px-6 mb-10 flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
            <div>
              <p className="text-xs uppercase tracking-widest text-[#A1A1AA]">
                Tek panelde tüm ofis işleri
              </p>
              <h2 className="mt-2 text-2xl sm:text-4xl font-semibold tracking-tight text-white">
                Her ay tekrar eden iş yükü otomatik akar
              </h2>
            </div>
            <p className="text-sm text-[#A1A1AA] max-w-md">
              Fatura girişinden banka mutabakatına, şifre kasasından KDV iade listesine
              kadar tüm modüller tek çatı altında çalışır
            </p>
          </div>

          {/* Continuous Sliding Marquee Strip */}
          <div className="relative">
            <div className="animate-merdiban-marquee gap-4 px-4">
              {[...MARQUEE_CARDS, ...MARQUEE_CARDS].map((card, idx) => {
                const Icon = card.icon;
                return (
                  <article
                    key={`${card.tag}-${idx}`}
                    className="w-[320px] sm:w-[360px] shrink-0 rounded-2xl border border-white/[0.08] bg-[#121216] p-6 flex flex-col justify-between"
                  >
                    <div>
                      <div className="flex items-center justify-between">
                        <span className="h-10 w-10 rounded-xl border border-white/[0.08] bg-[#18181D] flex items-center justify-center text-white">
                          <Icon className="h-5 w-5" />
                        </span>
                        <span className="rounded-full border border-white/[0.08] bg-[#09090B] px-3 py-1 text-[11px] font-medium text-[#A1A1AA]">
                          {card.tag}
                        </span>
                      </div>
                      <h3 className="mt-5 text-base font-semibold text-white leading-snug">
                        {card.title}
                      </h3>
                      <p className="mt-2.5 text-sm text-[#A1A1AA] leading-relaxed">
                        {card.detail}
                      </p>
                    </div>
                  </article>
                );
              })}
            </div>
          </div>
        </section>

        {/* 3. SECTION: 2-MINUTE PROMOTIONAL FILM */}
        <section id="tanitim-filmi" className="py-20 sm:py-28 px-4 sm:px-6">
          <div className="mx-auto max-w-5xl">
            <div className="text-center max-w-2xl mx-auto">
              <p className="text-xs uppercase tracking-widest text-[#A1A1AA]">
                Tanıtım filmi
              </p>
              <h2 className="mt-2 text-2xl sm:text-4xl font-semibold tracking-tight text-white">
                Merdiban ile bir ofis günü nasıl değişiyor
              </h2>
              <p className="mt-3 text-sm sm:text-base text-[#A1A1AA]">
                Evrak yüklemeden fiş onayına, banka ekstresinden KDV kontrolüne kadar
                tüm akışı 2 dakikada izleyin
              </p>
            </div>

            <div className="mt-10 rounded-2xl border border-white/[0.08] bg-[#121216] p-2 sm:p-3 shadow-2xl shadow-black/60">
              <div className="overflow-hidden rounded-xl bg-black aspect-video">
                <video
                  controls
                  playsInline
                  preload="metadata"
                  poster="/images/panel-onay.png"
                  className="w-full h-full object-cover"
                >
                  <source src="/video/merdiban-tanitim.mp4" type="video/mp4" />
                  Tarayıcınız video oynatmayı desteklemiyor.
                </video>
              </div>
            </div>

            <div className="mt-6 grid grid-cols-1 sm:grid-cols-3 gap-4">
              {[
                {
                  title: "Sıfır manuel veri girişi",
                  text: "e-Fatura ZIP ve fiş fotoğrafları saniyeler içinde fişe dönüşür",
                },
                {
                  title: "Kontrol tamamen sizde",
                  text: "Her yevmiye kaydı sizin onayınız olmadan kesinleşmez",
                },
                {
                  title: "Tek ekrandan tüm mükellefler",
                  text: "Onlarca şirketin mizan, KDV ve tebligat durumu anlık izlenir",
                },
              ].map((item) => (
                <div
                  key={item.title}
                  className="rounded-xl border border-white/[0.08] bg-[#121216] p-4"
                >
                  <p className="text-sm font-semibold text-white">{item.title}</p>
                  <p className="mt-1 text-xs text-[#A1A1AA] leading-relaxed">{item.text}</p>
                </div>
              ))}
            </div>
          </div>
        </section>

        {/* 4. SECTION: 3-STEP ONBOARDING + 6 PACKAGES + FAQ */}
        <section className="py-20 border-t border-white/[0.06] px-4 sm:px-6 bg-[#0C0C0F]">
          <div className="mx-auto max-w-6xl">
            <div className="text-center max-w-2xl mx-auto">
              <p className="text-xs uppercase tracking-widest text-[#A1A1AA]">
                Kurulum süreci
              </p>
              <h2 className="mt-2 text-2xl sm:text-4xl font-semibold tracking-tight text-white">
                Üç adımda ofisiniz hazır
              </h2>
            </div>

            <div className="mt-12 grid grid-cols-1 md:grid-cols-3 gap-5">
              {[
                {
                  step: "01",
                  title: "Ofis başvurusu",
                  desc: "Mükellef sayınıza uygun paketi seçip kısa başvuru formunu doldurun",
                },
                {
                  step: "02",
                  title: "Onay ve ödeme",
                  desc: "Ekibimiz başvurunuzu onaylayıp ödeme sonrasında ofis alanınızı aktif eder",
                },
                {
                  step: "03",
                  title: "Anında giriş",
                  desc: "E-posta ile iletilen bilgilerle panele giriş yapıp evrakları yüklemeye başlayın",
                },
              ].map((s) => (
                <div
                  key={s.step}
                  className="rounded-2xl border border-white/[0.08] bg-[#121216] p-6"
                >
                  <span className="inline-flex h-8 w-8 items-center justify-center rounded-full border border-white/[0.12] bg-[#09090B] font-mono text-xs font-semibold text-white">
                    {s.step}
                  </span>
                  <h3 className="mt-4 text-lg font-semibold text-white">{s.title}</h3>
                  <p className="mt-2 text-sm text-[#A1A1AA] leading-relaxed">{s.desc}</p>
                </div>
              ))}
            </div>
          </div>
        </section>

        {/* 6 PACKAGES */}
        <section id="paketler" className="py-20 sm:py-28 px-4 sm:px-6">
          <div className="mx-auto max-w-6xl">
            <div className="flex flex-col md:flex-row md:items-end md:justify-between gap-6">
              <div>
                <p className="text-xs uppercase tracking-widest text-[#A1A1AA]">
                  Şeffaf fiyatlandırma
                </p>
                <h2 className="mt-2 text-2xl sm:text-4xl font-semibold tracking-tight text-white">
                  Ofisinizin büyüklüğüne göre net paketler
                </h2>
                <p className="mt-2 text-sm text-[#A1A1AA]">
                  Tüm paketlerde mükellef başına aylık 100 belge okuma ve sınırsız e-Fatura
                  ZIP işleme dahildir
                </p>
              </div>

              <div className="inline-flex items-center rounded-full border border-white/[0.10] bg-[#121216] p-1 self-start md:self-auto">
                <button
                  type="button"
                  onClick={() => setBillingCycle("monthly")}
                  className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors ${
                    billingCycle === "monthly"
                      ? "bg-white text-[#09090B]"
                      : "text-[#A1A1AA] hover:text-white"
                  }`}
                >
                  Aylık
                </button>
                <button
                  type="button"
                  onClick={() => setBillingCycle("annual")}
                  className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors flex items-center gap-1.5 ${
                    billingCycle === "annual"
                      ? "bg-white text-[#09090B]"
                      : "text-[#A1A1AA] hover:text-white"
                  }`}
                >
                  Yıllık
                  <span className="text-[10px] font-semibold text-[#10B981]">
                    2 ay hediye
                  </span>
                </button>
              </div>
            </div>

            <div className="mt-10 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
              {PLAN_TIERS.map((tier) => {
                const displayPrice =
                  tier.monthlyPrice === null
                    ? null
                    : billingCycle === "annual"
                    ? Math.round((tier.monthlyPrice * 10) / 12)
                    : tier.monthlyPrice;

                return (
                  <div
                    key={tier.id}
                    className={`rounded-2xl border p-6 flex flex-col justify-between transition-colors ${
                      tier.highlight
                        ? "border-white/30 bg-[#15151A]"
                        : "border-white/[0.08] bg-[#121216]"
                    }`}
                  >
                    <div>
                      <div className="flex items-center justify-between gap-2">
                        <h3 className="text-lg font-semibold text-white">{tier.name}</h3>
                        {tier.highlight && (
                          <span className="inline-flex items-center gap-1 rounded-full bg-white text-[#09090B] px-2.5 py-0.5 text-[11px] font-semibold">
                            <Sparkles className="h-3 w-3" />
                            Önerilen
                          </span>
                        )}
                      </div>
                      <p className="mt-1 text-xs text-[#A1A1AA]">{tier.note}</p>

                      <div className="mt-6 pb-6 border-b border-white/[0.08]">
                        {displayPrice !== null ? (
                          <div className="flex items-baseline gap-1.5">
                            <span className="text-3xl font-semibold tracking-tight text-white tabular-nums">
                              {formatTl(displayPrice)} ₺
                            </span>
                            <span className="text-xs text-[#A1A1AA]">/ ay + KDV</span>
                          </div>
                        ) : (
                          <div className="text-2xl font-semibold tracking-tight text-white">
                            Özel Anlaşma
                          </div>
                        )}
                        {billingCycle === "annual" && tier.monthlyPrice !== null && (
                          <p className="mt-1 text-[11px] text-[#10B981] tabular-nums">
                            Yıllık toplam {formatTl(tier.monthlyPrice * 10)} ₺ + KDV
                          </p>
                        )}
                      </div>

                      <ul className="mt-5 space-y-2.5 text-sm text-[#D4D4D8]">
                        <li className="flex items-center gap-2.5">
                          <Check className="h-4 w-4 text-[#10B981] shrink-0" />
                          <span>{tier.companies}</span>
                        </li>
                        <li className="flex items-center gap-2.5">
                          <Check className="h-4 w-4 text-[#10B981] shrink-0" />
                          <span>{tier.ocrQuota}</span>
                        </li>
                        <li className="flex items-center gap-2.5">
                          <Check className="h-4 w-4 text-[#10B981] shrink-0" />
                          <span>Sınırsız e-Fatura ZIP ve banka ekstresi</span>
                        </li>
                        <li className="flex items-center gap-2.5">
                          <Check className="h-4 w-4 text-[#10B981] shrink-0" />
                          <span>Mizan, KDV-1/2, şifreli kasa ve risk analizi</span>
                        </li>
                      </ul>
                    </div>

                    <Link
                      href={`/basvuru?paket=${tier.id}`}
                      className={`mt-7 w-full inline-flex items-center justify-center gap-2 rounded-full py-2.5 px-4 text-sm font-semibold transition-colors ${
                        tier.highlight
                          ? "bg-white text-[#09090B] hover:bg-zinc-200"
                          : "border border-white/[0.14] bg-[#09090B] text-white hover:bg-white/[0.08]"
                      }`}
                    >
                      {tier.monthlyPrice !== null ? "Başvuru Yap" : "Teklif İste"}
                      <ArrowRight className="h-4 w-4" />
                    </Link>
                  </div>
                );
              })}
            </div>
          </div>
        </section>

        {/* FAQ */}
        <section id="sss" className="py-20 border-t border-white/[0.06] px-4 sm:px-6 bg-[#0C0C0F]">
          <div className="mx-auto max-w-3xl">
            <div className="text-center">
              <p className="text-xs uppercase tracking-widest text-[#A1A1AA]">
                Sık sorulan sorular
              </p>
              <h2 className="mt-2 text-2xl sm:text-4xl font-semibold tracking-tight text-white">
                Aklınızdaki sorulara net yanıtlar
              </h2>
            </div>

            <div className="mt-10 divide-y divide-white/[0.08] rounded-2xl border border-white/[0.08] bg-[#121216]">
              {FAQ_ITEMS.map((item, idx) => {
                const isOpen = openFaq === idx;
                return (
                  <div key={item.q}>
                    <button
                      type="button"
                      onClick={() => setOpenFaq(isOpen ? null : idx)}
                      className="w-full px-6 py-5 text-left flex items-center justify-between gap-4 hover:bg-white/[0.02] transition-colors"
                    >
                      <span className="text-sm sm:text-base font-medium text-white">
                        {item.q}
                      </span>
                      <ChevronDown
                        className={`h-4 w-4 text-[#A1A1AA] shrink-0 transition-transform ${
                          isOpen ? "rotate-180 text-white" : ""
                        }`}
                      />
                    </button>
                    {isOpen && (
                      <div className="px-6 pb-5 text-sm text-[#A1A1AA] leading-relaxed">
                        {item.a}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>

            {/* Bottom CTA Card */}
            <div className="mt-14 rounded-2xl border border-white/[0.08] bg-[#121216] p-8 sm:p-10 text-center">
              <Building2 className="h-7 w-7 text-white mx-auto" />
              <h3 className="mt-4 text-2xl font-semibold tracking-tight text-white">
                Ofisinizde yeni dönemi başlatın
              </h3>
              <p className="mt-2 text-sm text-[#A1A1AA] max-w-lg mx-auto">
                Başvurunuzu 1 dakikada iletin, aynı gün ofisinize özel panelinizi açalım
              </p>
              <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
                <Link
                  href="/basvuru"
                  className="inline-flex items-center gap-2 rounded-full bg-white hover:bg-zinc-200 px-6 py-3 text-sm font-semibold text-[#09090B] transition-colors"
                >
                  Başvuru Formuna Git
                  <ArrowRight className="h-4 w-4" />
                </Link>
                <Link
                  href="/panel"
                  className="inline-flex items-center gap-2 rounded-full border border-white/[0.12] bg-[#09090B] hover:bg-white/[0.06] px-6 py-3 text-sm font-medium text-white transition-colors"
                >
                  Üye Girişi
                </Link>
              </div>
            </div>
          </div>
        </section>
      </main>

      {/* Clean Matte Footer */}
      <footer className="border-t border-white/[0.08] bg-[#09090B] py-10 px-4 sm:px-6">
        <div className="mx-auto max-w-6xl flex flex-col sm:flex-row items-center justify-between gap-4">
          <div className="flex items-center gap-4">
            <MerdibanBrand size="sm" />
            <span className="text-xs text-[#71717A]">
              © {new Date().getFullYear()} merdiban.com.tr
            </span>
          </div>
          <div className="flex items-center gap-6 text-xs text-[#A1A1AA]">
            <Link href="/panel" className="hover:text-white transition-colors">
              SMMM Paneli
            </Link>
            <Link href="/basvuru" className="hover:text-white transition-colors">
              Başvuru
            </Link>
            <a href="#paketler" className="hover:text-white transition-colors">
              Paketler
            </a>
          </div>
        </div>
      </footer>
    </div>
  );
}
