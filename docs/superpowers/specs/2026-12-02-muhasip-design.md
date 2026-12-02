# Muhasip — Çok Kiracılı SaaS Muhasebe Otomasyon Platformu Tasarım Dokümanı

**Tarih:** 2026-12-02  
**Durum:** Onaylandı (v1.4 Final — 3 Tur Bağımsız Denetimden Geçti)  
**Hedef Dil / Çekirdek:** Rust (Modüler Monolit) + İzole Self-Hosted GPU AI Worker + PostgreSQL + Web Arayüz

---

## 1. Amaç ve Vizyon (Intent & Why)

Türkiye'deki Serbest Muhasebeci Mali Müşavir (SMMM) ofisleri her ay yüzlerce mükellefin fiş, fatura, kira dekontu, SGK bildirgesi ve banka ekstresini tek tek okuyup mevzuata göre sınıflandırmak ve muhasebe programlarına (başta Luca olmak üzere) işlemek için büyük bir manuel efor harcamaktadır.

**Muhasip**, abonelik modeliyle muhasebe ofislerine satılacak **çok kiracılı (multi-tenant) bir B2B SaaS** platformudur. Temel akış şudur:
1. Mükellefin **vergi levhası** sisteme yüklenir; VKN/TCKN, mükellefiyet türü ve **NACE faaliyet kodu** otomatik çıkarılır.
2. Mükellefin tüm finansal evrakları (fiş, e-Fatura/e-Arşiv, kira, SGK/bordro, banka ekstresi, Z-raporu vb.) sisteme girer.
3. Sistem, evrakları **NACE kodu + şirket özel hafızası + güncel Türk vergi mevzuatı** (KDV, tevkifat, stopaj, binek araç %70 gider / %30 KKEG, kıst amortisman, demirbaş vb.) kurallarına göre otomatik muhasebeleştirir.
4. Şüpheli/düşük güvenli kayıtlar **mali müşavir onay kuyruğuna** düşer; onaylanan düzeltmeler firma hafızasına öğrenilir.
5. Tüm mükellefiyet türleri (İşletme, Bilanço/Şirket, Serbest Meslek) ve dönemler (Aylık, 3 Aylık Geçici, Yıllık Gelir/Kurumlar) için **ön kontrolden geçmiş** kayıtlar, ilk aşamada **Luca** aktarım formatında (ileride doğrudan GİB e-Defter / BDP XML / Defter-Beyan adaptörleriyle) dışa aktarılır.

---

## 2. Hedefler, Kapsam Dışı ve Kaçınılacaklar

### Hedefler (Goals)
- **Tüm mükellefiyet türlerini kapsama:** İşletme Defteri, Bilanço Usulü (Şahıs / Ltd. / A.Ş. / Dernek & İktisadi İşletme — Tek Düzen Hesap Planı) ve Serbest Meslek Makbuzu/Defteri.
- **Tam dönem ve mevzuat kapsamı:** Aylık (KDV-1, KDV-2, MUHSGK, Damga Vergisi, GEKAP), 3 aylık (Geçici Vergi), yıllık (Gelir/Kurumlar) hesaplamalar; binek otomobil gider/kira/amortisman kısıtları ve kıst amortisman, KKEG ayrımı, stopaj, tevkifat, kur değerlemesi, **Yurt İçi Asgari Kurumlar Vergisi (%10)**, **Finansman Gider Kısıtlaması (FGK — %10 KKEG)** ve **İhracat (5 puan) / Üretim (1 puan) KV indirimleri**.
- **Gerçek ofis formatlarına tam destek:** `.pdf`, `.xml`/`.xslt` (UBL-TR), eski `.xls` (BIFF8) + `.xlsx` + `.xlsm`, `.csv` (Luca `;` ayraçlı hesap planı dahil), toplu `.zip`/`.rar` arşivleri, `.eml` e-posta ekleri, görseller (`.jpg`/`.png`) ve `.doc`/`.docx`.
- **%100 Veri Egemenliği (KVKK):** Hiçbir mükellef belgesi üçüncü parti bulut AI API'lerine (OpenAI, Claude vb.) gönderilmez; OCR ve Vision/LLM çıkarımı tamamen kendi sunucularımızda (self-hosted) çalışır.
- **Yüksek doğruluk ve düşük birim maliyet:** UBL-TR XML, Excel/MT940 ve metin tabanlı PDF'ler sıfır GPU maliyetiyle deterministik Rust parser'larında işlenir; GPU yalnızca taranmış görsel/fiş ve belirsiz kalemlerde devreye girer.
- **Çok kiracılı SaaS & Abonelik:** Ofis bazlı sıkı veri izolasyonu, mükellef/evrak/kullanıcı kotası ve paket yönetimi.
- **Luca ile sorunsuz başlangıç, GİB'e hazır çekirdek:** Çıktı katmanı adaptör deseninde tasarlanır; ilk gün Luca'ya hatasız aktarım, ileride çekirdeğe dokunmadan GİB entegrasyonu.

### İlk Fazda Kapsam Dışı (Non-Goals — Sonraki Fazlar)
- GİB'e doğrudan e-İmza / Mali Mühür ile otomatik beyanname gönderimi (ilk aşamada Luca üzerinden gönderim yapılacaktır).
- Tam kapsamlı ön muhasebe / ERP (stok depo yönetimi, üretim reçetesi, e-Fatura kesme portalı).
- Özel entegratör lisansı gerektiren doğrudan e-Fatura saklama hizmeti (yalnızca mükellefin mevcut entegratöründen/portalından veri çekme).

