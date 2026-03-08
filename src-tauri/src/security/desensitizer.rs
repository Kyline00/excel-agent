use regex::Regex;
use std::sync::LazyLock;

struct Pattern { regex: Regex, replacement: &'static str }

/// PII patterns for desensitization before sending to external LLM.
/// NOTE: We intentionally do NOT desensitize amounts and company names
/// because they are critical context for financial operations.
/// Only truly sensitive PII (ID numbers, bank accounts, phone numbers) are masked.
static PII_PATTERNS: LazyLock<Vec<Pattern>> = LazyLock::new(|| vec![
    // Bank account numbers (16-19 digits)
    Pattern { regex: Regex::new(r"\b\d{16,19}\b").unwrap(), replacement: "[BANK_ACCT]" },
    // Chinese ID numbers (18 digits, last may be X)
    Pattern { regex: Regex::new(r"\b\d{17}[\dXx]\b").unwrap(), replacement: "[ID_NUM]" },
    // Chinese mobile phone numbers
    Pattern { regex: Regex::new(r"\b1[3-9]\d{9}\b").unwrap(), replacement: "[PHONE]" },
]);

pub fn desensitize(text: &str) -> String {
    let mut result = text.to_string();
    for p in PII_PATTERNS.iter() {
        result = p.regex.replace_all(&result, p.replacement).to_string();
    }
    result
}

/// Full desensitization including amounts and companies (for audit logs)
pub fn desensitize_full(text: &str) -> String {
    static FULL_PATTERNS: LazyLock<Vec<Pattern>> = LazyLock::new(|| vec![
        Pattern { regex: Regex::new(r"\b\d{16,19}\b").unwrap(), replacement: "[BANK_ACCT]" },
        Pattern { regex: Regex::new(r"\b\d{17}[\dXx]\b").unwrap(), replacement: "[ID_NUM]" },
        Pattern { regex: Regex::new(r"\b1[3-9]\d{9}\b").unwrap(), replacement: "[PHONE]" },
        Pattern { regex: Regex::new(r"[¥￥]\s*[\d,]+(?:\.\d{2})?").unwrap(), replacement: "[AMOUNT]" },
        Pattern { regex: Regex::new(r"[\x{4e00}-\x{9fa5}]{2,10}(?:有限公司|集团|股份)").unwrap(), replacement: "[COMPANY]" },
    ]);

    let mut result = text.to_string();
    for p in FULL_PATTERNS.iter() {
        result = p.regex.replace_all(&result, p.replacement).to_string();
    }
    result
}
