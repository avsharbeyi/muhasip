use chrono::NaiveDate;
use muhasip_domain::{AccountSource, BankTransaction, BankTxnDirection, CompanyAccount};
use muhasip_ledger::{
    build_daily_bank_vouchers, compute_trial_balance, verify_voucher_balance, ApprovalStatus,
    JournalEntry, JournalLine, OpeningBalance,
};
use rust_decimal::Decimal;
use std::str::FromStr;
use uuid::Uuid;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

#[test]
fn builds_separate_balanced_daily_vouchers_with_automatic_tdhp_routing() {
    let company_accounts = vec![
        CompanyAccount {
            root_code: "320".into(),
            account_code: "320.01.005".into(),
            name: "Anadolu Tedarik A.S.".into(),
            counterparty_vkn: Some("1234567890".into()),
            source: AccountSource::LucaImport,
        },
        CompanyAccount {
            root_code: "120".into(),
            account_code: "120.01.009".into(),
            name: "Marmara Musteri Ltd.".into(),
            counterparty_vkn: Some("9876543210".into()),
            source: AccountSource::LucaImport,
        },
    ];

    let txns = vec![
        // Day 1: 2026-03-15
        BankTransaction {
            txn_date: d(2026, 3, 15),
            description: "Üye İşyeri POS Tahsilatı".into(),
            amount_try: dec("4000.00"),
            direction: BankTxnDirection::Inflow,
            counterparty_vkn: None,
            reference: Some("POS-1".into()),
        },
        BankTransaction {
            txn_date: d(2026, 3, 15),
            description: "EFT Ücreti ve Komisyon".into(),
            amount_try: dec("35.50"),
            direction: BankTxnDirection::Outflow,
            counterparty_vkn: None,
            reference: Some("FEE-1".into()),
        },
        BankTransaction {
            txn_date: d(2026, 3, 15),
            description: "Marmara Musteri Tahsilat".into(),
            amount_try: dec("1500.00"),
            direction: BankTxnDirection::Inflow,
            counterparty_vkn: Some("9876543210".into()),
            reference: None,
        },
        // Day 2: 2026-03-16
        BankTransaction {
            txn_date: d(2026, 3, 16),
            description: "SGK Prim Ödemesi".into(),
            amount_try: dec("8200.00"),
            direction: BankTxnDirection::Outflow,
            counterparty_vkn: None,
            reference: Some("SGK-03".into()),
        },
        BankTransaction {
            txn_date: d(2026, 3, 16),
            description: "GİB KDV Vergi Ödemesi".into(),
            amount_try: dec("2100.00"),
            direction: BankTxnDirection::Outflow,
            counterparty_vkn: None,
            reference: None,
        },
        BankTransaction {
            txn_date: d(2026, 3, 16),
            description: "Anadolu Tedarik Fatura Ödemesi".into(),
            amount_try: dec("3000.00"),
            direction: BankTxnDirection::Outflow,
            counterparty_vkn: Some("1234567890".into()),
            reference: None,
        },
        BankTransaction {
            txn_date: d(2026, 3, 16),
            description: "Bilinmeyen Tedarikçi Ödemesi".into(),
            amount_try: dec("500.00"),
            direction: BankTxnDirection::Outflow,
            counterparty_vkn: None,
            reference: None,
        },
    ];

    let vouchers = build_daily_bank_vouchers("102.01", &txns, &company_accounts)
        .expect("daily bank vouchers should build");

    // Strict e-Defter rule: 2 distinct days -> 2 separate balanced vouchers
    assert_eq!(vouchers.len(), 2);

    assert_eq!(vouchers[0].posting_date, d(2026, 3, 15));
    assert_eq!(vouchers[0].document_date, d(2026, 3, 15));
    verify_voucher_balance(&vouchers[0]).expect("day 1 voucher must balance");

    assert_eq!(vouchers[1].posting_date, d(2026, 3, 16));
    assert_eq!(vouchers[1].document_date, d(2026, 3, 16));
    verify_voucher_balance(&vouchers[1]).expect("day 2 voucher must balance");

    // Verify Day 1 routing: 108.01 (Cr), 780.01 (Dr), 120.01.009 (Cr)
    assert!(vouchers[0]
        .lines
        .iter()
        .any(|l| l.account_code == "108.01" && l.credit_try == dec("4000.00")));
    assert!(vouchers[0]
        .lines
        .iter()
        .any(|l| l.account_code == "780.01" && l.debit_try == dec("35.50")));
    assert!(vouchers[0]
        .lines
        .iter()
        .any(|l| l.account_code == "120.01.009" && l.credit_try == dec("1500.00")));

    // Verify Day 2 routing: 361.01 (Dr), 360.01 (Dr), 320.01.005 (Dr), 320.01 fallback (Dr)
    assert!(vouchers[1]
        .lines
        .iter()
        .any(|l| l.account_code == "361.01" && l.debit_try == dec("8200.00")));
    assert!(vouchers[1]
        .lines
        .iter()
        .any(|l| l.account_code == "360.01" && l.debit_try == dec("2100.00")));
    assert!(vouchers[1]
        .lines
        .iter()
        .any(|l| l.account_code == "320.01.005" && l.debit_try == dec("3000.00")));
    assert!(vouchers[1]
        .lines
        .iter()
        .any(|l| l.account_code == "320.01" && l.debit_try == dec("500.00")));
}

