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
