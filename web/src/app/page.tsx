"use client";

import React, { useState } from "react";
import Link from "next/link";
import {
  ArrowRight,
  ArrowUpRight,
  Check,
  ChevronDown,
  Landmark,
  Lock,
} from "lucide-react";
import { MERDIBAN_PLANS } from "@/lib/api";

type PreviewMode = "efatura" | "banka" | "kdv" | "luca";

const FAQS = [
  {
    q: "Merdiban ismi nereden geliyor?",
    a: "Osmanlı'da 500 yıl boyunca kullanılan sistemli devlet muhasebesi usulünün adıdır",
  },
  {
    q: "Mükellef verilerimiz yurtdışına gidiyor mu?",
    a: "Hayır — tüm belgeler ve yapay zekâ fiş okuma işlemleri yalnızca Türkiye içinde çalışır, KVKK'ya tam uyumludur",
  },
  {
    q: "e-Fatura ve banka ekstreleri kotadan düşer mi?",
    a: "Hayır — e-Fatura, banka ekstresi, mizan ve Luca aktarımı tüm paketlerde sınırsızdır. Şirket başı aylık 100 belge kotası yalnızca fotoğraf ve PDF fişler içindir",
  },
  {
    q: "Üyelik süreci nasıl işliyor?",
    a: "Paketinizi seçip başvurunuzu gönderirsiniz. Onay ve ödeme doğrulaması sonrası ofis hesabınız belirlediğiniz şifreyle hemen açılır",
  },
];

