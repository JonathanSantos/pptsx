//! RegExp do JS sobre o crate `regex`: o suficiente para o que decks e DS fazem com texto
//! (split por espaço, limpeza, extração de número). Sem lookaround nem backreference.

use std::cell::Cell;
use std::rc::Rc;

use super::interp::Interp;
use super::value::*;
use super::{R, fail};

pub struct JsRegex {
    pub source: String,
    pub flags: String,
    pub re: regex::Regex,
    /// `lastIndex` (em caracteres) das flags g/y.
    pub last: Cell<usize>,
}

impl JsRegex {
    pub fn global(&self) -> bool {
        self.flags.contains('g')
    }

    fn sticky(&self) -> bool {
        self.flags.contains('y')
    }
}

/// Padrão do JS → sintaxe do crate `regex` (flags inline; `/` escapada vira `/`).
pub fn compile(source: &str, flags: &str) -> Result<JsRegex, String> {
    let mut inline = String::new();
    for (js, rs) in [('i', 'i'), ('m', 'm'), ('s', 's')] {
        if flags.contains(js) {
            inline.push(rs);
        }
    }
    let body = source.replace("\\/", "/");
    let pattern = if inline.is_empty() { body } else { format!("(?{inline}){body}") };
    let re = regex::Regex::new(&pattern).map_err(|e| format!("regex /{source}/ não suportada: {}", e.to_string().lines().last().unwrap_or("")))?;
    Ok(JsRegex { source: source.to_string(), flags: flags.to_string(), re, last: Cell::new(0) })
}

pub fn regex_val(r: JsRegex) -> Value {
    Value::Regex(Rc::new(r))
}

fn char_to_byte(s: &str, chars: usize) -> usize {
    s.char_indices().nth(chars).map_or(s.len(), |(b, _)| b)
}

fn byte_to_char(s: &str, byte: usize) -> usize {
    s[..byte].chars().count()
}

thread_local! {
    /// `index`, `input` e `groups` dos arrays de exec/match (o array do JS tem essas propriedades; o daqui
    /// não guarda propriedades, então ficam ao lado, pelo endereço, conferido pelo Weak).
    static MATCH_INFO: std::cell::RefCell<Vec<MatchInfo>> = const { std::cell::RefCell::new(Vec::new()) };
}

struct MatchInfo {
    array: std::rc::Weak<std::cell::RefCell<Vec<Value>>>,
    index: f64,
    input: Rc<str>,
    groups: Value,
}

/// `index`/`input`/`groups` de um array de resultado de regex, se for um.
pub fn match_prop(a: &Rc<std::cell::RefCell<Vec<Value>>>, key: &str) -> Option<Value> {
    MATCH_INFO.with(|m| {
        let mut m = m.borrow_mut();
        m.retain(|info| info.array.strong_count() > 0);
        m.iter().find(|info| info.array.upgrade().is_some_and(|x| Rc::ptr_eq(&x, a))).map(|info| match key {
            "index" => Value::Num(info.index),
            "groups" => info.groups.clone(),
            _ => Value::Str(info.input.clone()),
        })
    })
}

/// Os grupos com nome (`(?<ano>\d+)`) num objeto; undefined quando a regex não tem nenhum, como no JS.
fn named_groups(re: &regex::Regex, caps: &regex::Captures) -> Value {
    let groups: Obj = re.capture_names().flatten().map(|name| (Rc::from(name), caps.name(name).map_or(Value::Undefined, |m| str_val(m.as_str())))).collect();
    if groups.is_empty() { Value::Undefined } else { obj_val(groups) }
}

/// Resultado de exec: [casamento, grupos…] (grupo ausente = undefined), com `index`, `input` e `groups`.
fn match_array(re: &regex::Regex, caps: &regex::Captures, s: &str) -> Value {
    let v = arr_val(caps.iter().map(|m| m.map_or(Value::Undefined, |m| str_val(m.as_str()))).collect());
    if let (Value::Array(a), Some(m)) = (&v, caps.get(0)) {
        let index = byte_to_char(s, m.start()) as f64;
        let info = MatchInfo { array: Rc::downgrade(a), index, input: Rc::from(s), groups: named_groups(re, caps) };
        MATCH_INFO.with(|all| all.borrow_mut().push(info));
    }
    v
}

pub fn exec(r: &JsRegex, s: &str) -> Value {
    let start = if r.global() || r.sticky() { char_to_byte(s, r.last.get()) } else { 0 };
    if start > s.len() {
        r.last.set(0);
        return Value::Null;
    }
    match r.re.captures_at(s, start) {
        Some(caps) if !r.sticky() || caps.get(0).is_some_and(|m| m.start() == start) => {
            if r.global() || r.sticky() {
                let end = caps.get(0).map_or(start, |m| m.end());
                let next = if end == start { byte_to_char(s, end) + 1 } else { byte_to_char(s, end) };
                r.last.set(next);
            }
            match_array(&r.re, &caps, s)
        }
        _ => {
            r.last.set(0);
            Value::Null
        }
    }
}