### Kaçınılacaklar (Anti-Goals — Başarısızlık Sayılacak Durumlar)
- **Kayan nokta (`f64`/`f32`) ile para hesabı:** Kuruluş anından itibaren tüm parasal tutarlar ve oranlar kesin ondalık (`rust_decimal::Decimal` / PostgreSQL `NUMERIC(18,4)`) ile tutulmalıdır.
- **Denksiz yevmiye kaydı:** Borç toplamı alacak toplamına eşit olmayan (`SUM(debit) != SUM(credit)`) hiçbir fiş onaylanamaz veya dışa aktarılamaz.
- **Körü körüne otomatik aktarım:** Güven skoru düşük veya KKEG/tevkifat şüphesi taşıyan bir belgenin mali müşavir onayı olmadan Luca paketine girmesi.
- **Mevzuat parametrelerinin koda gömülmesi (hardcoding):** Binek araç tavanı, KDV oranı, asgari ücret veya vergi dilimlerinin kod içinde sabit sayı olarak yazılması. Her parametre vergi yılı / geçerlilik tarihine bağlı versiyonlu veri olmalıdır.
- **Kiracılar arası veri sızıntısı:** Bir ofisin başka bir ofisin mükellefine, belgesine veya öğrenilmiş kuralına erişebilmesi.

---

## 3. Değerlendirilen Mimari Yaklaşımlar ve Seçim

| Yaklaşım | Özet | Artılar | Eksiler |
| :--- | :--- | :--- | :--- |
| **A. Modüler Rust Monolit + İzole GPU AI Worker *(Seçilen)*** | Tek Rust Cargo Workspace içinde sıkı sınırlarla ayrılmış crate'ler + PostgreSQL (RLS) + kuyruk üzerinden haberleşen ayrı Python/vLLM GPU Worker + React/Next.js Web UI. | ACID yevmiye/mizan tutarlılığı, hızlı geliştirme, düşük operasyon yükü, ay sonu KDV yoğunluğunda GPU'yu bağımsız ölçekleyebilme, en olgun Türkçe OCR/VLM ekosistemi. | İki çalışma ortamı (Rust çekirdek + Python GPU worker). |
| **B. Saf Rust (AI Dahil Tek Binary)** | Çekirdek + `ort` (ONNX) / `mistral.rs` ile AI çıkarımı da Rust içinde. | Tek dil, düşük RAM. | Türkçe fiş OCR ve güncel Vision-LLM (Qwen-VL, PaddleOCR) güncellemelerinde ve GPU batch optimizasyonunda daha yavaş adaptasyon. |
| **C. Tam Mikroservis (Event Bus)** | Her modül ayrı servis ve ayrı veritabanı. | Büyük ekiplerde bağımsız deploy. | Muhasebede kritik olan ACID tutarlılığını bozar/zorlaştırır; SaaS MVP süresini 3-4 kat uzatır. |

**Seçim:** **Yaklaşım A** seçilmiştir. Çekirdek muhasebe, vergi mevzuatı, parser'lar, abonelik/kota ve dışa aktarım %100 Rust ile tip-güvenli ve yüksek performanslı yazılır; GPU AI Worker ile yalnızca tanımlı bir kuyruk/JSON sözleşmesi üzerinden haberleşir (ileride GPU worker'ın içi değişse bile çekirdek etkilenmez).

---

## 4. Sistem Mimarisi Şemaları

### 4.1. Üst Düzey Bileşen Mimarisi

```mermaid
flowchart TB
    subgraph Clients["İstemci & Evrak Kanalları"]
        WebUI["Web Arayüzü (Next.js / React)<br/>Ofis Paneli & Onay Kuyruğu"]
        Portal["Mükellef Portalı / Bot<br/>(WhatsApp / Telegram / E-posta - Faz 2+)"]
    end

    subgraph Edge["Rust API & Çekirdek Monolit (Cargo Workspace)"]
        API["muhasip-api (Axum)<br/>Auth, RBAC, Tenant RLS, Rate Limit"]
        Billing["muhasip-billing<br/>Abonelik Planları, Kotalar, Ölçümleme"]
        Parsers["muhasip-parsers<br/>UBL-TR XML, Vergi Levhası PDF,<br/>SGK PDF, Banka Excel/MT940"]
        Rules["muhasip-rules<br/>NACE + Firma Hafızası + Mevzuat Motoru<br/>(KDV, Tevkifat, Stopaj, Binek Araç, KKEG)"]
        TaxParams["muhasip-tax-params<br/>Tarih Versiyonlu Mevzuat (TOML/JSON)"]
        Ledger["muhasip-ledger<br/>TDHP Yevmiye, İşletme Defteri,<br/>Demirbaş/Amortisman, Mizan, Dönem Kilidi"]
        Exporter["muhasip-export<br/>Ön Denetim (Pre-Flight) + Adaptörler"]
    end

    subgraph ExportTargets["Dışa Aktarım Adaptörleri"]
        Luca["Luca Adaptörü (Faz 1)<br/>Excel / XML Fiş Aktarımı"]
        GIB["GİB Adaptörleri (Faz 3+)<br/>e-Defter / BDP XML / Defter-Beyan"]
    end

    subgraph Storage["Veri & Depolama (Self-Hosted / TR Bulut)"]
        PG[("PostgreSQL 16+<br/>Row-Level Security (RLS)<br/>Ana Veri + İş Kuyruğu + Audit Log")]
        S3[("MinIO / S3<br/>Şifreli Evrak Arşivi (AES-256)")]
    end

    subgraph AIWorker["İzole Self-Hosted AI Worker (Veri Dışarı Çıkmaz)"]
        OCR["Katman 3A: PaddleOCR + 7B Metin LLM<br/>(Temiz Taranmış Evraklar - Ucuz/Hızlı)"]
        VLM["Katman 3B: vLLM (Qwen2.5-VL)<br/>(Sadece Buruşuk Fiş / El Yazısı / Düşük Güven)"]
    end

    WebUI --> API
    Portal --> API
    API --> Billing
    API --> Parsers
    API --> Rules
    API --> Ledger
    API --> Exporter

    Rules --> TaxParams
    Exporter --> Luca
    Exporter --> GIB

    API --> PG
    API --> S3
    Ledger --> PG

    API -.->|"İç Job-Lease API +<br/>Kısa Ömürlü İmzalı URL"| AIWorker
    AIWorker --> OCR
    OCR --> VLM
    VLM -.->|"Yapısal JSON + Güven Skoru"| API
```

