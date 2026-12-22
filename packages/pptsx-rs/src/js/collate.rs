//! `localeCompare`: ordem alfabética das línguas latinas, sem os dados do ICU. Como na raiz do CLDR, a letra sem
//! acento decide primeiro, depois o acento, depois a caixa (minúscula antes): "Água" fica entre "Abril" e "Bahia".

use std::cmp::Ordering;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

/// O que conta como diferença (`Intl.Collator`): `a`×`á` só em Accent e Variant, `a`×`A` só em Case e Variant.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Sensitivity {
    Base,
    Accent,
    Case,
    #[default]
    Variant,
}

impl Sensitivity {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "base" => Some(Self::Base),
            "accent" => Some(Self::Accent),
            "case" => Some(Self::Case),
            "variant" => Some(Self::Variant),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Options {
    /// "item 2" antes de "item 10".
    pub numeric: bool,
    pub sensitivity: Sensitivity,
}

/// A ordem das variantes é a da comparação: espaço, símbolo, número, letra.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Unit {
    Space,
    Symbol(char),
    /// (quantidade de dígitos, dígitos): compara números de qualquer tamanho sem estourar um inteiro.
    Number(usize, String),
    Letter(char),
}

fn number(digits: &str) -> Unit {
    let significant = digits.trim_start_matches('0');
    Unit::Number(significant.len(), significant.to_string())
}

fn units(text: &str, numeric: bool) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut chars = text.nfd().filter(|c| !is_combining_mark(*c)).flat_map(char::to_lowercase).peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            let mut digits = c.to_string();
            while let Some(d) = chars.next_if(|d| numeric && d.is_ascii_digit()) {
                digits.push(d);
            }
            out.push(number(&digits));
            continue;
        }
        out.push(if c.is_whitespace() { Unit::Space } else if c.is_alphabetic() { Unit::Letter(c) } else { Unit::Symbol(c) });
    }
    out
}

/// Os acentos de cada caractere, na ordem do texto.
fn accents(text: &str) -> Vec<String> {
    text.nfd().fold(Vec::new(), |mut out, c| {
        match out.last_mut() {
            Some(marks) if is_combining_mark(c) => String::push(marks, c),
            _ => out.push(String::new()),
        }
        out
    })
}

fn capitals(text: &str) -> Vec<bool> {
    text.nfd().filter(|c| !is_combining_mark(*c)).map(char::is_uppercase).collect()
}

pub fn compare(a: &str, b: &str, options: Options) -> Ordering {
    let (by_accent, by_case) = match options.sensitivity {
        Sensitivity::Base => (false, false),
        Sensitivity::Accent => (true, false),
        Sensitivity::Case => (false, true),
        Sensitivity::Variant => (true, true),
    };
    units(a, options.numeric)
        .cmp(&units(b, options.numeric))
        .then_with(|| if by_accent { accents(a).cmp(&accents(b)) } else { Ordering::Equal })
        .then_with(|| if by_case { capitals(a).cmp(&capitals(b)) } else { Ordering::Equal })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut list: Vec<&str>, options: Options) -> Vec<&str> {
        list.sort_by(|a, b| compare(a, b, options));
        list
    }

    #[test]
    fn accented_words_sort_next_to_their_plain_letter() {
        assert_eq!(sorted(vec!["Zebra", "Água", "Bahia", "Ceará", "Abril"], Options::default()), ["Abril", "Água", "Bahia", "Ceará", "Zebra"]);
        assert_eq!(sorted(vec!["São Paulo", "Santos", "Sao Tomé"], Options::default()), ["Santos", "São Paulo", "Sao Tomé"]);
    }

    #[test]
    fn accent_and_then_case_only_break_ties() {
        assert_eq!(sorted(vec!["É", "é", "E", "e"], Options::default()), ["e", "E", "é", "É"]);
        assert_eq!(compare("á", "\u{61}\u{301}", Options::default()), Ordering::Equal, "composto e decomposto são o mesmo texto");
    }

    #[test]
    fn sensitivity_says_which_difference_counts() {
        let equal = |a, b, sensitivity| compare(a, b, Options { sensitivity, numeric: false }) == Ordering::Equal;
        assert!(equal("a", "Á", Sensitivity::Base) && !equal("a", "b", Sensitivity::Base));
        assert!(equal("a", "A", Sensitivity::Accent) && !equal("a", "á", Sensitivity::Accent));
        assert!(equal("a", "á", Sensitivity::Case) && !equal("a", "A", Sensitivity::Case));
    }

    #[test]
    fn numeric_compares_whole_numbers() {
        let numeric = Options { numeric: true, ..Options::default() };
        assert_eq!(sorted(vec!["item 10", "item 2", "item 1"], numeric), ["item 1", "item 2", "item 10"]);
        assert_eq!(sorted(vec!["item 10", "item 2"], Options::default()), ["item 10", "item 2"]);
    }
}
