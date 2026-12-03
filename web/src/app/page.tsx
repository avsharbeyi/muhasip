"use client";

import React, { useState } from "react";
import Link from "next/link";
import {
  ArrowRight,
  Check,
  ChevronDown,
  Landmark,
  Lock,
} from "lucide-react";
import { MERDIBAN_PLANS } from "@/lib/api";

type PreviewMode = "efatura" | "fis" | "banka" | "kdv";

const FAQS = [
  {
    q: "Merdiban ismi nereden geliyor?",
    a: "Osmanlı'da 500 yıl boyunca kullanılan sistemli devlet muhasebesi usulünün adıdır",
  },
  {
    q: "Mükellef verilerimiz yurtdışına gidiyor mu?",
    a: "Hayır — tüm evraklar ve fiş okuma işlemleri yalnızca Türkiye içinde işlenir",
  },
  {
    q: "e-Fatura ve banka ekstreleri kotadan düşer mi?",
    a: "Hayır — e-Fatura, banka ekstresi, mizan ve Luca aktarımı tüm paketlerde sınırsızdır. Şirket başı aylık 100 belge kotası yalnızca fotoğraf ve PDF fişler içindir",
  },
  {
    q: "Üyelik nasıl açılıyor?",
    a: "Paketinizi seçip başvurunuzu gönderirsiniz. Onay ve ödeme sonrası ofis hesabınız belirlediğiniz şifreyle hemen açılır",
  },
];