### 4.2. Evrak İşleme ve Muhasebeleştirme Akışı (Kademeli Maliyet Koruması)

```mermaid
flowchart LR
    Upload["1. Evrak Yükleme<br/>(ZIP/RAR Güvenli Açma,<br/>CP1254/UTF-8 Algılama)"] --> BinDedup{"2. İkili Dosya<br/>SHA-256<br/>Mükerrer mi?"}
    BinDedup -- "Evet" --> RejectBin["Reddet / Mevcut Dosyaya Bağla"]
    BinDedup -- "Hayır" --> Tier{"3. Belge Türü<br/>Yönlendirme"}

    Tier -- "Katman 1: UBL-TR XML /<br/>Banka XLS-XLSX / MT940" --> DetParser["Rust Deterministik Parser<br/>(0 GPU Maliyeti, %100 Kesin)"]
    Tier -- "Katman 2: Metin PDF<br/>(Vergi Levhası, SGK)" --> PdfParser["Rust PDF Metin Çıkarıcı<br/>+ Şablon Kuralları"]
    Tier -- "Katman 3A: Temiz Taranmış" --> OCR3A["PaddleOCR + 7B LLM<br/>(Düşük Maliyet)"]
    OCR3A -- "Düşük Güven / Buruşuk Fiş" --> VLM3B["Katman 3B: Vision-LLM<br/>(Qwen2.5-VL)"]

    DetParser --> Normalized["4. Standart NormalizedDocument<br/>(ETTN / VKN Sahiplik / Yön / Ödeme Tipi)"]
    PdfParser --> Normalized
    OCR3A -- "Yüksek Güven" --> Normalized
    VLM3B --> Normalized

    Normalized --> PostCheck{"ETTN Mükerrer veya<br/>Yanlış Şirket VKN?"}
    PostCheck -- "Yanlış VKN / İptal" --> FlagDoc["wrong_company_vkn /<br/>Ek Dosya / İptal İşle"]
    PostCheck -- "Geçerli" --> RuleEngine["5. Sınıflandırma & Mevzuat Motoru<br/>1) Zorunlu Mevzuat (7491 KDV-2, Binek %70/%30)<br/>2) Firma Hafızası (Yön + Mega-Satıcı Koruması)<br/>3) NACE + Mükellef Profili + Kuruş Dağıtımı"]

    RuleEngine --> Conf{"6. Güven Skoru >= Eşik<br/>ve Risk Yok mu?"}
    Conf -- "Hayır (Şüpheli / Yeni)" --> Review["SMMM Onay Kuyruğu<br/>(Düzenle & Onayla)"]
    Review -- "Düzeltme Kaydet" --> Learn["Firma Hafızasına Öğren"]
    Learn --> DraftEntry["7. Yevmiye / Defter Kaydı<br/>(e-Defter: 1 Kaynak = 1 Fiş,<br/>Borç = Alacak TRY)"]
    Conf -- "Evet" --> DraftEntry

    DraftEntry --> PreFlight["8. Ön Denetim (Pre-Flight)<br/>Faz 1: Fiş-İçi | Faz 2: Kümülatif"]
    PreFlight --> Export["9. Luca Aktarım Paketi<br/>(Delta-Only Re-export)"]
```

---

## 5. Rust Cargo Workspace Yapısı

Tüm çekirdek tek bir Cargo Workspace altında modüler crate'ler olarak düzenlenir. Bağımlılık yönü tek yönlüdür (döngüsel bağımlılık yasaktır):

```text
muhasip/
├── Cargo.toml                  # Workspace tanımı
├── crates/
│   ├── muhasip-domain/         # Saf tip ve domain modelleri (Decimal, VKN/TCKN doğrulama, NACE, TDHP hesap kodları, NormalizedDocument)
│   ├── muhasip-tax-params/     # Tarih versiyonlu mevzuat parametre yükleyicisi (TOML/JSON: KDV, binek araç tavanı, amortisman sınırı, vergi dilimleri)
│   ├── muhasip-parsers/        # Deterministik parser'lar: UBL-TR XML, Vergi Levhası PDF, SGK Tahakkuk PDF, Banka Excel/MT940, Z-Raporu
│   ├── muhasip-rules/          # NACE matrisi + firma hafızası eşleştirme + vergi kuralları (KDV/Tevkifat/Stopaj/Binek %70-KKEG/Kıst Amortisman)
│   ├── muhasip-ledger/         # Çift taraflı yevmiye motoru (TDHP), İşletme/Serbest Meslek defteri, demirbaş amortisman tablosu, mizan, dönem kilidi
│   ├── muhasip-export/         # ExportAdapter trait'i, Pre-Flight ön denetim, Luca aktarım üreticisi (+ ileride GİB adaptörleri)
│   ├── muhasip-billing/        # SaaS abonelik planları, mükellef/evrak/kullanıcı kotası, kullanım ölçümleme (metering)
│   └── muhasip-api/            # Axum HTTP API, JWT/OAuth2 Auth, RBAC, PostgreSQL (SQLx) + RLS bağlantısı, MinIO/S3, kuyruk yönetimi
├── worker-ai/                  # İzole Self-Hosted GPU Worker (Python: PaddleOCR + vLLM client + JSON şema doğrulama)
├── web/                        # Frontend (Next.js / React / TypeScript)
├── tax-data/                   # Yürürlük tarihine (effective_from) göre imzalı mevzuat dosyaları (effective_2024_10_18.toml, effective_2026_01_01.toml, nace_tr.json, tdhp_accounts.json)
└── docs/
```