#[test]
fn cumulative_mizan_computes_balances_ignores_draft_and_memo_and_flags_negative_cash() {
    let opening = vec![
        OpeningBalance {
            account_code: "100.01".into(),
            debit_try: dec("1000.00"),
            credit_try: Decimal::ZERO,
        },
        OpeningBalance {
            account_code: "500.01".into(),
            debit_try: Decimal::ZERO,
            credit_try: dec("1000.00"),
        },
    ];

    // Approved entry that spends 1500 TRY from 100.01 Cash (causing -500 credit balance!)
    // plus a 950/951 memo pair that MUST be excluded from Mizan real lines.
    let approved_entry = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: d(2026, 3, 20),
        posting_date: d(2026, 3, 20),
        entry_version: 1,
        approval_status: ApprovalStatus::Approved,
        description: "Nakit Gider Ödemesi".into(),
        lines: vec![
            JournalLine {
                account_code: "770.01".into(),
                description: "Genel Yönetim Gideri".into(),
                debit_try: dec("1500.00"),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "100.01".into(),
                description: "Kasa Çıkışı".into(),
                debit_try: Decimal::ZERO,
                credit_try: dec("1500.00"),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "950.01".into(),
                description: "KKEG Nazım Borç".into(),
                debit_try: dec("450.00"),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: true,
            },
            JournalLine {
                account_code: "951.01".into(),
                description: "KKEG Nazım Alacak".into(),
                debit_try: Decimal::ZERO,
                credit_try: dec("450.00"),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: true,
            },
        ],
    };

    // Draft entry must NOT affect Mizan
    let draft_entry = JournalEntry {
        id: Uuid::new_v4(),
        document_id: Uuid::new_v4(),
        document_date: d(2026, 3, 21),
        posting_date: d(2026, 3, 21),
        entry_version: 1,
        approval_status: ApprovalStatus::Draft,
        description: "Taslak Fiş".into(),
        lines: vec![
            JournalLine {
                account_code: "100.01".into(),
                description: "Taslak Giriş".into(),
                debit_try: dec("9999.00"),
                credit_try: Decimal::ZERO,
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
            JournalLine {
                account_code: "600.01".into(),
                description: "Taslak Satış".into(),
                debit_try: Decimal::ZERO,
                credit_try: dec("9999.00"),
                orig_currency: None,
                orig_amount: None,
                fx_rate: None,
                is_memo_account: false,
            },
        ],
    };

    let report = compute_trial_balance(&opening, &[approved_entry, draft_entry]);

    assert!(report.is_balanced);
    assert_eq!(report.grand_debit_try, dec("2500.00"));
    assert_eq!(report.grand_credit_try, dec("2500.00"));

    // Memo accounts 950/951 and Draft 600.01 must NOT appear
    assert!(!report.rows.iter().any(|r| r.account_code.starts_with("95")));
    assert!(!report.rows.iter().any(|r| r.account_code == "600.01"));

    // 100.01 Cash has 1000 Dr, 1500 Cr -> 500 Cr balance -> MUST flag NegativeCashOrBankBalance
    let cash_row = report
        .rows
        .iter()
        .find(|r| r.account_code == "100.01")
        .expect("100.01 row");
    assert_eq!(cash_row.total_debit_try, dec("1000.00"));
    assert_eq!(cash_row.total_credit_try, dec("1500.00"));
    assert_eq!(cash_row.debit_balance_try, Decimal::ZERO);
    assert_eq!(cash_row.credit_balance_try, dec("500.00"));

    assert_eq!(report.warnings.len(), 1);
    assert_eq!(report.warnings[0].account_code, "100.01");
    assert_eq!(report.warnings[0].code, "NegativeCashOrBankBalance");
}
