use std::fmt;

use serde::{Deserialize, Serialize};

use crate::DomainError;

/// Validated 10-digit Turkish Vergi Kimlik Numarası (VKN).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Vkn(String);

impl Vkn {
    /// Parses and validates a 10-digit Turkish VKN using the official mod-10 checksum algorithm.
    pub fn parse(input: &str) -> Result<Self, DomainError> {
        let bytes = input.as_bytes();
        if bytes.len() != 10 || !bytes.iter().all(|b| b.is_ascii_digit()) {
            return Err(DomainError::InvalidVkn(input.to_string()));
        }

        let digits: [u32; 10] = std::array::from_fn(|i| u32::from(bytes[i] - b'0'));
        let mut sum = 0u32;

        for (idx, &digit) in digits.iter().take(9).enumerate() {
            let pos = (idx + 1) as u32; // 1..=9
            let exp = 10 - pos; // 9..=1
            let v1 = (digit + exp) % 10;
            let v2 = if v1 == 9 {
                9
            } else {
                (v1 * (1u32 << exp)) % 9
            };
            sum += v2;
        }

        let check = (10 - (sum % 10)) % 10;
        if digits[9] != check {
            return Err(DomainError::InvalidVkn(input.to_string()));
        }

        Ok(Self(input.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Vkn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Vkn {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Validated 11-digit Turkish T.C. Kimlik Numarası (TCKN).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tckn(String);

impl Tckn {
    /// Parses and validates an 11-digit Turkish TCKN using the official checksum rules.
    pub fn parse(input: &str) -> Result<Self, DomainError> {
        let bytes = input.as_bytes();
        if bytes.len() != 11 || !bytes.iter().all(|b| b.is_ascii_digit()) {
            return Err(DomainError::InvalidTckn(input.to_string()));
        }

        let digits: [i32; 11] = std::array::from_fn(|i| i32::from(bytes[i] - b'0'));
        if digits[0] == 0 {
            return Err(DomainError::InvalidTckn(input.to_string()));
        }

        let odd_sum = digits[0] + digits[2] + digits[4] + digits[6] + digits[8];
        let even_sum = digits[1] + digits[3] + digits[5] + digits[7];
        let tenth = (odd_sum * 7 - even_sum).rem_euclid(10);
        if digits[9] != tenth {
            return Err(DomainError::InvalidTckn(input.to_string()));
        }

        let first_ten_sum: i32 = digits[..10].iter().sum();
        let eleventh = first_ten_sum.rem_euclid(10);
        if digits[10] != eleventh {
            return Err(DomainError::InvalidTckn(input.to_string()));
        }

        Ok(Self(input.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Tckn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for Tckn {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