pub fn regex_prop(r: &Rc<JsRegex>, key: &str) -> Value {
    let this = Value::Regex(r.clone());
    match key {
        "source" => str_val(&r.source),
        "flags" => str_val(&r.flags),
        "global" => Value::Bool(r.global()),
        "lastIndex" => Value::Num(r.last.get() as f64),
        "test" => super::builtins::native("test", |_, this, a| {
            let Value::Regex(r) = this else { return Ok(Value::Bool(false)) };
            let s = a.first().map(Value::to_js_string).unwrap_or_default();
            Ok(Value::Bool(!matches!(exec(r, &s), Value::Null)))
        }, this),
        "exec" => super::builtins::native("exec", |_, this, a| {
            let Value::Regex(r) = this else { return Ok(Value::Null) };
            Ok(exec(r, &a.first().map(Value::to_js_string).unwrap_or_default()))
        }, this),
        "toString" => super::builtins::native("toString", |_, this, _| Ok(str_val(&this.to_js_string())), this),
        _ => Value::Undefined,
    }
}

// ───────────── métodos de string com regex ─────────────

pub fn split(s: &str, r: &JsRegex, limit: usize) -> Value {
    // Como no JS: grupos de captura entram no resultado.
    let mut out = Vec::new();
    let mut last = 0;
    for caps in r.re.captures_iter(s) {
        let m = caps.get(0).expect("grupo 0");
        if m.start() == m.end() && (m.start() == 0 || m.start() == s.len()) {
            continue;
        }
        out.push(str_val(&s[last..m.start()]));
        for g in caps.iter().skip(1) {
            out.push(g.map_or(Value::Undefined, |g| str_val(g.as_str())));
        }
        last = m.end();
    }
    out.push(str_val(&s[last..]));
    if s.is_empty() && r.re.is_match("") {
        out.clear();
    }
    out.truncate(limit);
    arr_val(out)
}

/// `$1`…`$99`, `$<nome>`, `$&`, `$$` na string de substituição.
fn expand(template: &str, re: &regex::Regex, caps: &regex::Captures) -> String {
    let mut out = String::new();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '$' {
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            Some('$') => {
                chars.next();
                out.push('$');
            }
            Some('&') => {
                chars.next();
                out.push_str(caps.get(0).map_or("", |m| m.as_str()));
            }
            Some('<') => {
                let rest: String = chars.clone().skip(1).collect();
                // Sem o `>` (ou sem grupo com nome na regex), o JS deixa o texto como está.
                let Some((name, _)) = rest.split_once('>').filter(|_| re.capture_names().flatten().next().is_some()) else {
                    out.push('$');
                    continue;
                };
                chars.nth(name.chars().count() + 1);
                out.push_str(caps.name(name).map_or("", |m| m.as_str()));
            }
            Some(d) if d.is_ascii_digit() => {
                let mut n = String::new();
                while let Some(d) = chars.peek().copied().filter(char::is_ascii_digit) {
                    n.push(d);
                    chars.next();
                    if n.len() == 2 {
                        break;
                    }
                }
                let idx: usize = n.parse().unwrap_or(0);
                out.push_str(caps.get(idx).map_or("", |m| m.as_str()));
            }
            _ => out.push('$'),
        }
    }
    out
}

pub fn replace(it: &mut Interp, s: &str, r: &JsRegex, replacement: &Value, all: bool) -> R<Value> {
    if all && !r.global() {
        return fail("replaceAll com regex precisa da flag g");
    }
    let global = all || r.global();
    let mut out = String::new();
    let mut last = 0;
    for caps in r.re.captures_iter(s) {
        let m = caps.get(0).expect("grupo 0");
        out.push_str(&s[last..m.start()]);
        let rep = match replacement {
            Value::Func(_) => {
                let mut args: Vec<Value> = caps.iter().map(|g| g.map_or(Value::Undefined, |g| str_val(g.as_str()))).collect();
                args.push(Value::Num(byte_to_char(s, m.start()) as f64));
                args.push(str_val(s));
                args.extend(Some(named_groups(&r.re, &caps)).filter(|groups| !groups.is_nullish()));
                it.call(replacement, args)?.to_js_string()
            }
            other => expand(&other.to_js_string(), &r.re, &caps),
        };
        out.push_str(&rep);
        last = m.end();
        if !global {
            break;
        }
    }
    out.push_str(&s[last..]);
    Ok(str_val(&out))
}