export default function MerdibanLandingPage() {
  const [preview, setPreview] = useState<PreviewMode>("efatura");
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">(
    "monthly"
  );
  const [openFaq, setOpenFaq] = useState<number | null>(0);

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
            <a href="#ozellikler" className="hover:text-[#111318] transition-colors">
              Özellikler
            </a>
            <a href="#panel-onizleme" className="hover:text-[#111318] transition-colors">
              Panel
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

      {/* Hero Section — Editorial Headline + Full-Width Studio Photograph */}
      <section className="max-w-6xl mx-auto px-6 pt-32 pb-16 sm:pt-40 sm:pb-24">
        <div className="text-center max-w-3xl mx-auto">
          <p className="text-xs font-semibold uppercase tracking-[0.18em] text-[#0D7A6F] mb-4">
            merdiban.com.tr • SMMM Ofis Otomasyonu
          </p>
          <h1 className="text-4xl sm:text-6xl lg:text-[68px] font-semibold tracking-[-0.04em] leading-[1.03] text-[#111318]">
            Evrakları bırakın
            <br />
            Fişleriniz hazır olsun
          </h1>
          <p className="mt-5 text-base sm:text-lg text-neutral-600 leading-relaxed max-w-xl mx-auto">
            GİB e-Fatura paketlerini, WhatsApp fiş fotoğraflarını ve banka
            ekstrelerini saniyeler içinde yevmiye fişine çevirin — tek tıkla
            Luca&apos;ya aktarın
          </p>

          <div className="mt-8 flex flex-wrap items-center justify-center gap-3">
            <Link
              href="/basvuru"
              className="inline-flex items-center gap-2 rounded-full bg-[#111318] hover:bg-neutral-800 px-7 py-3.5 text-sm font-medium text-white shadow-[0_10px_28px_rgba(17,19,24,0.18)] transition-all hover:-translate-y-0.5"
            >
              Üyelik Başvurusu Yap
              <ArrowRight className="h-4 w-4" />
            </Link>
            <Link
              href="/panel"
              className="inline-flex items-center gap-2 rounded-full border border-neutral-300 bg-white hover:bg-neutral-50 px-7 py-3.5 text-sm font-medium text-[#111318] transition-all hover:-translate-y-0.5"
            >
              Üye Girişi
              <ArrowUpRight className="h-4 w-4 text-neutral-500" />
            </Link>
          </div>
        </div>

        {/* Studio Hero Photograph */}
        <div className="mt-14 group rounded-[28px] overflow-hidden border border-black/[0.08] bg-white shadow-[0_30px_80px_rgba(17,19,24,0.12)]">
          <div className="aspect-[16/9] w-full overflow-hidden">
            <img
              src="/images/hero-merdiban.jpg"
              alt="Merdiban SMMM çalışma masası ve ofis paneli"
              className="h-full w-full object-cover transition-transform duration-700 ease-out group-hover:scale-[1.025]"
            />
          </div>
        </div>
      </section>

      {/* Studio Visual Story Cards — Umbrel / Apple 2-Up Hardware & Workflow Showcase */}
      <section id="ozellikler" className="max-w-6xl mx-auto px-6 py-12 sm:py-20">
        <div className="max-w-2xl mb-12">
          <p className="text-xs font-semibold uppercase tracking-[0.16em] text-[#0D7A6F]">
            Gerçek Ofis Pratiği
          </p>
          <h2 className="mt-2.5 text-3xl sm:text-5xl font-semibold tracking-[-0.03em] text-[#111318]">
            Gereksiz karmaşa yok, sadece sonuç
          </h2>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
          {/* Card 1: Receipt OCR Studio Photo */}
          <div className="group rounded-[28px] bg-white border border-black/[0.07] overflow-hidden shadow-[0_12px_40px_rgba(17,19,24,0.05)] flex flex-col">
            <div className="aspect-[4/3] w-full overflow-hidden bg-neutral-100">
              <img
                src="/images/studio-ocr.jpg"
                alt="Akıllı fiş fotoğrafı okuma"
                className="h-full w-full object-cover transition-transform duration-700 ease-out group-hover:scale-[1.03]"
              />
            </div>
            <div className="p-8 flex-1 flex flex-col justify-between">
              <div>
                <span className="text-xs font-semibold uppercase tracking-[0.12em] text-[#0D7A6F]">
                  Şirket Başı Aylık 100 Fiş
                </span>
                <h3 className="mt-2 text-2xl font-semibold tracking-tight text-[#111318]">
                  WhatsApp fişini atın, %70/%30 KKEG otomatik kesilsin
                </h3>
                <p className="mt-3 text-sm text-neutral-600 leading-relaxed">
                  Akaryakıt ve binek araç fişleri fotoğrafından okunur — matrah,
                  KDV ve 950/951 nazım hesapları saniyeler içinde yevmiye fişine
                  dönüşür
                </p>
              </div>
              <div className="mt-6 pt-5 border-t border-neutral-100 flex items-center justify-between font-mono text-xs text-neutral-500">
                <span>770 + 770.99 + 191.20 + 950/951</span>
                <span className="text-[#0D7A6F] font-semibold">Tam Denk</span>
              </div>
            </div>
          </div>

          {/* Card 2: Local Vault / KVKK Hardware Render */}
          <div className="group rounded-[28px] bg-white border border-black/[0.07] overflow-hidden shadow-[0_12px_40px_rgba(17,19,24,0.05)] flex flex-col">
            <div className="aspect-[4/3] w-full overflow-hidden bg-neutral-100">
              <img
                src="/images/studio-vault.jpg"
                alt="Merdiban yerel veri kasası"
                className="h-full w-full object-cover transition-transform duration-700 ease-out group-hover:scale-[1.03]"
              />
            </div>
            <div className="p-8 flex-1 flex flex-col justify-between">
              <div>
                <span className="text-xs font-semibold uppercase tracking-[0.12em] text-[#9A7222]">
                  %100 Türkiye İçi • KVKK
                </span>
                <h3 className="mt-2 text-2xl font-semibold tracking-tight text-[#111318]">
                  Mükellef verileriniz yurtdışına çıkmaz
                </h3>
                <p className="mt-3 text-sm text-neutral-600 leading-relaxed">
                  Faturalar, banka ekstreleri ve GİB/SGK şifreleri yalnızca
                  Türkiye içindeki izole ofis alanınızda tutulur — Mali Mühür ve
                  e-Tebligat süreleri otomatik takip edilir
                </p>
              </div>
              <div className="mt-6 pt-5 border-t border-neutral-100 flex items-center justify-between text-xs text-neutral-500">
                <span>Şifreli Kasa &amp; E-Tebligat</span>
                <span className="text-[#111318] font-semibold">
                  Ofise Özel İzolasyon
                </span>
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Interactive Live Panel Preview */}
      <section id="panel-onizleme" className="max-w-6xl mx-auto px-6 py-16 sm:py-24">
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-6 mb-8">
          <div>
            <p className="text-xs font-semibold uppercase tracking-[0.16em] text-[#0D7A6F]">
              Canlı Çalışma Ekranı
            </p>
            <h2 className="mt-2 text-3xl sm:text-4xl font-semibold tracking-tight text-[#111318]">
              e-Fatura, banka ve beyanname tek yüzeyde
            </h2>
          </div>

          <div className="inline-flex flex-wrap gap-1.5 rounded-full bg-white border border-black/[0.08] p-1.5 shadow-sm self-start">
            {(
              [
                ["efatura", "e-Fatura ZIP"],
                ["banka", "Banka Ekstresi"],
                ["kdv", "KDV-1 Özeti"],
                ["luca", "Luca Aktarım"],
              ] as [PreviewMode, string][]
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                onClick={() => setPreview(id)}
                className={`rounded-full px-4 py-1.5 text-xs font-medium transition-colors ${
                  preview === id
                    ? "bg-[#111318] text-white"
                    : "text-neutral-600 hover:text-[#111318]"
                }`}
              >
                {label}
              </button>
            ))}
          </div>
        </div>

        <div className="rounded-[28px] bg-white border border-black/[0.08] shadow-[0_24px_70px_rgba(17,19,24,0.08)] overflow-hidden">
          <div className="h-12 px-5 border-b border-neutral-200/80 bg-[#FAF9F7] flex items-center justify-between text-xs text-neutral-500">
            <div className="flex items-center gap-2">
              <span className="h-2.5 w-2.5 rounded-full bg-neutral-300" />
              <span className="h-2.5 w-2.5 rounded-full bg-neutral-300" />
              <span className="h-2.5 w-2.5 rounded-full bg-neutral-300" />
            </div>
            <div className="flex items-center gap-1.5 font-mono text-[11px] text-neutral-500">
              <Lock className="h-3 w-3 text-[#0D7A6F]" />
              merdiban.com.tr/panel
            </div>
            <div className="text-[11px] font-medium text-[#0D7A6F]">
              Merdiban Paneli
            </div>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-12">
            <div className="lg:col-span-3 border-b lg:border-b-0 lg:border-r border-neutral-200/80 bg-[#FAF9F7] p-5 space-y-2 text-xs">
              <div className="text-[11px] font-semibold uppercase tracking-wider text-neutral-400 px-2 pb-1">
                Mükellefler
              </div>
              <div className="rounded-xl bg-[#111318] text-white px-3.5 py-2.5 font-medium">
                Heeps Coffee Turizm Ltd.
                <div className="text-[11px] text-neutral-400 font-mono mt-0.5">
                  6311288984 • Bilanço
                </div>
              </div>
              <div className="rounded-xl px-3.5 py-2.5 text-neutral-700 hover:bg-neutral-200/60 transition-colors">
                Seranka Metal Sanayi Ltd.
                <div className="text-[11px] text-neutral-400 font-mono mt-0.5">
                  7611095464 • Bilanço
                </div>
              </div>
              <div className="rounded-xl px-3.5 py-2.5 text-neutral-700 hover:bg-neutral-200/60 transition-colors">
                Avrasya Mekanik Ltd.
                <div className="text-[11px] text-neutral-400 font-mono mt-0.5">
                  4810058590 • Bilanço
                </div>
              </div>
            </div>

            <div className="lg:col-span-9 p-7">
              {preview === "efatura" && (
                <div className="space-y-5">
                  <div className="flex flex-wrap items-center justify-between gap-2 pb-4 border-b border-neutral-100">
                    <div>
                      <div className="text-base font-semibold text-[#111318]">
                        Ekim 2026 Toplu e-Fatura Paketi
                      </div>
                      <div className="text-xs text-neutral-500 mt-0.5">
                        secili_faturalar.zip — 76 fatura 3 saniyede işlendi, tüm
                        fişler denk
                      </div>
                    </div>
                    <span className="rounded-full bg-emerald-50 border border-emerald-200 px-3 py-1 text-xs font-medium text-emerald-800">
                      76 / 76 Hazır
                    </span>
                  </div>
                  <table className="w-full text-left text-xs border-collapse">
                    <thead>
                      <tr className="border-b border-neutral-200 text-neutral-400">
                        <th className="py-2 font-medium">Hesap</th>
                        <th className="py-2 font-medium">Açıklama</th>
                        <th className="py-2 font-medium text-right">Borç</th>
                        <th className="py-2 font-medium text-right">Alacak</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-neutral-100 font-mono">
                      <tr>
                        <td className="py-3 font-semibold">120.01</td>
                        <td className="py-3 font-sans text-neutral-700">
                          Alıcılar (7 Satış Faturası)
                        </td>
                        <td className="py-3 text-right">442.063,34</td>
                        <td className="py-3 text-right text-neutral-400">0,00</td>
                      </tr>
                      <tr>
                        <td className="py-3 font-semibold">600</td>
                        <td className="py-3 font-sans text-neutral-700">
                          Yurtiçi Satışlar (%1 ve %20)
                        </td>
                        <td className="py-3 text-right text-neutral-400">0,00</td>
                        <td className="py-3 text-right">432.792,01</td>
                      </tr>
                      <tr>
                        <td className="py-3 font-semibold">391</td>
                        <td className="py-3 font-sans text-neutral-700">
                          Hesaplanan KDV
                        </td>
                        <td className="py-3 text-right text-neutral-400">0,00</td>
                        <td className="py-3 text-right">9.271,33</td>
                      </tr>
                      <tr>
                        <td className="py-3 font-semibold text-[#0D7A6F]">191</td>
                        <td className="py-3 font-sans text-neutral-700">
                          İndirilecek KDV (69 Alış Faturası)
                        </td>
                        <td className="py-3 text-right font-semibold text-[#0D7A6F]">
                          30.997,33
                        </td>
                        <td className="py-3 text-right text-neutral-400">0,00</td>
                      </tr>
                    </tbody>
                  </table>
                </div>
              )}

              {preview === "banka" && (
                <div className="space-y-5">
                  <div className="flex flex-wrap items-center justify-between gap-2 pb-4 border-b border-neutral-100">
                    <div>
                      <div className="text-base font-semibold text-[#111318]">
                        Aylık Banka Ekstresi Fişleme
                      </div>
                      <div className="text-xs text-neutral-500 mt-0.5">
                        583 banka hareketi otomatik okundu — 32 günlük fiş
                        hazırlandı
                      </div>
                    </div>
                    <span className="rounded-full bg-emerald-50 border border-emerald-200 px-3 py-1 text-xs font-medium text-emerald-800">
                      583 Hareket
                    </span>
                  </div>
                  <div className="divide-y divide-neutral-100 text-xs">
                    <div className="py-3.5 flex justify-between">
                      <div>
                        <div className="font-semibold text-[#111318]">
                          POS Batch Tahsilatları
                        </div>
                        <div className="text-neutral-500 mt-0.5">
                          102 Bankalar ↔ 108 Diğer Hazır Değerler
                        </div>
                      </div>
                      <div className="font-mono font-semibold text-[#0D7A6F]">
                        +28.842,00 ₺
                      </div>
                    </div>
                    <div className="py-3.5 flex justify-between">
                      <div>
                        <div className="font-semibold text-[#111318]">
                          POS ve Havale Komisyonları
                        </div>
                        <div className="text-neutral-500 mt-0.5">
                          780 Finansman Giderleri
                        </div>
                      </div>
                      <div className="font-mono font-semibold text-neutral-700">
                        -597,68 ₺
                      </div>
                    </div>
                    <div className="py-3.5 flex justify-between">
                      <div>
                        <div className="font-semibold text-[#111318]">
                          Aylık Personel Maaş Ödemeleri
                        </div>
                        <div className="text-neutral-500 mt-0.5">
                          335 Personele Borçlar
                        </div>
                      </div>
                      <div className="font-mono font-semibold text-neutral-700">
                        -175.520,20 ₺
                      </div>
                    </div>
                  </div>
                </div>
              )}

              {preview === "kdv" && (
                <div className="space-y-5">
                  <div className="flex flex-wrap items-center justify-between gap-2 pb-4 border-b border-neutral-100">
                    <div>
                      <div className="text-base font-semibold text-[#111318]">
                        KDV-1 Beyanname Taslağı
                      </div>
                      <div className="text-xs text-neutral-500 mt-0.5">
                        Onaylı fişlerden otomatik hesaplanır, tek tıkla BDP XML
                        iner
                      </div>
                    </div>
                    <span className="rounded-full bg-neutral-100 px-3 py-1 text-xs font-medium text-[#111318]">
                      GİB BDP Hazır
                    </span>
                  </div>
                  <div className="grid grid-cols-1 sm:grid-cols-3 gap-4">
                    <div className="rounded-2xl bg-[#FAF9F7] border border-neutral-200/80 p-5">
                      <div className="text-xs text-neutral-500">
                        Toplam Matrah
                      </div>
                      <div className="mt-1.5 font-mono text-2xl font-semibold text-[#111318]">
                        45.000,00 ₺
                      </div>
                    </div>
                    <div className="rounded-2xl bg-[#FAF9F7] border border-neutral-200/80 p-5">
                      <div className="text-xs text-neutral-500">
                        Hesaplanan KDV
                      </div>
                      <div className="mt-1.5 font-mono text-2xl font-semibold text-[#0D7A6F]">
                        9.000,00 ₺
                      </div>
                    </div>
                    <div className="rounded-2xl bg-[#FAF9F7] border border-neutral-200/80 p-5">
                      <div className="text-xs text-neutral-500">
                        Devreden KDV
                      </div>
                      <div className="mt-1.5 font-mono text-2xl font-semibold text-[#111318]">
                        42.041,76 ₺
                      </div>
                    </div>
                  </div>
                </div>
              )}

              {preview === "luca" && (
                <div className="space-y-5">
                  <div className="flex flex-wrap items-center justify-between gap-2 pb-4 border-b border-neutral-100">
                    <div>
                      <div className="text-base font-semibold text-[#111318]">
                        Luca Delta Aktarım
                      </div>
                      <div className="text-xs text-neutral-500 mt-0.5">
                        Daha önce aktarılan fişleri tekrar etmez, sadece yeni
                        onaylananları indirir
                      </div>
                    </div>
                    <span className="rounded-full bg-emerald-50 border border-emerald-200 px-3 py-1 text-xs font-medium text-emerald-800">
                      Mükerrer Kayıt Yok
                    </span>
                  </div>
                  <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 text-xs">
                    <div className="rounded-2xl bg-[#FAF9F7] border border-neutral-200/80 p-5">
                      <div className="font-semibold text-[#111318]">
                        Bilanço Defteri (.xlsx / .csv)
                      </div>
                      <p className="mt-1.5 text-neutral-600 leading-relaxed">
                        Mükellefin kendi Luca hesap planıyla eşleşir, tek tıkla
                        içe aktarılır
                      </p>
                    </div>
                    <div className="rounded-2xl bg-[#FAF9F7] border border-neutral-200/80 p-5">
                      <div className="font-semibold text-[#111318]">
                        İşletme ve Serbest Meslek
                      </div>
                      <p className="mt-1.5 text-neutral-600 leading-relaxed">
                        Defter-Beyan kategorilerine uygun Luca İşletme CSV
                        dosyası anında hazırlanır
                      </p>
                    </div>
                  </div>
                </div>
              )}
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
              e-Fatura, banka ekstresi, mizan ve Luca aktarımı sınırsız — fiş
              okuma kotası her şirket için aylık 100 belge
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
                      <span>Luca Aktarım, KDV-1/2 ve Mizan</span>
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