---

## 6. Veri Modeli ve 2 Katmanlı Multi-Tenant İzolasyonu

### 6.1. İzolasyon Stratejisi (RLS, Connection Pool & Bileşik FK Güvenliği)
Her iş tablosu `tenant_id` (Muhasebe Ofisi) ve ilgiliyse `company_id` (Mükellef) kolonlarını taşır. PostgreSQL **Row-Level Security (RLS)** politikaları tüm tablolarda `FORCE ROW LEVEL SECURITY` ile zorunlu kılınır:
- **Connection Pool Sızıntı Koruması:** PostgreSQL'de `SET LOCAL` bind parametresi kabul etmediği için her veritabanı işlemi mutlaka bir transaction içinde **`SELECT set_config('app.current_tenant_id', $1, true)`** ile başlatılır (transaction bittiğinde otomatik sıfırlanır). RLS politikaları `tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid` ile **fail-closed** yazılır (değişken boşsa sıfır satır döner).
- **Bileşik Foreign Key (FK) Zorunluluğu:** PostgreSQL'de FK kontrolleri tablo sahibi yetkisiyle çalışıp RLS'i atladığı için, kiracılar arası çapraz kayıt bağlanmasını veritabanı düzeyinde imkânsız kılmak adına tüm ana tablolarda `UNIQUE (tenant_id, id)` ve tüm alt tablolarda bileşik **`FOREIGN KEY (tenant_id, <parent_id>) REFERENCES <parent>(tenant_id, id)`** zorunludur.
- **Rol Ayrımı:** Uygulama DB rolü `NOBYPASSRLS` yetkisindedir. GPU Worker iş dağıtımı için `muhasip-api` içinde yalnızca `extraction_jobs` tablosuna kısıtlı erişimli ayrı bir `queue_dispatcher` rolü tanımlanır; `worker-ai` sonuç döndüğünde yazma işlemi yine `NOBYPASSRLS` uygulama havuzu ve ilgili `tenant_id` `set_config` ile yapılır.

### 6.2. Temel Tablolar (Özet)
- **`tenants` & `users` & `memberships`:** Abone muhasebe ofisleri, abonelik planı/kotaları, kullanıcılar ve roller (`office_owner`, `accountant`, `intern`, `client_readonly`).
- **`companies`:** Mükellefler (`vkn` [nullable 10 hane], `tckn` [nullable 11 hane — şahıs şirketleri her ikisine de sahip olabilir], `sgk_workplace_nos` [26 haneli SGK işyeri sicilleri], `title`, `tax_office`, `book_type` [`isletme` | `bilanco` | `serbest_meslek`], `entity_type` [`sahis` | `ltd` | `as` | `dernek_iktisadi_isletme`], `primary_nace_code`, `secondary_nace_codes`, `tax_certificate_doc_id`) + **Mükellef Muhasebe Profili** (`is_edefter_subject`, `vat_period` [`monthly` | `quarterly`], `fleet_type` [`none` | `passenger_only` | `commercial_only` | `mixed`], `is_passenger_car_cap_exempt` [rent-a-car/taksi/sürücü kursu için GVK md. 40/5–7 muafiyeti], `kkeg_expense_policy` [`770_subaccount` | `689_subaccount`], `custom_activity_tags`).
- **`company_accounts` (Luca Uyumlu Alt Hesap Planı):** Her mükellefin Luca ile birebir eşleşen muavin hesap ağacı (`company_id`, `root_code`, `account_code`, `name`, `parent_code`, `counterparty_vkn`, `source` [`luca_import` | `luca_default_template` | `auto_allocated`]). Aynı VKN hem alıcı (`120`) hem satıcı (`320`) olabileceği için cari aramaları `(company_id, root_code, counterparty_vkn)` ile yapılır. Yeni kod tahsisi yarış durumunu (race condition) önlemek için üst hesap/sayaç satırında `FOR UPDATE` + `UNIQUE (tenant_id, company_id, account_code)` ile atomik yapılır ve Luca'ya aktarılacak yeni hesap listesinde ayrıca raporlanır.
- **`company_credentials` & `e_notifications` (Şifreli Kasa & E-Tebligat — Faz 2):** Mükelleflerin GİB, İVD, SGK, İŞKUR, İTO ve entegratör şifreleri ile **Mali Mühür bitiş tarihleri** AES-256 şifreli kasada tutulur; gelen E-Tebligatlar yasal 5 gün tebliğ ve itiraz süreleriyle takip edilir.
- **`tax_installments` & `official_archive` (Yapılandırma & Kurum Arşivi — Faz 2+):** 7326/7440 vb. vergi yapılandırma taksitleri, BAĞ-KUR dekontları, mahsup talepleri ve resmi kurum dosyaları (Ticaret Sicil Gazeteleri, Defter Tasdik, İTO, İŞKUR, KOSGEB, Borcu Yoktur).
- **`fiscal_periods`:** Mükellef bazlı mali dönemler (`year`, `month`, `status` [`open` | `review` | `locked` | `exported`]). Kilitli döneme yeni kayıt eklenemez veya mevcut kayıt değiştirilemez.
- **`document_files` (Fiziksel Dosyalar), `document_file_links` (M:N Bağ) & `documents` (Mantıksal Belgeler):**
  - **`document_files`:** Yüklenen her fiziksel dosya (`id`, `tenant_id`, `company_id`, `s3_key`, `sha256_hash`, `parent_archive_id`). İkili kopya engeli: `UNIQUE (tenant_id, company_id, sha256_hash)`.
  - **`document_file_links`:** `(tenant_id, company_id, document_id, document_file_id, page_range)` ara tablosu. Hem **N dosya → 1 belge** (aynı faturanın XML + PDF'i) hem **1 dosya → M belge** (tek PDF içindeki 30 taranmış fişin farklı `page_range`'leri) senaryosunu `sha256_hash` çakışması olmadan destekler.
  - **`documents`:** Mantıksal belge (`doc_type`, `document_date`, `direction` [`purchase` | `sale` | `purchase_return` | `sale_return`], `invoice_lifecycle_status` [`active` | `cancelled` | `rejected`], `payment_method` [`open_account` | `cash` | `company_card` | `partner_account` | `bank`], `source_channel`, `status`, `ettn`, `paper_fingerprint`).
  - **Mükerrer Kontrolü:**
    1. e-Belgeler için sert unique: `UNIQUE (tenant_id, company_id, ettn) WHERE ettn IS NOT NULL`. İptal/red bildirimleri yeni kayıt açmak yerine mevcut ETTN'nin `invoice_lifecycle_status` alanını günceller (dönem kilitliyse bağlı ters kayıt üretir).
    2. Kağıt fiş/faturalar için **yumuşak (soft) kontrol:** `(company_id, counterparty_vkn, document_date, doc_no, total_amount)` indeksi üzerinden çakışma saptanırsa belge reddedilmez; SMMM onay kuyruğuna **`possible_duplicate`** uyarısıyla düşer (aynı gün farklı yazar kasalardan kesilen gerçek fişlerin bloklanması engellenir).
  - **Durum Makinesi (`status`):** `uploaded` → `queued` → `processing` → (`needs_password` | `failed_unreadable` | `wrong_company_vkn` | `possible_duplicate` | `needs_review`) → `approved` → `exported`. Geçici hatalarda retry + dead-letter kuyruğu bulunur.