pub fn string_match(s: &str, r: &JsRegex) -> Value {
    if !r.global() {
        r.last.set(0);
        return exec(r, s);
    }
    let all: Vec<Value> = r.re.find_iter(s).map(|m| str_val(m.as_str())).collect();
    if all.is_empty() { Value::Null } else { arr_val(all) }
}

pub fn match_all(s: &str, r: &JsRegex) -> Value {
    arr_val(r.re.captures_iter(s).map(|c| match_array(&r.re, &c, s)).collect())
}

pub fn search(s: &str, r: &JsRegex) -> Value {
    Value::Num(r.re.find(s).map_or(-1.0, |m| byte_to_char(s, m.start()) as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn re(source: &str, flags: &str) -> JsRegex {
        compile(source, flags).expect("regex válida")
    }

    fn strings(v: &Value) -> Vec<String> {
        match v {
            Value::Array(items) => items.borrow().iter().map(Value::to_js_string).collect(),
            other => panic!("esperava array, veio {}", other.to_js_string()),
        }
    }

    #[test]
    fn compile_maps_js_flags_and_unescapes_the_slash() {
        assert!(re("a\\/b", "").re.is_match("a/b"));
        assert!(re("abc", "i").re.is_match("ABC"));
        assert!(re("^b$", "m").re.is_match("a\nb"));
        assert!(re("global", "gy").global());
    }

    #[test]
    fn compile_reports_lookaround_as_unsupported() {
        let err = compile("\\B(?=(\\d{3})+(?!\\d))", "g").err().expect("lookahead não existe no crate regex");
        assert!(err.contains("não suportada"), "{err}");
    }

    #[test]
    fn expand_handles_groups_whole_match_and_escaped_dollar() {
        let r = re("(\\w+)@(\\w+)", "");
        let caps = r.re.captures("ana@acme").expect("casa");
        assert_eq!(expand("$2:$1 [$&] $$ $x", &r.re, &caps), "acme:ana [ana@acme] $ $x");
    }

    #[test]
    fn named_groups_reach_the_match_and_the_replacement() {
        let r = re(r"(?<ano>\d{4})-(?<mes>\d{2})(?<dia>-\d{2})?", "");
        let found = exec(&r, "em 2026-12");
        let Value::Array(items) = &found else { panic!("casou") };
        let Some(Value::Object(groups)) = match_prop(items, "groups") else { panic!("groups é um objeto") };
        assert_eq!((groups["ano"].to_js_string(), groups["mes"].to_js_string()), ("2026".into(), "12".into()));
        assert!(matches!(groups["dia"], Value::Undefined), "grupo que não casou existe e é undefined");
        let caps = r.re.captures("2026-12").expect("casa");
        assert_eq!(expand("$<mes>/$<ano>$<nada> $<aberto", &r.re, &caps), "12/2026 $<aberto");
    }

    #[test]
    fn a_regex_without_named_groups_has_no_groups() {
        let r = re(r"(\d+)", "");
        let found = exec(&r, "a1");
        let Value::Array(items) = &found else { panic!("casou") };
        assert!(matches!(match_prop(items, "groups"), Some(Value::Undefined)));
        assert_eq!(expand("$<x>", &r.re, &r.re.captures("1").expect("casa")), "$<x>");
    }

    #[test]
    fn split_keeps_captured_groups_like_js() {
        assert_eq!(strings(&split("a, b,c", &re(",\\s*", ""), usize::MAX)), ["a", "b", "c"]);
        assert_eq!(strings(&split("a1b2c", &re("(\\d)", ""), usize::MAX)), ["a", "1", "b", "2", "c"]);
        assert_eq!(strings(&split("a,b,", &re(",", ""), usize::MAX)), ["a", "b", ""]);
    }

    #[test]
    fn split_by_empty_regex_gives_characters_and_empty_string_rules_follow_js() {
        assert_eq!(strings(&split("abç", &re("", ""), usize::MAX)), ["a", "b", "ç"]);
        // "".split(/,/) → [""]; "".split(/(?:)/) → [].
        assert_eq!(strings(&split("", &re(",", ""), usize::MAX)), [""]);
        assert!(strings(&split("", &re("", ""), usize::MAX)).is_empty());
    }

    #[test]
    fn split_honours_the_limit() {
        assert_eq!(strings(&split("a,b,c", &re(",", ""), 2)), ["a", "b"]);
    }

    #[test]
    fn search_returns_char_index_not_byte_index() {
        assert_eq!(search("çãab", &re("ab", "")).to_js_string(), "2");
        assert_eq!(search("abc", &re("z", "")).to_js_string(), "-1");
    }

    #[test]
    fn global_match_lists_all_and_no_match_is_null() {
        assert_eq!(strings(&string_match("a1b22", &re("\\d+", "g"))), ["1", "22"]);
        assert!(matches!(string_match("abc", &re("\\d", "g")), Value::Null));
    }
}
