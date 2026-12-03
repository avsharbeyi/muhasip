import React from "react";
import {
  AbsoluteFill,
  Img,
  Sequence,
  interpolate,
  spring,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";

const FONT =
  "'Inter', 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif";
const MONO = "'JetBrains Mono', 'Consolas', monospace";

const FadeSlide: React.FC<{
  children: React.ReactNode;
  delay?: number;
  y?: number;
}> = ({ children, delay = 0, y = 36 }) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();
  const p = spring({
    frame: Math.max(0, frame - delay),
    fps,
    config: { damping: 18, stiffness: 110 },
  });
  return (
    <div
      style={{
        opacity: p,
        transform: `translateY(${(1 - p) * y}px)`,
      }}
    >
      {children}
    </div>
  );
};

/* ---------- SCENE 1: OPENING (0:00 - 0:14 = 420f) ---------- */
const OpeningScene: React.FC = () => {
  const frame = useCurrentFrame();
  const fadeOut = interpolate(frame, [385, 420], [1, 0], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const lineW = interpolate(frame, [20, 70], [0, 220], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  return (
    <AbsoluteFill
      style={{
        backgroundColor: "#111318",
        color: "#FFFFFF",
        fontFamily: FONT,
        justifyContent: "center",
        alignItems: "center",
        opacity: fadeOut,
        padding: 120,
      }}
    >
      <div style={{ textAlign: "center", maxWidth: 1320 }}>
        <FadeSlide delay={6}>
          <div
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: 14,
              padding: "10px 26px",
              borderRadius: 999,
              border: "1px solid rgba(255,255,255,0.16)",
              backgroundColor: "rgba(255,255,255,0.05)",
              fontSize: 22,
              letterSpacing: "0.18em",
              textTransform: "uppercase",
              color: "#4FD1C5",
              fontWeight: 600,
              marginBottom: 42,
            }}
          >
            merdiban.com.tr • SMMM Ofis Otomasyonu
          </div>
        </FadeSlide>

        <FadeSlide delay={18}>
          <div
            style={{
              fontSize: 104,
              fontWeight: 700,
              letterSpacing: "-0.04em",
              lineHeight: 1.04,
              color: "#FFFFFF",
            }}
          >
            Günlerce süren mesai
            <br />
            <span style={{ color: "#E6C77E" }}>dakikalara iniyor</span>
          </div>
        </FadeSlide>

        <div
          style={{
            height: 3,
            width: lineW,
            backgroundColor: "#0D9488",
            margin: "44px auto",
            borderRadius: 4,
          }}
        />

        <FadeSlide delay={34}>
          <div
            style={{
              fontSize: 34,
              color: "#A1A8B3",
              lineHeight: 1.45,
              maxWidth: 1020,
              margin: "0 auto",
            }}
          >
            500 yıllık Merdiban muhasebe geleneği, modern ofis hızında
          </div>
        </FadeSlide>
      </div>
    </AbsoluteFill>
  );
};