export default function MerdibanLandingPage() {
  const [preview, setPreview] = useState<PreviewMode>("efatura");
  const [billingCycle, setBillingCycle] = useState<"monthly" | "annual">(
    "monthly"
  );
  const [openFaq, setOpenFaq] = useState<number | null>(0);

  return (
    <div className="min-h-screen bg-[#FAF9F6] text-[#111318]">
      {/* Clean Solid Navigation */}
      <header className="sticky top-0 z-50 bg-[#FAF9F6]/90 backdrop-blur-md border-b border-neutral-200/80">
        <div className="max-w-6xl mx-auto px-6 h-16 flex items-center justify-between gap-6">
          <Link href="/" className="flex items-center gap-2.5">
            <span className="h-8 w-8 rounded-lg bg-[#111318] text-white flex items-center justify-center">
              <Landmark className="h-4 w-4" />
            </span>
            <span className="text-[15px] font-semibold tracking-tight text-[#111318]">
              Merdiban
            </span>
          </Link>

          <nav className="hidden md:flex items-center gap-7 text-[13px] font-medium text-neutral-600">
            <a href="#urun" className="hover:text-[#111318] transition-colors">
              Ürün
            </a>
            <a href="#nasil" className="hover:text-[#111318] transition-colors">
              Süreç
            </a>
            <a
              href="#paketler"
              className="hover:text-[#111318] transition-colors"
            >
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
              className="rounded-lg px-3.5 py-2 text-[13px] font-medium text-neutral-700 hover:bg-neutral-200/60 transition-colors"
            >
              Üye Girişi
            </Link>
            <Link
              href="/basvuru"
              className="rounded-lg bg-[#111318] hover:bg-neutral-800 px-4 py-2 text-[13px] font-medium text-white transition-colors"
            >
              Başvuru Yap
            </Link>
          </div>
        </div>
      </header>

      {/* Hero — Clean Editorial Typography + Real App Frame */}
      <section className="max-w-6xl mx-auto px-6 pt-16 pb-20 sm:pt-24 sm:pb-28">
        <div className="max-w-3xl">
          <p className="text-xs font-semibold uppercase tracking-[0.14em] text-[#0D7A6F] mb-4">
            SMMM Ofis Otomasyonu
          </p>
          <h1 className="text-4xl sm:text-6xl font-semibold tracking-[-0.035em] leading-[1.06] text-[#111318]">
            Evrakları yükleyin,
            <br />
            yevmiye fişleriniz hazır olsun
          </h1>
          <p className="mt-5 text-base sm:text-lg text-neutral-600 leading-relaxed max-w-2xl">
            GİB e-Fatura paketlerini, WhatsApp fiş fotoğraflarını ve banka
            ekstrelerini saniyeler içinde yevmiye fişine çevirir, tek tıkla
            Luca&apos;ya ve KDV beyannamesine hazırlar
          </p>

          <div className="mt-8 flex flex-wrap items-center gap-3">
            <Link
              href="/basvuru"
              className="inline-flex items-center gap-2 rounded-lg bg-[#111318] hover:bg-neutral-800 px-6 py-3 text-sm font-medium text-white transition-colors"
            >
              Üyelik Başvurusu Yap
              <ArrowRight className="h-4 w-4" />
            </Link>
            <Link
              href="/panel"
              className="inline-flex items-center gap-2 rounded-lg border border-neutral-300 bg-white hover:bg-neutral-50 px-6 py-3 text-sm font-medium text-[#111318] transition-colors"
            >
              Üye Girişi
            </Link>
          </div>
        </div>

        {/* Real Product UI Window — Zero Gradients, True Software Frame */}
        <div id="urun" className="mt-14">
          <div className="flex flex-wrap items-center gap-2 mb-4">
            {(
              [
                ["efatura", "e-Fatura ZIP"],
                ["fis", "Fiş Fotoğrafı"],
                ["banka", "Banka Ekstresi"],
                ["kdv", "KDV-1 Özeti"],
              ] as [PreviewMode, string][]
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                onClick={() => setPreview(id)}
                className={`rounded-lg px-3.5 py-2 text-xs font-medium transition-colors border ${
                  preview === id
                    ? "bg-[#111318] text-white border-[#111318]"
                    : "bg-white text-neutral-600 border-neutral-200 hover:border-neutral-300 hover:text-[#111318]"
                }`}
              >
                {label}
              </button>
            ))}
          </div>

          <div className="rounded-2xl bg-white border border-neutral-200 shadow-[0_20px_50px_rgba(17,19,24,0.06)] overflow-hidden">
            {/* App Top Bar */}
            <div className="h-11 px-4 border-b border-neutral-200 bg-neutral-50 flex items-center justify-between text-xs text-neutral-500">
              <div className="flex items-center gap-2 font-medium text-neutral-700">
                <Landmark className="h-3.5 w-3.5 text-[#0D7A6F]" />
                <span>Merdiban Ofis Paneli</span>
              </div>
              <div className="flex items-center gap-1.5 font-mono text-[11px] text-neutral-500">
                <Lock className="h-3 w-3 text-[#0D7A6F]" />
                merdiban.com.tr/panel
              </div>
            </div>

            {/* App Body: Sidebar + Real Working Table */}
            <div className="grid grid-cols-1 lg:grid-cols-12">
              <div className="lg:col-span-3 border-b lg:border-b-0 lg:border-r border-neutral-200 bg-[#FBFBF9] p-4 space-y-1.5 text-xs">
                <div className="text-[11px] font-semibold uppercase tracking-wider text-neutral-400 px-2 pb-1">
                  Mükellefler
                </div>
                <div className="rounded-lg bg-[#111318] text-white px-3 py-2 font-medium">
                  Heeps Coffee Turizm Ltd.
                  <div className="text-[11px] text-neutral-400 font-mono mt-0.5">
                    6311288984 • Bilanço
                  </div>
                </div>
                <div className="rounded-lg px-3 py-2 text-neutral-700 hover:bg-neutral-100">
                  Seranka Metal Sanayi Ltd.
                  <div className="text-[11px] text-neutral-400 font-mono mt-0.5">
                    7611095464 • Bilanço
                  </div>
                </div>
                <div className="rounded-lg px-3 py-2 text-neutral-700 hover:bg-neutral-100">
                  Avrasya Mekanik Ltd.
                  <div className="text-[11px] text-neutral-400 font-mono mt-0.5">
                    4810058590 • Bilanço
                  </div>
                </div>
              </div>

              <div className="lg:col-span-9 p-6">
                {preview === "efatura" && (
                  <div className="space-y-4">
                    <div className="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-neutral-100">
                      <div>
                        <div className="text-sm font-semibold text-[#111318]">
                          Ekim 2026 Toplu e-Fatura Aktarımı
                        </div>
                        <div className="text-xs text-neutral-500 mt-0.5">
                          secili_faturalar.zip — 76 fatura işlendi, tüm fişler
                          denk
                        </div>
                      </div>
                      <span className="rounded-md bg-emerald-50 border border-emerald-200 px-2.5 py-1 text-xs font-medium text-emerald-800">
                        Luca&apos;ya Hazır
                      </span>
                    </div>

                    <table className="w-full text-left text-xs border-collapse">
                      <thead>
                        <tr className="border-b border-neutral-200 text-neutral-500">
                          <th className="py-2 font-medium">Hesap</th>
                          <th className="py-2 font-medium">Açıklama</th>
                          <th className="py-2 font-medium text-right">Borç</th>
                          <th className="py-2 font-medium text-right">
                            Alacak
                          </th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-neutral-100 font-mono">
                        <tr>
                          <td className="py-2.5 text-[#111318] font-semibold">
                            120.01
                          </td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            Alıcılar (7 Satış Faturası)
                          </td>
                          <td className="py-2.5 text-right">442.063,34</td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                        </tr>
                        <tr>
                          <td className="py-2.5 text-[#111318] font-semibold">
                            600
                          </td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            Yurtiçi Satışlar (%1 ve %20)
                          </td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                          <td className="py-2.5 text-right">432.792,01</td>
                        </tr>
                        <tr>
                          <td className="py-2.5 text-[#111318] font-semibold">
                            391
                          </td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            Hesaplanan KDV
                          </td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                          <td className="py-2.5 text-right">9.271,33</td>
                        </tr>
                        <tr>
                          <td className="py-2.5 text-[#0D7A6F] font-semibold">
                            191
                          </td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            İndirilecek KDV (69 Alış Faturası)
                          </td>
                          <td className="py-2.5 text-right text-[#0D7A6F] font-semibold">
                            30.997,33
                          </td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>
                )}

                {preview === "fis" && (
                  <div className="space-y-4">
                    <div className="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-neutral-100">
                      <div>
                        <div className="text-sm font-semibold text-[#111318]">
                          OPET Petrolcülük A.Ş. — Akaryakıt Fişi
                        </div>
                        <div className="text-xs text-neutral-500 mt-0.5">
                          Binek araç %70 gider / %30 KKEG ve 950/951 nazım
                          otomatik ayrıldı
                        </div>
                      </div>
                      <span className="rounded-md bg-neutral-100 border border-neutral-200 px-2.5 py-1 font-mono text-xs font-semibold text-[#111318]">
                        2.400,00 ₺
                      </span>
                    </div>

                    <table className="w-full text-left text-xs border-collapse">
                      <thead>
                        <tr className="border-b border-neutral-200 text-neutral-500">
                          <th className="py-2 font-medium">Hesap</th>
                          <th className="py-2 font-medium">Açıklama</th>
                          <th className="py-2 font-medium text-right">Borç</th>
                          <th className="py-2 font-medium text-right">
                            Alacak
                          </th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-neutral-100 font-mono">
                        <tr>
                          <td className="py-2.5 font-semibold">770</td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            Akaryakıt Gideri (%70)
                          </td>
                          <td className="py-2.5 text-right">1.400,00</td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                        </tr>
                        <tr>
                          <td className="py-2.5 font-semibold text-amber-700">
                            770.99
                          </td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            KKEG Matrah + KKEG KDV (%30)
                          </td>
                          <td className="py-2.5 text-right text-amber-700">
                            720,00
                          </td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                        </tr>
                        <tr>
                          <td className="py-2.5 font-semibold text-[#0D7A6F]">
                            191.20
                          </td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            İndirilecek KDV (%70)
                          </td>
                          <td className="py-2.5 text-right">280,00</td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                        </tr>
                        <tr>
                          <td className="py-2.5 text-neutral-500">
                            950 / 951
                          </td>
                          <td className="py-2.5 font-sans text-neutral-500">
                            KKEG Nazım Hesaplar
                          </td>
                          <td className="py-2.5 text-right text-neutral-500">
                            720,00
                          </td>
                          <td className="py-2.5 text-right text-neutral-500">
                            720,00
                          </td>
                        </tr>
                        <tr>
                          <td className="py-2.5 font-semibold">100.01</td>
                          <td className="py-2.5 font-sans text-neutral-700">
                            Merkez Kasa
                          </td>
                          <td className="py-2.5 text-right text-neutral-400">
                            0,00
                          </td>
                          <td className="py-2.5 text-right font-semibold">
                            2.400,00
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>
                )}

                {preview === "banka" && (
                  <div className="space-y-4">
                    <div className="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-neutral-100">
                      <div>
                        <div className="text-sm font-semibold text-[#111318]">
                          Ekim 2026 Banka Ekstresi
                        </div>
                        <div className="text-xs text-neutral-500 mt-0.5">
                          583 hareket okundu — 32 günlük yevmiye fişi oluşturuldu
                        </div>
                      </div>
                      <span className="rounded-md bg-emerald-50 border border-emerald-200 px-2.5 py-1 text-xs font-medium text-emerald-800">
                        583 / 583 Eşleşti
                      </span>
                    </div>

                    <div className="divide-y divide-neutral-100 text-xs">
                      <div className="py-3 flex justify-between">
                        <div>
                          <div className="font-medium text-[#111318]">
                            POS Batch Tahsilatları
                          </div>
                          <div className="text-neutral-500">
                            102 Bankalar ↔ 108 Diğer Hazır Değerler
                          </div>
                        </div>
                        <div className="font-mono font-semibold text-[#0D7A6F]">
                          +28.842,00 ₺
                        </div>
                      </div>
                      <div className="py-3 flex justify-between">
                        <div>
                          <div className="font-medium text-[#111318]">
                            POS ve Havale Komisyonları
                          </div>
                          <div className="text-neutral-500">
                            780 Finansman Giderleri
                          </div>
                        </div>
                        <div className="font-mono font-semibold text-neutral-700">
                          -597,68 ₺
                        </div>
                      </div>
                      <div className="py-3 flex justify-between">
                        <div>
                          <div className="font-medium text-[#111318]">
                            Aylık Personel Maaş Ödemeleri
                          </div>
                          <div className="text-neutral-500">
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
                  <div className="space-y-4">
                    <div className="flex flex-wrap items-center justify-between gap-2 pb-3 border-b border-neutral-100">
                      <div>
                        <div className="text-sm font-semibold text-[#111318]">
                          KDV-1 Beyanname Özeti — Eylül 2026
                        </div>
                        <div className="text-xs text-neutral-500 mt-0.5">
                          Onaylı fişlerden otomatik hesaplandı, BDP XML indirmeye
                          hazır
                        </div>
                      </div>
                      <span className="rounded-md bg-neutral-100 border border-neutral-200 px-2.5 py-1 text-xs font-medium text-[#111318]">
                        GİB BDP XML
                      </span>
                    </div>

                    <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
                      <div className="rounded-xl border border-neutral-200 p-4">
                        <div className="text-xs text-neutral-500">
                          Toplam Matrah
                        </div>
                        <div className="mt-1 font-mono text-xl font-semibold text-[#111318]">
                          45.000,00 ₺
                        </div>
                      </div>
                      <div className="rounded-xl border border-neutral-200 p-4">
                        <div className="text-xs text-neutral-500">
                          Hesaplanan KDV
                        </div>
                        <div className="mt-1 font-mono text-xl font-semibold text-[#0D7A6F]">
                          9.000,00 ₺
                        </div>
                      </div>
                      <div className="rounded-xl border border-neutral-200 p-4">
                        <div className="text-xs text-neutral-500">
                          Sonraki Döneme Devreden
                        </div>
                        <div className="mt-1 font-mono text-xl font-semibold text-[#111318]">
                          42.041,76 ₺
                        </div>
                      </div>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>
        </div>
      </section>

      {/* Capabilities — Clean 3-Column Editorial List (No Cluttered Cards) */}
      <section className="border-y border-neutral-200 bg-white py-20">
        <div className="max-w-6xl mx-auto px-6">
          <div className="max-w-xl mb-14">
            <p className="text-xs font-semibold uppercase tracking-[0.14em] text-[#0D7A6F]">
              Neler Yapar
            </p>
            <h2 className="mt-2 text-2xl sm:text-3xl font-semibold tracking-tight text-[#111318]">
              SMMM ofisindeki tekrar eden işlerin tamamını tek yerde toplar
            </h2>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-x-10 gap-y-10">
            <div>
              <h3 className="text-base font-semibold text-[#111318]">
                Toplu e-Fatura ZIP
              </h3>
              <p className="mt-2 text-sm text-neutral-600 leading-relaxed">
                GİB&apos;den indirdiğiniz fatura paketlerini açmadan yükleyin —
                alış ve satış faturaları anında denk yevmiye fişine dönüşsün
              </p>
            </div>
            <div>
              <h3 className="text-base font-semibold text-[#111318]">
                Fiş ve Fatura Fotoğrafı Okuma
              </h3>
              <p className="mt-2 text-sm text-neutral-600 leading-relaxed">
                WhatsApp&apos;tan gelen fişleri yükleyin — her şirket için aylık
                100 belge kotasıyla otomatik okunup %70/%30 KKEG ayrımı yapılsın
              </p>
            </div>
            <div>
              <h3 className="text-base font-semibold text-[#111318]">
                Banka Ekstresi Fişleme
              </h3>
              <p className="mt-2 text-sm text-neutral-600 leading-relaxed">
                Bankadan inen ham Excel ekstrelerini tek seferde okuyup günlük
                banka fişlerini ve komisyon kayıtlarını oluşturun
              </p>
            </div>
            <div>
              <h3 className="text-base font-semibold text-[#111318]">
                Luca Aktarım ve KDV-1 / KDV-2
              </h3>
              <p className="mt-2 text-sm text-neutral-600 leading-relaxed">
                Yalnızca yeni onayladığınız fişleri Luca formatında indirin,
                KDV-1 ve KDV-2 beyanname dosyalarını tek tıkla hazırlayın
              </p>
            </div>
            <div>
              <h3 className="text-base font-semibold text-[#111318]">
                Mizan, KDV İade ve Vergi Analizi
              </h3>
              <p className="mt-2 text-sm text-neutral-600 leading-relaxed">
                Negatif kasa uyarıları, KDV İade listeleri, Adat risk kontrolü
                ve Şahıs vs. Limited karşılaştırması elinizin altında
              </p>
            </div>
            <div>
              <h3 className="text-base font-semibold text-[#111318]">
                Şifreli Kasa ve E-Tebligat
              </h3>
              <p className="mt-2 text-sm text-neutral-600 leading-relaxed">
                Mükellef GİB/SGK şifrelerini, Mali Mühür tarihlerini ve
                e-Tebligat sürelerini tek yerden güvenle takip edin
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Single Solid Dark Contrast Band — Onboarding Steps */}
      <section id="nasil" className="bg-[#111318] text-white py-20">
        <div className="max-w-6xl mx-auto px-6">
          <div className="flex flex-col md:flex-row md:items-end justify-between gap-4 mb-12">
            <div>
              <p className="text-xs font-semibold uppercase tracking-[0.14em] text-[#4FD1C5]">
                Üyelik Süreci
              </p>
              <h2 className="mt-2 text-2xl sm:text-3xl font-semibold tracking-tight">
                3 adımda ofisiniz aktif olur
              </h2>
            </div>
            <Link
              href="/basvuru?takip=1"
              className="text-xs font-medium text-neutral-300 hover:text-white underline underline-offset-4"
            >
              Mevcut başvuruyu takip et
            </Link>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-8 border-t border-white/10 pt-10">
            <div>
              <div className="font-mono text-xs text-neutral-400 mb-3">01</div>
              <h3 className="text-base font-semibold">Başvuru Formu</h3>
              <p className="mt-2 text-sm text-neutral-400 leading-relaxed">
                Ofisinize uygun paketi seçip temel ofis bilgilerinizi ve panel
                şifrenizi belirleyin
              </p>
            </div>
            <div>
              <div className="font-mono text-xs text-neutral-400 mb-3">02</div>
              <h3 className="text-base font-semibold">Onay ve Ödeme</h3>
              <p className="mt-2 text-sm text-neutral-400 leading-relaxed">
                Başvurunuz onaylandığında takip kodunuzla ödeme referansınız ve
                IBAN bilgisi açılır
              </p>
            </div>
            <div>
              <div className="font-mono text-xs text-neutral-400 mb-3">03</div>
              <h3 className="text-base font-semibold">Sisteme Giriş</h3>
              <p className="mt-2 text-sm text-neutral-400 leading-relaxed">
                Ödeme doğrulandığı anda ofis hesabınız açılır ve belirlediğiniz
                şifreyle giriş yaparsınız
              </p>
            </div>
          </div>
        </div>
      </section>

      {/* Pricing — Clean 6-Tier Grid */}
      <section id="paketler" className="max-w-6xl mx-auto px-6 py-24">
        <div className="flex flex-col md:flex-row md:items-end justify-between gap-6 mb-12">
          <div>
            <p className="text-xs font-semibold uppercase tracking-[0.14em] text-[#0D7A6F]">
              Paketler
            </p>
            <h2 className="mt-2 text-3xl sm:text-4xl font-semibold tracking-tight text-[#111318]">
              Mükellef sayınıza göre şeffaf paketler
            </h2>
            <p className="mt-2 text-sm text-neutral-600">
              e-Fatura, banka ekstresi, mizan ve Luca aktarımı sınırsız — fiş
              okuma kotası her şirket için aylık 100 belge
            </p>
          </div>

          <div className="inline-flex rounded-lg border border-neutral-300 bg-white p-1 self-start">
            <button
              type="button"
              onClick={() => setBillingCycle("monthly")}
              className={`rounded-md px-4 py-1.5 text-xs font-medium transition-colors ${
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
              className={`rounded-md px-4 py-1.5 text-xs font-medium transition-colors ${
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
                className={`rounded-2xl p-6 flex flex-col justify-between border transition-colors ${
                  isPopular
                    ? "bg-[#111318] text-white border-[#111318]"
                    : "bg-white text-[#111318] border-neutral-200 hover:border-neutral-300"
                }`}
              >
                <div>
                  <div className="flex items-center justify-between gap-2">
                    <h3 className="text-base font-semibold">{plan.name}</h3>
                    {isPopular && (
                      <span className="rounded bg-white/15 px-2 py-0.5 text-[11px] font-medium text-white">
                        En Çok Tercih Edilen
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
                  className={`mt-7 w-full inline-flex items-center justify-center gap-2 rounded-lg px-4 py-2.5 text-xs font-medium transition-colors ${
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
        <div className="border-t border-neutral-200 divide-y divide-neutral-200">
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
      <footer className="border-t border-neutral-200 bg-white py-10">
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
