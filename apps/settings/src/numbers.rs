//! 给人看的数：千位分隔与万 / 亿单位（生词本与列表仍用到；统计页已移除）。

use crate::i18n::tr;

/// 千位分隔：`12345` → `12,345`。
pub fn group_digits(value: u64) -> String {
    let separator = tr("numbers.thousands_separator");
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * separator.len());
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push_str(separator);
        }
        out.push(digit);
    }
    out
}

/// 一万以上的数拆成一位小数与单位：中文按万 / 亿进。
pub fn compact(value: u64) -> Option<(String, &'static str)> {
    if value < 10_000 {
        return None;
    }
    let units: &[(f64, &str)] = &[(1e8, "numbers.unit_2"), (1e4, "numbers.unit_1")];
    let value = value as f64;
    units
        .iter()
        .find(|(size, _)| value >= *size)
        .map(|(size, unit)| (trim_decimal(value / size), tr(unit)))
}

/// 一位小数，`.0` 去掉。
fn trim_decimal(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}

#[cfg(test)]
mod tests {
    use super::{compact, group_digits};

    #[test]
    fn numbers_read_in_chinese_units() {
        bamboo_slip_i18n::pin_locale("zh-Hans");
        assert_eq!(group_digits(1_234_567), "1,234,567");
        assert_eq!(compact(9_999), None);
        assert_eq!(compact(123_000).map(|(n, u)| format!("{n} {u}")), Some("12.3 万".to_owned()));
        assert_eq!(compact(250_000_000).map(|(n, u)| format!("{n} {u}")), Some("2.5 亿".to_owned()));
    }
}
