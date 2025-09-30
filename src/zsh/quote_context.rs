use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QuoteStyle {
    /// No quotes used
    None,
    /// Single quotes: 'text'
    Single,
    /// Double quotes: "text"
    Double,
    /// Backslash escaping: text\ with\ spaces
    Backslash,
    /// Mixed quote styles detected
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuoteContext {
    /// Current quoting style in use
    pub quote_style: QuoteStyle,
    /// Whether current token requires escaping
    pub needs_escaping: bool,
    /// Characters that need escaping in current context
    pub escape_chars: Vec<char>,
}

#[derive(Error, Debug)]
pub enum QuoteContextError {
    #[error("Invalid quote character: {0}")]
    InvalidQuoteChar(char),
    #[error("Mismatched quotes in input")]
    MismatchedQuotes,
    #[error("Empty escape character list")]
    EmptyEscapeChars,
}

impl QuoteContext {
    pub fn new(
        quote_style: QuoteStyle,
        needs_escaping: bool,
        escape_chars: Vec<char>,
    ) -> Result<Self, QuoteContextError> {
        // Validation: escape characters must be valid for the selected quote style
        if needs_escaping && escape_chars.is_empty() {
            return Err(QuoteContextError::EmptyEscapeChars);
        }

        Ok(QuoteContext {
            quote_style,
            needs_escaping,
            escape_chars,
        })
    }

    /// Detect quote context from a token
    pub fn detect_from_token(token: &str) -> Result<Self, QuoteContextError> {
        if token.is_empty() {
            return Ok(QuoteContext {
                quote_style: QuoteStyle::None,
                needs_escaping: false,
                escape_chars: Vec::new(),
            });
        }

        let quote_style = Self::detect_quote_style(token)?;
        let needs_escaping = Self::token_needs_escaping(token);
        let escape_chars = Self::get_escape_chars_for_style(&quote_style);

        Self::new(quote_style, needs_escaping, escape_chars)
    }

    /// Detect the quote style used in a token
    fn detect_quote_style(token: &str) -> Result<QuoteStyle, QuoteContextError> {
        let has_single = token.contains('\'');
        let has_double = token.contains('"');
        let has_backslash = token.contains('\\');

        // Check for quotes at start/end of token
        let starts_with_single = token.starts_with('\'');
        let starts_with_double = token.starts_with('"');
        let ends_with_single = token.ends_with('\'');
        let ends_with_double = token.ends_with('"');

        match (starts_with_single, starts_with_double, ends_with_single, ends_with_double) {
            (true, false, true, false) => {
                // Single quoted: 'text'
                if Self::is_properly_quoted(token, '\'') {
                    Ok(QuoteStyle::Single)
                } else {
                    Err(QuoteContextError::MismatchedQuotes)
                }
            }
            (false, true, false, true) => {
                // Double quoted: "text"
                if Self::is_properly_quoted(token, '"') {
                    Ok(QuoteStyle::Double)
                } else {
                    Err(QuoteContextError::MismatchedQuotes)
                }
            }
            (true, true, _, _) | (_, _, true, true) => {
                // Mixed quotes
                Ok(QuoteStyle::Mixed)
            }
            _ => {
                // No quotes at boundaries, check for backslash escaping
                if has_backslash {
                    Ok(QuoteStyle::Backslash)
                } else if has_single || has_double {
                    Ok(QuoteStyle::Mixed)
                } else {
                    Ok(QuoteStyle::None)
                }
            }
        }
    }

    /// Check if a token is properly quoted with the given quote character
    fn is_properly_quoted(token: &str, quote_char: char) -> bool {
        if token.len() < 2 {
            return false;
        }

        if !token.starts_with(quote_char) || !token.ends_with(quote_char) {
            return false;
        }

        // Check for unescaped quotes inside
        let inner = &token[1..token.len()-1];
        let mut chars = inner.chars();
        let mut escaped = false;

        while let Some(ch) = chars.next() {
            if escaped {
                escaped = false;
                continue;
            }

            if ch == '\\' {
                escaped = true;
            } else if ch == quote_char {
                // Unescaped quote inside - not properly quoted
                return false;
            }
        }

        true
    }

    /// Check if a token needs escaping (contains special characters)
    fn token_needs_escaping(token: &str) -> bool {
        token.chars().any(|c| {
            matches!(c, ' ' | '\t' | '\n' | '$' | '&' | ';' | '(' | ')' | '[' | ']' | '\\' | '\'' | '"' | '|' | '<' | '>')
        })
    }

    /// Get escape characters for a given quote style
    fn get_escape_chars_for_style(style: &QuoteStyle) -> Vec<char> {
        match style {
            QuoteStyle::None => {
                vec![' ', '\t', '$', '&', ';', '(', ')', '[', ']', '\\', '\'', '"', '|', '<', '>']
            }
            QuoteStyle::Single => {
                vec!['\''] // Only single quotes need escaping inside single quotes
            }
            QuoteStyle::Double => {
                vec!['"', '$', '\\', '`'] // These need escaping inside double quotes
            }
            QuoteStyle::Backslash => {
                vec![' ', '\t', '$', '&', ';', '(', ')', '[', ']', '\\', '\'', '"', '|', '<', '>']
            }
            QuoteStyle::Mixed => {
                vec![' ', '\t', '$', '&', ';', '(', ')', '[', ']', '\\', '\'', '"', '|', '<', '>']
            }
        }
    }

    /// Apply the quote style to a completion text
    pub fn apply_quoting(&self, text: &str) -> String {
        if !self.needs_escaping || !Self::token_needs_escaping(text) {
            return text.to_string();
        }

        match self.quote_style {
            QuoteStyle::None | QuoteStyle::Backslash => {
                self.apply_backslash_escaping(text)
            }
            QuoteStyle::Single => {
                self.apply_single_quoting(text)
            }
            QuoteStyle::Double => {
                self.apply_double_quoting(text)
            }
            QuoteStyle::Mixed => {
                // Default to backslash escaping for mixed styles
                self.apply_backslash_escaping(text)
            }
        }
    }

    /// Apply backslash escaping
    fn apply_backslash_escaping(&self, text: &str) -> String {
        let mut result = String::new();

        for ch in text.chars() {
            if self.escape_chars.contains(&ch) {
                result.push('\\');
            }
            result.push(ch);
        }

        result
    }

    /// Apply single quote escaping
    fn apply_single_quoting(&self, text: &str) -> String {
        if text.contains('\'') {
            // For text containing single quotes, use double quotes or escaping
            if !text.contains('"') {
                format!("\"{}\"", text)
            } else {
                // Complex case: use $'...' quoting or backslash escaping
                self.apply_backslash_escaping(text)
            }
        } else {
            format!("'{}'", text)
        }
    }

    /// Apply double quote escaping
    fn apply_double_quoting(&self, text: &str) -> String {
        let mut result = String::with_capacity(text.len() + 2);
        result.push('"');

        for ch in text.chars() {
            if self.escape_chars.contains(&ch) {
                result.push('\\');
            }
            result.push(ch);
        }

        result.push('"');
        result
    }

    /// Check if this quote style is consistent with another
    pub fn is_consistent_with(&self, other: &QuoteContext) -> bool {
        match (&self.quote_style, &other.quote_style) {
            (QuoteStyle::None, QuoteStyle::None) => true,
            (QuoteStyle::Single, QuoteStyle::Single) => true,
            (QuoteStyle::Double, QuoteStyle::Double) => true,
            (QuoteStyle::Backslash, QuoteStyle::Backslash) => true,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quote_style_detection() {
        let cases = vec![
            ("'hello world'", QuoteStyle::Single),
            ("\"hello world\"", QuoteStyle::Double),
            ("hello\\ world", QuoteStyle::Backslash),
            ("hello world", QuoteStyle::None),
            ("'mixed\"quotes", QuoteStyle::Mixed),
        ];

        for (input, expected) in cases {
            let context = QuoteContext::detect_from_token(input).unwrap();
            assert_eq!(context.quote_style, expected, "Failed for input: {}", input);
        }
    }

    #[test]
    fn test_needs_escaping_detection() {
        let cases = vec![
            ("hello", false),
            ("hello world", true),
            ("hello$var", true),
            ("hello;world", true),
            ("simple_filename", false),
        ];

        for (input, expected) in cases {
            let needs_escaping = QuoteContext::token_needs_escaping(input);
            assert_eq!(needs_escaping, expected, "Failed for input: {}", input);
        }
    }

    #[test]
    fn test_quote_application() {
        let context = QuoteContext::new(
            QuoteStyle::Single,
            true,
            vec!['\''],
        ).unwrap();

        let result = context.apply_quoting("hello world");
        assert_eq!(result, "'hello world'");

        let context = QuoteContext::new(
            QuoteStyle::Backslash,
            true,
            vec![' '],
        ).unwrap();

        let result = context.apply_quoting("hello world");
        assert_eq!(result, "hello\\ world");
    }

    #[test]
    fn test_single_quote_with_embedded_quotes() {
        let context = QuoteContext::new(
            QuoteStyle::Single,
            true,
            vec!['\''],
        ).unwrap();

        let result = context.apply_quoting("it's a test");
        // Should use double quotes or escaping since single quote is embedded
        assert!(result.contains("it's a test"));
        assert!(result.starts_with('"') || result.contains('\\'));
    }

    #[test]
    fn test_mismatched_quotes() {
        let result = QuoteContext::detect_from_token("'mismatched\"");
        assert!(result.is_ok()); // Should detect as mixed, not error
        assert_eq!(result.unwrap().quote_style, QuoteStyle::Mixed);
    }

    #[test]
    fn test_consistency_check() {
        let context1 = QuoteContext::new(QuoteStyle::Single, false, vec![]).unwrap();
        let context2 = QuoteContext::new(QuoteStyle::Single, false, vec![]).unwrap();
        let context3 = QuoteContext::new(QuoteStyle::Double, false, vec![]).unwrap();

        assert!(context1.is_consistent_with(&context2));
        assert!(!context1.is_consistent_with(&context3));
    }
}