/* ---------- REUSABLE REAL SCREENSHOT SHOWCASE SCENE ---------- */
const ScreenshotScene: React.FC<{
  step: string;
  tag: string;
  title: string;
  subtitle: string;
  image: string;
  statValue: string;
  statLabel: string;
  duration: number;
  dark?: boolean;
}> = ({
  step,
  tag,
  title,
  subtitle,
  image,
  statValue,
  statLabel,
  duration,
  dark = false,
}) => {
  const frame = useCurrentFrame();
  const fadeIn = interpolate(frame, [0, 22], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const fadeOut = interpolate(frame, [duration - 25, duration], [1, 0], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const imgScale = interpolate(frame, [0, duration], [1.0, 1.06], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const bg = dark ? "#111318" : "#F5F5F2";
  const fg = dark ? "#FFFFFF" : "#111318";
  const sub = dark ? "#A1A8B3" : "#52525B";
  const border = dark ? "rgba(255,255,255,0.12)" : "rgba(17,19,24,0.1)";

  return (
    <AbsoluteFill
      style={{
        backgroundColor: bg,
        color: fg,
        fontFamily: FONT,
        opacity: Math.min(fadeIn, fadeOut),
        padding: "64px 80px",
        display: "flex",
        flexDirection: "row",
        gap: 56,
        alignItems: "center",
      }}
    >
      {/* Left Narrative Column */}
      <div style={{ width: 620, flexShrink: 0 }}>
        <FadeSlide delay={6}>
          <div
            style={{
              display: "flex",
              alignItems: "center",
              gap: 14,
              marginBottom: 24,
            }}
          >
            <span
              style={{
                fontFamily: MONO,
                fontSize: 20,
                fontWeight: 700,
                color: dark ? "#E6C77E" : "#0D7A6F",
              }}
            >
              {step}
            </span>
            <span
              style={{
                fontSize: 18,
                fontWeight: 600,
                letterSpacing: "0.14em",
                textTransform: "uppercase",
                color: dark ? "#4FD1C5" : "#0D7A6F",
              }}
            >
              {tag}
            </span>
          </div>
        </FadeSlide>

        <FadeSlide delay={14}>
          <div
            style={{
              fontSize: 54,
              fontWeight: 700,
              letterSpacing: "-0.03em",
              lineHeight: 1.08,
            }}
          >
            {title}
          </div>
        </FadeSlide>

        <FadeSlide delay={24}>
          <div
            style={{
              marginTop: 26,
              fontSize: 24,
              color: sub,
              lineHeight: 1.5,
            }}
          >
            {subtitle}
          </div>
        </FadeSlide>

        <FadeSlide delay={34}>
          <div
            style={{
              marginTop: 42,
              padding: "24px 30px",
              borderRadius: 20,
              border: `1px solid ${border}`,
              backgroundColor: dark ? "rgba(255,255,255,0.04)" : "#FFFFFF",
              display: "inline-block",
            }}
          >
            <div
              style={{
                fontFamily: MONO,
                fontSize: 44,
                fontWeight: 700,
                color: dark ? "#E6C77E" : "#0D7A6F",
              }}
            >
              {statValue}
            </div>
            <div style={{ fontSize: 18, color: sub, marginTop: 4 }}>
              {statLabel}
            </div>
          </div>
        </FadeSlide>
      </div>

      {/* Right Real Merdiban Screenshot Frame */}
      <div
        style={{
          flex: 1,
          borderRadius: 24,
          overflow: "hidden",
          border: `1px solid ${border}`,
          boxShadow: "0 34px 90px rgba(0,0,0,0.22)",
          backgroundColor: "#FFFFFF",
        }}
      >
        <div
          style={{
            height: 44,
            backgroundColor: "#FAF9F7",
            borderBottom: "1px solid #E5E7EB",
            padding: "0 20px",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            fontSize: 15,
            color: "#6B7280",
            fontFamily: MONO,
          }}
        >
          <span>● ● ●</span>
          <span>merdiban.com.tr/panel</span>
          <span style={{ color: "#0D7A6F", fontWeight: 600 }}>CANLI</span>
        </div>
        <div style={{ overflow: "hidden", width: "100%", height: 700 }}>
          <Img
            src={staticFile(image)}
            style={{
              width: "100%",
              height: "100%",
              objectFit: "cover",
              objectPosition: "top left",
              transform: `scale(${imgScale})`,
            }}
          />
        </div>
      </div>
    </AbsoluteFill>
  );
};

/* ---------- SCENE 3: LIVE OCR RECEIPT BREAKDOWN (0:32 - 0:50 = 540f) ---------- */
const OcrBreakdownScene: React.FC = () => {
  const frame = useCurrentFrame();
  const fadeIn = interpolate(frame, [0, 20], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const fadeOut = interpolate(frame, [515, 540], [1, 0], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const rows = [
    { code: "770", desc: "Akaryakıt Gideri (%70)", debit: "1.400,00", credit: "0,00", accent: "#4FD1C5" },
    { code: "770.99", desc: "KKEG Matrah + KKEG KDV (%30)", debit: "720,00", credit: "0,00", accent: "#E6C77E" },
    { code: "191.20", desc: "İndirilecek KDV (%70)", debit: "280,00", credit: "0,00", accent: "#4FD1C5" },
    { code: "950 / 951", desc: "KKEG Nazım Hesaplar", debit: "720,00", credit: "720,00", accent: "#A1A8B3" },
    { code: "100.01", desc: "Merkez Kasa", debit: "0,00", credit: "2.400,00", accent: "#FFFFFF" },
  ];

  return (
    <AbsoluteFill
      style={{
        backgroundColor: "#111318",
        color: "#FFFFFF",
        fontFamily: FONT,
        opacity: Math.min(fadeIn, fadeOut),
        padding: "80px 100px",
        justifyContent: "center",
      }}
    >
      <div style={{ display: "flex", gap: 70, alignItems: "center" }}>
        <div style={{ width: 640 }}>
          <FadeSlide delay={6}>
            <div
              style={{
                fontSize: 18,
                fontWeight: 600,
                letterSpacing: "0.16em",
                textTransform: "uppercase",
                color: "#E6C77E",
                marginBottom: 18,
              }}
            >
              02 • WhatsApp Fiş Fotoğrafı Okuma
            </div>
          </FadeSlide>
          <FadeSlide delay={14}>
            <div
              style={{
                fontSize: 56,
                fontWeight: 700,
                letterSpacing: "-0.03em",
                lineHeight: 1.08,
              }}
            >
              Fotoğrafı yükleyin, %70/%30 KKEG otomatik kesilsin
            </div>
          </FadeSlide>
          <FadeSlide delay={24}>
            <div
              style={{
                marginTop: 26,
                fontSize: 25,
                color: "#A1A8B3",
                lineHeight: 1.5,
              }}
            >
              Binek araç yakıt ve bakım fişlerinde gider, KKEG, KDV ve 950/951
              nazım hesapları saniyeler içinde tam denk fişe dönüşür
            </div>
          </FadeSlide>
          <FadeSlide delay={34}>
            <div
              style={{
                marginTop: 36,
                display: "inline-block",
                padding: "16px 26px",
                borderRadius: 14,
                border: "1px solid rgba(79,209,197,0.35)",
                backgroundColor: "rgba(79,209,197,0.08)",
                fontSize: 22,
                color: "#4FD1C5",
                fontWeight: 600,
              }}
            >
              Her şirket için aylık 100 fiş okuma kotası
            </div>
          </FadeSlide>
        </div>

        <div
          style={{
            flex: 1,
            backgroundColor: "#181C24",
            borderRadius: 26,
            border: "1px solid rgba(255,255,255,0.12)",
            padding: 40,
          }}
        >
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              paddingBottom: 22,
              borderBottom: "1px solid rgba(255,255,255,0.1)",
              marginBottom: 22,
              fontSize: 22,
            }}
          >
            <span style={{ fontWeight: 600 }}>OPET Akaryakıt Fişi #0100</span>
            <span style={{ fontFamily: MONO, color: "#E6C77E", fontWeight: 700 }}>
              2.400,00 ₺
            </span>
          </div>

          <div style={{ display: "flex", flexDirection: "column", gap: 16 }}>
            {rows.map((r, i) => (
              <FadeSlide key={r.code} delay={36 + i * 18} y={20}>
                <div
                  style={{
                    display: "flex",
                    alignItems: "center",
                    justifyContent: "space-between",
                    padding: "16px 22px",
                    borderRadius: 14,
                    backgroundColor: "rgba(255,255,255,0.04)",
                    fontSize: 21,
                  }}
                >
                  <div style={{ display: "flex", gap: 20, alignItems: "center" }}>
                    <span
                      style={{
                        fontFamily: MONO,
                        fontWeight: 700,
                        color: r.accent,
                        width: 118,
                      }}
                    >
                      {r.code}
                    </span>
                    <span style={{ color: "#E2E8F0" }}>{r.desc}</span>
                  </div>
                  <div style={{ fontFamily: MONO, fontWeight: 600 }}>
                    {r.debit !== "0,00" ? `${r.debit} B` : `${r.credit} A`}
                  </div>
                </div>
              </FadeSlide>
            ))}
          </div>
        </div>
      </div>
    </AbsoluteFill>
  );
};

/* ---------- SCENE 7: PACKAGES & CLOSING (1:42 - 2:00 = 540f) ---------- */
const ClosingScene: React.FC = () => {
  const frame = useCurrentFrame();
  const fadeIn = interpolate(frame, [0, 22], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const tiers = [
    { name: "Merdiban 30", price: "5.000 ₺", ocr: "3.000 OCR" },
    { name: "Merdiban 50", price: "7.500 ₺", ocr: "5.000 OCR" },
    { name: "Merdiban 75", price: "10.500 ₺", ocr: "7.500 OCR", hot: true },
    { name: "Merdiban 100", price: "13.000 ₺", ocr: "10.000 OCR" },
    { name: "Merdiban 150", price: "18.000 ₺", ocr: "15.000 OCR" },
    { name: "Merdiban 150+", price: "Özel Anlaşma", ocr: "100+ / şkt" },
  ];

  return (
    <AbsoluteFill
      style={{
        backgroundColor: "#111318",
        color: "#FFFFFF",
        fontFamily: FONT,
        opacity: fadeIn,
        padding: "76px 100px",
        justifyContent: "space-between",
      }}
    >
      <div style={{ textAlign: "center" }}>
        <FadeSlide delay={6}>
          <div
            style={{
              fontSize: 20,
              fontWeight: 600,
              letterSpacing: "0.16em",
              textTransform: "uppercase",
              color: "#4FD1C5",
              marginBottom: 14,
            }}
          >
            Esnek Ofis Paketleri • %100 Türkiye İçi
          </div>
        </FadeSlide>
        <FadeSlide delay={14}>
          <div style={{ fontSize: 64, fontWeight: 700, letterSpacing: "-0.03em" }}>
            Başvurun, onaylansın, dakikalar içinde başlayın
          </div>
        </FadeSlide>
      </div>

      <div
        style={{
          display: "grid",
          gridTemplateColumns: "repeat(3, 1fr)",
          gap: 24,
        }}
      >
        {tiers.map((t, i) => (
          <FadeSlide key={t.name} delay={22 + i * 10} y={24}>
            <div
              style={{
                padding: "28px 32px",
                borderRadius: 20,
                backgroundColor: t.hot ? "#FFFFFF" : "rgba(255,255,255,0.05)",
                color: t.hot ? "#111318" : "#FFFFFF",
                border: t.hot
                  ? "2px solid #E6C77E"
                  : "1px solid rgba(255,255,255,0.1)",
              }}
            >
              <div style={{ fontSize: 22, fontWeight: 700 }}>{t.name}</div>
              <div
                style={{
                  fontFamily: MONO,
                  fontSize: 38,
                  fontWeight: 700,
                  marginTop: 10,
                  color: t.hot ? "#0D7A6F" : "#E6C77E",
                }}
              >
                {t.price}
              </div>
              <div
                style={{
                  fontSize: 18,
                  marginTop: 8,
                  color: t.hot ? "#52525B" : "#A1A8B3",
                }}
              >
                {t.ocr} • Sınırsız e-Fatura &amp; Banka
              </div>
            </div>
          </FadeSlide>
        ))}
      </div>

      <FadeSlide delay={70}>
        <div
          style={{
            textAlign: "center",
            paddingTop: 14,
            borderTop: "1px solid rgba(255,255,255,0.12)",
            display: "flex",
            justifyContent: "space-between",
            alignItems: "center",
          }}
        >
          <span style={{ fontSize: 34, fontWeight: 700, letterSpacing: "-0.02em" }}>
            MERDİBAN
          </span>
          <span
            style={{
              fontFamily: MONO,
              fontSize: 32,
              fontWeight: 700,
              color: "#4FD1C5",
            }}
          >
            merdiban.com.tr
          </span>
          <span style={{ fontSize: 22, color: "#A1A8B3" }}>
            Günlerce süren mesai dakikalara iniyor
          </span>
        </div>
      </FadeSlide>
    </AbsoluteFill>
  );
};

/* ---------- FULL 120-SECOND (3600 FRAMES @ 30FPS) COMPOSITION ---------- */
export const MerdibanFilm: React.FC = () => {
  return (
    <AbsoluteFill style={{ backgroundColor: "#111318" }}>
      {/* 0:00 - 0:14 (420f) */}
      <Sequence from={0} durationInFrames={420}>
        <OpeningScene />
      </Sequence>

      {/* 0:14 - 0:32 (540f) */}
      <Sequence from={420} durationInFrames={540}>
        <ScreenshotScene
          step="01"
          tag="Toplu e-Fatura ve Onay Kuyruğu"
          title="GİB ZIP paketini yükleyin, tüm fişler anında oluşsun"
          subtitle="Alış ve satış e-Faturaları saniyeler içinde okunur, KDV oranlarına göre ayrılır ve onay ekranına düşer"
          image="panel-onay.png"
          statValue="76 / 76"
          statLabel="Gerçek e-Fatura • 0,00 ₺ matrah sapması"
          duration={540}
        />
      </Sequence>

      {/* 0:32 - 0:50 (540f) */}
      <Sequence from={960} durationInFrames={540}>
        <OcrBreakdownScene />
      </Sequence>

      {/* 0:50 - 1:08 (540f) */}
      <Sequence from={1500} durationInFrames={540}>
        <ScreenshotScene
          step="03"
          tag="Banka Ekstreleri ve Mizan"
          title="Yüzlerce banka hareketi tek seferde fişlenir"
          subtitle="Bankadan inen ham Excel ekstreleri okunur — POS tahsilatları, komisyonlar ve havaleler günlük fişlere ve anlık mizana işlenir"
          image="panel-banka.png"
          statValue="583 → 32"
          statLabel="Tek yüklemede 583 hareket, 32 günlük fiş"
          duration={540}
        />
      </Sequence>

      {/* 1:08 - 1:24 (480f) */}
      <Sequence from={2040} durationInFrames={480}>
        <ScreenshotScene
          step="04"
          tag="Şifreli Kasa ve E-Tebligat"
          title="Mükellef şifreleri ve tebligat süreleri güvende"
          subtitle="GİB ve SGK şifreleri şifreli kasada saklanır — Mali Mühür bitiş tarihleri ve 5/30 günlük e-Tebligat süreleri kaçırılmaz"
          image="panel-kasa.png"
          statValue="%100 TR"
          statLabel="Yurtdışı bulut yok • KVKK tam uyumlu"
          duration={480}
          dark
        />
      </Sequence>

      {/* 1:24 - 1:42 (540f) */}
      <Sequence from={2520} durationInFrames={540}>
        <ScreenshotScene
          step="05"
          tag="KDV İade ve Vergi Analizi"
          title="KDV iade tabloları, Adat riski ve vergi simülatörü"
          subtitle="İndirilecek ve Yüklenilen KDV iade listelerini tek tıkla alın, Şahıs vs. Limited vergi farkını anında karşılaştırın"
          image="panel-analiz.png"
          statValue="KDV-1 & 2"
          statLabel="Onaylı fişlerden anında GİB BDP XML"
          duration={540}
        />
      </Sequence>

      {/* 1:42 - 2:00 (540f) */}
      <Sequence from={3060} durationInFrames={540}>
        <ClosingScene />
      </Sequence>
    </AbsoluteFill>
  );
};