- **`extraction_jobs` & `extracted_payloads`:**
  - `extraction_jobs` tablosu `job_type` (`ocr_extract` | `classify_items`), `s3_key` (yalnızca `ocr_extract` için denormalize — böylece `queue_dispatcher` `documents` tablosuna hiç dokunmaz), `lease_token`, `lease_expires_at` ve `attempt_count` alanlarını taşır.
  - **Güvenlik & Çökme Koruması:** `worker-ai` doğrudan DB/S3 kimlik bilgisi taşımaz; `muhasip-api` üzerindeki yalnızca iç ağ/mTLS veya servis token'ı ile erişilen *job-lease* endpoint'inden `(job_id, lease_token)` ile iş alır, 5 dk'lık imzalı MinIO URL'sinden dosyayı okur ve sonucu aynı `lease_token` ile geri yazar (süresi dolan/çöken işler güvenle başka worker'a devredilir, zombi worker sonuçları reddedilir).
  - Katman 1 XML belgelerinde tanınmayan satırlar varsa `muhasip-rules` DB transaction'ını bloklamadan `RuleOutcome::NeedsAiClassification` döner ve `muhasip-api` S3'süz bir `classify_items` işi kuyruğa atar.
- **`company_classification_memory`:** Öğrenen firma hafızası (`company_id`, `direction`, `counterparty_vkn`, `match_scope` [`vkn_and_item` | `vkn_only`], `item_pattern`, `target_account_code`, `expense_policy`, `vat_policy`, `hit_count`). Varsayılan kapsam `vkn_and_item`'dır; Trendyol, Migros, Shell gibi çok çeşitli ürün satan (mega-satıcı) VKN'lerde `vkn_only` kuralı engellenir.
- **`journal_entries` & `journal_lines` (VUK md. 215 TRY Zorunluluğu, Durum Geçişi & Değiştirilemezlik):**
  - `journal_entries`: `document_date` (mevzuat parametre tarihi), `posting_date` ve `fiscal_period_id` (KDVK md. 29/3 gereği geç gelen faturaların açık sonraki döneme işlenebilmesi için ayrı tutulur), `approval_status` (`draft` | `approved` | `exported`), `entry_version`, `reverses_entry_id`.
  - `journal_lines`: Yasal TL kolonları **`debit_try`, `credit_try`** (`NUMERIC(18,4)`) ile opsiyonel döviz bilgi kolonları (`orig_currency`, `orig_amount`, `fx_rate`) ayrılır; `is_memo_account` (`950`/`951` nazım hesap işareti).
  - **DB Kısıtları & Taslağa Geri Alma (Reopen) Kuralı:** `CHECK (debit_try >= 0 AND credit_try >= 0 AND NOT (debit_try > 0 AND credit_try > 0))` + `CONSTRAINT TRIGGER ... DEFERRABLE INITIALLY DEFERRED` ile onaylı fişlerde `SUM(debit_try) = SUM(credit_try)` kontrolü **`is_memo_account = false` (gerçek hesaplar, toplam > 0) ve `is_memo_account = true` (nazım hesaplar) için ayrı ayrı** doğrulanır. `journal_lines` üzerinde mutasyon yalnızca `approval_status = 'draft'` iken izinlidir; dönem `open`/`review` iken yetkili rol (`accountant`/`office_owner`) fişi açıkça **`Taslağa Geri Al (Reopen)`** yapabilir (`entry_version += 1` + `audit_logs` kaydı). Dönem `locked` olduğunda geri alma tamamen yasaktır; düzeltme yalnızca yeni bir ters kayıt (`reverses_entry_id`) ile yapılır.
  - **e-Defter Kuralı:** `is_edefter_subject = true` şirketlerde `1 Mantıksal Kaynak Kayıt = 1 Fiş` (her fatura, her fiş, her günlük Z-raporu ve Faz 2'de banka hesabı bazlı her günlük banka özeti ayrı yevmiye maddesi) uygulanır.
- **`fixed_assets` & `depreciation_schedules`:** Demirbaş ve araç kartları (`acquisition_date`, `cost`, `useful_life_years`, `is_passenger_car`, `is_second_hand`, `is_pro_rata_first_year`, `otv_kdv_election` [`expense_up_to_cap` | `capitalize_to_254` — yalnızca sıfır binek araçlarda seçimlik], `monthly_schedule`). `is_passenger_car_cap_exempt = true` (rent-a-car/taksi/sürücü kursu) ise binek araç tavanı ve kıst amortisman uygulanmaz.
- **`export_batches` & `export_batch_entries`:** Luca (ve ileride GİB) için **versiyonlu** aktarım paketleri (`batch_version`, `is_reexport`, `parent_batch_id`) ve `(export_batch_id, journal_entry_id, entry_version)` eşleştirme tablosu.
- **`audit_logs`:** Değiştirilemez (append-only) denetim izi. KVKK iptal sonrası imha kuralıyla çelişmemesi için ham PII veya belge içeriği **asla** yazılmaz; yalnızca opak UUID'ler, işlem tipi, zaman damgası ve PII-dışı alan farkları tutulur.

---

## 7. Türk Vergi Mevzuatı & Kural Motoru Tasarımı

### 7.1. Vergi Levhası → NACE + Mükellef Muhasebe Profili
Vergi levhası PDF'i yüklendiğinde `muhasip-parsers` içindeki deterministik çıkarıcı (metin yoksa AI OCR fallback):
- VKN/TCKN, Ticaret Unvanı, Vergi Dairesi, İşe Başlama Tarihi, Vergi Yılı ve **Ana Faaliyet Kodu (6 haneli NACE)** bilgilerini okur.
- Vergi levhası tek başına yetersiz olabileceği için kurulumda 30 saniyelik **Mükellef Muhasebe Profili** (e-Defter tabi mi, KDV dönemi, araç filo tipi: binek/ticari/karma, ek faaliyet etiketleri) onaylanır.
- `nace_tr.json` referans tablosu + Mükellef Profili birlikte değerlendirilir:
  - Örnek: Bir **Nakliye (NACE 49.41)** firmasında (`fleet_type = commercial_only`) akaryakıt `740 Hizmet Üretim Maliyeti` ve %100 indirilebilir iken, bir **Yazılım (NACE 62.01)** firmasında (`fleet_type = passenger_only`) akaryakıt hem matrah hem KDV bazında `%70 Gider/İndirilecek KDV + %30 KKEG (689/950)` olarak bölünür.

### 7.2. Kural Öncelik Sırası, Yön & Kuruş Yuvarlama Politikası
Bir belge işlenirken motor şu katı sırayı izler:
0. **Sahiplik, Yön & Güvenli Girdi Doğrulaması:**
   - Toplu `.zip`/`.rar` açmada **zip-bomb** (maksimum sıkıştırma oranı / toplam dosya ve boyut limiti) ve **path traversal (`../../`)** koruması uygulanır; metin/CSV dosyalarında `encoding_rs` ile **`Windows-1254` (CP1254) / UTF-8** otomatik algılanır.
   - `wrong_company_vkn` kontrolü **yalnızca** alıcı+satıcı VKN/TCKN'si zorunlu olan belgelerde (UBL-TR e-Fatura, adlı e-Arşiv) ve her iki tarafın kimliği de mükellefin `vkn` veya `tckn`'si ile eşleşmediğinde tetiklenir. ÖKC yazar kasa fişleri (alıcı VKN'siz), SGK tahakkukları (SGK sicil no ile) ve banka ekstreleri belge tipine özgü tanımlayıcılarla doğrulanır.
   - Fatura yönü (`purchase` / `sale` / `purchase_return` / `sale_return`), yaşam döngüsü (`active` / `cancelled` / `rejected`) ve ödeme tipi (`open_account` → `120/320`, perakende fiş → `100` Kasa / `309` Şirket Kartı / `331` Ortaklar) belirlenir.
1. **Zorunlu Mevzuat Kuralları:**
   - UBL-TR'deki tevkifat kodu, istisna kodu, ÖTV, konaklama vergisi, SGK tahakkuk kodları, çoklu KDV oranları (`%1/%10/%20`).
   - **7491 Sayılı Kanun (KDV-2 Ödeme Şartı):** Tevkifatlı alışlarda KDV-2 tutarı doğrudan indirilebilir `191`'e değil, ayrı **`191.xx` (Ödeme Şartlı / Bekleyen KDV-2)** alt hesabına yazılır.
   - **Binek Araç & KKEG Nazım Hesapları:** `is_passenger_car_cap_exempt = false` şirketlerde binek gider/kira fazlasında hem matrah hem KDV %70/%30 ayrılır; KKEG tutarı ofis politikasına göre `770.xx` veya `689.xx` giderine ve eşzamanlı olarak **dengeli `950` (Borç) / `951` (Alacak)** nazım hesap çiftine yazılır (`is_memo_account = true`, kâr-zarar/fatura toplamı kontrollerinde hariç tutulur).
2. **Firma Özel Hafızası (`company_classification_memory`):** Mali müşavirin bu mükellef + yön (`direction`) + tedarikçi için daha önce onayladığı kural (mega-satıcılarda `item_pattern` zorunlu).
3. **NACE Sektör Matrisi + Mükellef Profili:** Şirketin NACE koduna ve filo/faaliyet profiline göre varsayılan TDHP / İşletme hesap eşleşmesi.
4. **Yerel AI Sınıflandırma Önerisi:** Yukarıdakiler eşleşmezse `muhasip-rules` `RuleOutcome::NeedsAiClassification` döner ve `muhasip-api` asenkron `classify_items` işini AI Worker'a gönderir (düşük güvende onay kuyruğuna düşer).
5. **Deterministik Kuruş Yuvarlama Politikası:** `%70/%30` bölünme veya çoklu KDV hesaplamalarında oluşabilecek `0,01 TL` yuvarlama farkı deterministik olarak (`largest-remainder` / KKEG veya en büyük matrah satırına ekleme) dağıtılır; böylece `SUM(debit_try) == SUM(credit_try)` her zaman sağlanır.

### 7.3. Kesin Yürürlük Tarihine Göre Mevzuat Parametreleri (`tax-data/effective_YYYY_MM_DD.toml`)
Türkiye'de KDV, asgari ücret, KV oranı ve nakit tevsik sınırı sık sık **yıl ortasında** değiştiği için parametreler yıl bazlı değil **`effective_from: NaiveDate`** (kesin yürürlük tarihi) bazlı versiyonlanır ve her belge `effective_from <= document_date` kuralıyla en güncel geçerli paketten çözülür:
- Binek otomobil aylık kira gider sınırı, ÖTV+KDV gider yazma sınırı, amortisman baz tavanı (ÖTV+KDV hariç/dahil) ve %70/%30 gider/KKEG oranı.
- Demirbaş doğrudan gider yazma sınırı (VUK md. 313).
- KDV oranları, tevkifat oran tablosu, stopaj oranları (kira %20, SMM %20 vb.).
- Gelir vergisi dilimleri, kurumlar vergisi oranı, asgari ücret ve SGK prim tavan/tabanları, damga vergisi oranları.

---

## 8. Luca Aktarım Adaptörü ve GİB Genişleme Noktası

`muhasip-export` crate'i tek bir ortak arayüz (`ExportAdapter` trait) tanımlar:
- **Girdi:** Onaylanmış `JournalEntry` listesi (veya İşletme/SMM defter satırları) + mükellef ve dönem bilgisi.
- **Ön Denetim (`PreFlightValidator`):** Aktarım öncesi zorunlu kontroller:
  - *Faz 1 (Fiş-İçi Kontroller):* Tüm fişlerde `borç == alacak` denkliği, eksik belge türü/tarihi/cari VKN kontrolü, dönem dışı tarih uyarısı, tüm hesap kodlarının `company_accounts` içinde tanımlı olması ve e-Defter mükelleflerinde `1 Belge = 1 Fiş` doğrulaması.
  - *Faz 2+ (Kümülatif Kontroller — Açılış Mizanı Yüklüyse):* Kasa (`100`) veya banka (`102`) ters bakiye uyarısı, mizan genel denkliği ve anormal KDV devri kontrolü.
- **Faz 1 — `LucaExportAdapter`:**
  - Luca'nın resmi **"Excel'den Fiş Aktarımı"** (Bilanço/TDHP) sütun şablonlarına birebir uyumlu `.xlsx` / `.csv` (ve varsa Luca XML) paketlerini üretir *(İşletme/Belge Aktarımı şablonu Faz 1.5'te eklenir)*.
  - Luca Excel aktarımı mevcut fişlerin üstüne ekleme (append) yaptığı için `export_batch_entries` ile hangi fişin hangi versiyonunun aktarıldığı takip edilir; **"Yeniden Aktar (Re-export)"** varsayılan olarak yalnızca **delta (yeni veya değişen fişler)** üretir ve Luca'da zaten mevcut olup sonradan değiştirilen fişler için kullanıcıyı açıkça uyarır.
- **Faz 3+ — `GibExportAdapter`:**
  - Aynı onaylı yevmiye/defter verisi üzerinden GİB e-Defter (XBRL/XML), BDP Beyanname XML (KDV-1, KDV-2, MUHSGK, Geçici, Yıllık) ve Defter-Beyan paketlerini üretir.

---

## 9. SaaS Abonelik, Güvenlik ve KVKK

- **Paket & Kota Yönetimi (`muhasip-billing`):**
  - Örnek kademeler: *Başlangıç* (25 mükellef, 1.500 OCR/ay, 2 kullanıcı), *Ofis* (100 mükellef, 8.000 OCR/ay, 10 kullanıcı), *Kurumsal* (sınırsız / özel GPU kotası).
  - Katman 1 (XML/Excel) evrakları GPU tüketmediği için ya kotadan düşmez ya da çok yüksek limitli sunulur — bu ofisler için cazip bir fiyatlandırma avantajı sağlar.
  - **Kota Aşım Politikası (Mimari Karar):** Ayın 24–28'i arasındaki KDV yoğunluğunda ofisin işini kilitlememek için aylık OCR kotası dolduğunda sert engel (hard-block) uygulanmaz; `%15` esnek tampon + ofis yöneticisine uyarı/ek paket teklifi sunulur.
- **Ödeme Entegrasyonu (Mimari Karar):** Faz 1'de plan/kota kuralları kodda tam zorunlu kılınır ve ilk ofis abonelikleri admin panelinden tanımlanır; canlı iyzico / PayTR tekrarlayan ödeme entegrasyonu Faz 2'de `PaymentProvider` arayüzü üzerinden bağlanır.
- **Güvenlik, KVKK & %100 Yerel Altyapı (Mimari Karar):**
  - Tüm bileşenler (Rust API, PostgreSQL, MinIO, PaddleOCR + vLLM GPU Worker, Web UI) **%100 kendi sunucumuzda** (Docker Compose) ücretsiz açık kaynak yazılımlarla çalışır; AWS/Google/OpenAI gibi dış bulut veya AI API servislerine **0 TL** ödenir ve tek bir mükellef verisi dışarı çıkmaz.
  - Tüm evrak dosyaları yerel MinIO'da **at-rest AES-256** ile şifrelenir; indirme linkleri kısa ömürlü (5 dk) imzalı URL'dir.
  - Muhasip, KVKK kapsamında **Veri İşleyen** konumundadır; aktif abonelik süresince belgeler ve değiştirilemez `audit_logs` saklanır. Abonelik iptal edildiğinde ofise **60 günlük toplu arşiv dışa aktarma** süresi tanınır, ardından kiracı belgeleri kalıcı olarak imha edilir (VUK 5 yıl / TTK 10 yıl yasal saklama sorumluluğu mükellef/SMMM'dedir).

---

## 10. Fazlara Ayrılmış Yol Haritası

- **Faz 1 — Çekirdek MVP (Bilanço / TDHP Fiş Motoru → Luca):**
  - Multi-tenant ofis/mükellef yönetimi + RBAC + admin tanımlı abonelik/kota iskeleti.
  - Vergi levhası yükleme & NACE otomatik çıkarımı + **Luca ile birebir uyumlu alt hesap planı** (yeni şirketlerde Luca `;` ayraçlı CSV standart şablonu, mevcut şirketlerde Luca Hesap Planı CSV/XLS/XLSX içe aktarma).
  - **Web arayüzünden toplu evrak yükleme** (manuel sürükle-bırak + otomatik `.zip`/`.rar` açma): UBL-TR e-Fatura/e-Arşiv XML, eski `.xls` (BIFF8) + `.xlsx` + `.csv`, taranmış fiş/fatura (Self-hosted PaddleOCR + vLLM), kira dekontu, SGK tahakkuk PDF.
  - NACE + firma hafızası + mevzuat motoru (KDV, Tevkifat, Stopaj, Damga Vergisi, Binek Araç %70/%30 KKEG, binek araç alımı kıst amortisman ve temel demirbaş).
  - **Bilanço (TDHP) işlem bazlı yevmiye fişi motoru** (açılış mizanı, devreden KDV ve dönem sonu kapanışları Faz 1'de Luca'da kalır), SMMM onay kuyruğu, fiş-içi ön denetim ve **Luca Excel/XML Fiş Aktarımı**.
- **Faz 1.5 — İşletme Defteri & Serbest Meslek Motoru:**
  - Tek taraflı gelir/gider defteri şeması, resmi GİB Defter-Beyan / Luca İşletme kategori eşleşmeleri ve Serbest Meslek için **tahsilat/ödeme esası (cash-basis)** desteği.
- **Faz 2 — Tam Kümülatif Defter, Banka, Şifreli Kasa & Evrak Otomasyonu:**
  - Açılış mizanı ve devreden KDV (`190`) içe aktarma, tam kümülatif mizan, kasa/banka ters bakiye kontrolü, dönem sonu KDV/yansıtma kapanışları.
  - **Finansman Gider Kısıtlaması (FGK — %10 KKEG)**, **Yurt İçi Asgari Kurumlar Vergisi (%10)**, **GEKAP** hesapları ve **Dernek/İktisadi İşletme** şablonları.
  - Banka ekstreleri (`.xls`/`.xlsx`/PDF/MT940) ve otomatik cari kapama (120/320) + POS/kredi kayıtları.
  - Z-raporları listesi, kira stopaj listesi, tam bordro/MUHSGK kırılımı, TCMB döviz kur değerlemesi (646/656), tam demirbaş amortisman tablosu.
  - **Şifreli Mükellef Kasası (GİB/SGK/İTO şifreleri + Mali Mühür bitiş uyarısı)**, **E-Tebligat süre takibi**, yapılandırma/BAĞ-KUR/mahsup takibi ve kurum evrak arşivi.
  - Mükellef evrak yükleme portalı + WhatsApp/Telegram/E-posta (`.eml`) kanalı + GİB/özel entegratör otomatik evrak çekme + eksik evrak ve mali takvim uyarıları.
  - Canlı iyzico/PayTR abonelik ödemesi, ofis içi Kanban görev takibi ve tek sayfa mükellef aylık özeti.
- **Faz 3 — İleri Mevzuat, Raporlama & GİB Hazırlığı:**
  - KDV İade listeleri (İndirilecek & Yüklenilen KDV Excel), İhracat (5 puan) & Üretim (1 puan) KV indirimi, SGK teşvik analizi, stok/SMM ve enflasyon düzeltmesi.
  - Risk & ön denetim analizi (100/131 kasa-ortaklar adat riski, ters bakiye, anormal KDV devri), otomatik cari mutabakat.
  - Doğrudan GİB BDP XML / e-Defter / Defter-Beyan adaptörleri ve Vergi Simülatörü ("What-If").

---

## 11. Geliştiriciye (Planlama Aşamasına) Bırakılan Teknik Seçimler

Aşağıdaki ayrıntılar mimari sınırları değiştirmediği için uygulama planlama aşamasında netleştirilecektir:
- Rust web/DB kütüphane ince ayarları (Axum + SQLx önerilir), migration aracı ve loglama/telemetri (`tracing`).
- Frontend UI bileşen kütüphanesi (Tailwind + shadcn/ui önerilir) ve durum yönetimi.
- GPU Worker içindeki kesin model sürümleri (ör. PaddleOCR v4 + Qwen2.5-VL-7B/32B) ve donanım boyutlandırması.
- Kesin Luca Excel şablon sütun eşleştirmeleri (ofisin kullandığı güncel Luca dışa/içe aktarım şablon dosyasına göre birebir doğrulanacaktır).
