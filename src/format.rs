use crate::error::WeiError;

pub const WEI_PER_ETHER: u128 = 1_000_000_000_000_000_000;

pub fn parse_wei(input: &str) -> Result<u128, WeiError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(WeiError::Empty);
    }
    if trimmed.starts_with('-') {
        return Err(WeiError::Negative);
    }

    let mut value = 0u128;
    for (index, byte) in trimmed.bytes().enumerate() {
        if !byte.is_ascii_digit() {
            return Err(WeiError::InvalidDigit { index });
        }
        let digit = u128::from(byte - b'0');
        value = value
            .checked_mul(10)
            .and_then(|current| current.checked_add(digit))
            .ok_or(WeiError::Overflow)?;
    }
    Ok(value)
}

pub fn format_wei(wei: u128) -> String {
    let whole = wei / WEI_PER_ETHER;
    let remainder = wei % WEI_PER_ETHER;
    if remainder == 0 {
        return whole.to_string();
    }

    let mut fraction = format!("{remainder:018}");
    while fraction.ends_with('0') {
        fraction.pop();
    }
    format!("{whole}.{fraction}")
}

#[cfg(test)]
mod tests {
    use super::{format_wei, parse_wei, WEI_PER_ETHER};
    use crate::error::WeiError;

    #[test]
    fn parses_zero() {
        assert_eq!(parse_wei("0"), Ok(0));
    }

    #[test]
    fn parses_trimmed_value() {
        assert_eq!(parse_wei(" 1000 "), Ok(1000));
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(parse_wei("   "), Err(WeiError::Empty));
    }

    #[test]
    fn rejects_negative_input() {
        assert_eq!(parse_wei("-1"), Err(WeiError::Negative));
    }

    #[test]
    fn reports_invalid_digit_position() {
        assert_eq!(
            parse_wei("12x4"),
            Err(WeiError::InvalidDigit { index: 2 })
        );
    }

    #[test]
    fn rejects_values_above_u128() {
        let too_large = "340282366920938463463374607431768211456";
        assert_eq!(parse_wei(too_large), Err(WeiError::Overflow));
    }

    #[test]
    fn formats_zero() {
        assert_eq!(format_wei(0), "0");
    }

    #[test]
    fn formats_whole_ether() {
        assert_eq!(format_wei(WEI_PER_ETHER), "1");
    }

    #[test]
    fn formats_fractional_ether() {
        assert_eq!(format_wei(1_234_500_000_000_000_000), "1.2345");
    }

    #[test]
    fn formats_one_wei() {
        assert_eq!(format_wei(1), "0.000000000000000001");
    }

    #[test]
    fn trims_trailing_zeroes() {
        assert_eq!(format_wei(1_200_000_000_000_000_000), "1.2");
    }

    #[test]
    fn keeps_internal_zeroes() {
        assert_eq!(format_wei(1_000_000_000_000_000_001), "1.000000000000000001");
    }
}
