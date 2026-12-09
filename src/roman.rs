use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RomanError {
    Empty,
    InvalidCharacter(char),
    OutOfRange(u32),
    NonCanonical(String),
    Unrepresentable(u32),
}

impl fmt::Display for RomanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RomanError::Empty => write!(f, "input is empty"),
            RomanError::InvalidCharacter(ch) => write!(f, "invalid Roman symbol: {}", ch),
            RomanError::OutOfRange(value) => write!(f, "value outside 1..3999: {}", value),
            RomanError::NonCanonical(text) => write!(f, "not canonical Roman notation: {}", text),
            RomanError::Unrepresentable(value) => write!(f, "cannot represent value: {}", value),
        }
    }
}

pub struct RomanTable {
    values: HashMap<char, u32>,
}

impl RomanTable {
    pub fn new() -> Self {
        let mut values = HashMap::new();
        for (symbol, value) in [
            ('I', 1),
            ('V', 5),
            ('X', 10),
            ('L', 50),
            ('C', 100),
            ('D', 500),
            ('M', 1000),
        ] {
            values.insert(symbol, value);
        }
        Self { values }
    }

    pub fn value(&self, symbol: char) -> Option<u32> {
        self.values.get(&symbol).copied()
    }
}

impl Default for RomanTable {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_roman(input: &str) -> Result<u32, RomanError> {
    let table = RomanTable::new();
    parse_with_table(input, &table)
}

fn parse_with_table(input: &str, table: &RomanTable) -> Result<u32, RomanError> {
    let text = input.trim();
    if text.is_empty() {
        return Err(RomanError::Empty);
    }

    let mut values = Vec::with_capacity(text.len());
    for symbol in text.chars() {
        let value = table.value(symbol).ok_or(RomanError::InvalidCharacter(symbol))?;
        values.push(value);
    }

    let mut total: i64 = 0;
    for index in 0..values.len() {
        let current = values[index] as i64;
        let next = values.get(index + 1).copied().unwrap_or(0) as i64;
        if current < next {
            total -= current;
        } else {
            total += current;
        }
    }

    if total <= 0 || total > 3999 {
        return Err(RomanError::OutOfRange(total.max(0) as u32));
    }

    let value = total as u32;
    let canonical = to_roman(value).map_err(|_| RomanError::OutOfRange(value))?;
    if canonical != text {
        return Err(RomanError::NonCanonical(text.to_string()));
    }

    Ok(value)
}

pub fn to_roman(value: u32) -> Result<String, RomanError> {
    if value == 0 || value > 3999 {
        return Err(RomanError::Unrepresentable(value));
    }

    const PAIRS: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];

    let mut remaining = value;
    let mut output = String::new();
    for (amount, symbol) in PAIRS {
        while remaining >= amount {
            output.push_str(symbol);
            remaining -= amount;
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_numeral() {
        assert_eq!(parse_roman("MCMXCIV"), Ok(1994));
    }

    #[test]
    fn formats_known_value() {
        assert_eq!(to_roman(2024), Ok(String::from("MMXXIV")));
    }
}
