//! Shims somente leitura de `node:fs`, `node:path` e `node:url`: design systems leem guias e
//! listam ícones ao carregar. Escrever, executar processos ou acessar a rede continua fora.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use super::builtins::native;
use super::value::*;
use super::{R, fail};

fn arg_str(a: &[Value], i: usize) -> String {
    a.get(i).map(Value::to_js_string).unwrap_or_default()
}

/// Aceita caminho ou URL `file://` (o resultado de `new URL(...)` aqui já é caminho). `file:///C:/x` (Windows)
/// perde a barra antes da letra do disco.
fn to_path(s: &str) -> PathBuf {
    let Some(rest) = s.strip_prefix("file://") else { return PathBuf::from(s) };
    let bytes = rest.as_bytes();
    let drive = bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':';
    PathBuf::from(if drive { &rest[1..] } else { rest })
}

/// Caminho relativo vale a partir do arquivo que chama (o deck ou o módulo do DS), como `import` e `Image`:
/// pelo diretório de onde o comando roda, o mesmo deck acharia ou não os dados (e o MCP roda de outra pasta).
fn resolve(it: &super::Interp, raw: &str) -> PathBuf {
    let path = to_path(raw);
    if path.is_absolute() {
        return path;
    }
    match it.modules.get(it.cur).map(|m| m.path.as_path()).filter(|p| !super::module::is_embedded(p)).and_then(Path::parent) {
        Some(dir) => normalize(&dir.join(path)),
        None => path,
    }
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn path_str(p: &Path) -> Value {
    str_val(&p.display().to_string())
}

fn module(entries: &[(&'static str, NativeFn)]) -> Obj {
    let mut o = Obj::new();
    for (name, f) in entries {
        o.insert(Rc::from(*name), native(name, *f, Value::Undefined));
    }
    o
}

fn read_only(_: &mut super::Interp, _: &Value, _: &[Value]) -> R<Value> {
    fail("decks só podem LER arquivos (escrita e processos não existem aqui)")
}

/// Caminho que o deck pode ler (ver `Interp::allows`), anotado como lido; fora do alcance, erro com o caminho.
fn allowed(it: &mut super::Interp, path: &Path) -> R<()> {
    if it.allows(path) {
        it.reads.push(path.to_path_buf());
        return Ok(());
    }
    fail(format!("{}: fora do alcance do deck (leitura só na pasta do deck, da config, dos módulos importados e em node_modules)", path.display()))
}

// ───────────── readCsv / readJson (de `pptsx`) ─────────────

/// Lê um arquivo de dados ao lado de quem chama (o deck ou o módulo do DS), no mesmo alcance do `readFileSync`.
fn read_data(it: &mut super::Interp, raw: &str, what: &str) -> R<String> {
    if raw.trim().is_empty() {
        return fail(format!("{what} precisa do caminho do arquivo (relativo ao deck, ex.: './dados/vendas.csv')"));
    }
    let path = resolve(it, raw);
    allowed(it, &path)?;
    let text = fs::read_to_string(&path).or_else(|e| fail(format!("{what}: {}: {e}", path.display())))?;
    Ok(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
}

/// `readJson('./dados.json')`: o JSON do arquivo, já como objeto.
pub fn read_json(it: &mut super::Interp, _: &Value, a: &[Value]) -> R<Value> {
    let raw = a.first().map(Value::to_js_string).unwrap_or_default();
    let text = read_data(it, &raw, "readJson")?;
    super::builtins::parse_json(&text).map_or_else(|| fail(format!("readJson: {raw} não é um JSON válido")), Ok)
}

/// `readCsv('./vendas.csv', { separator?, numbers?, decimal? })`: uma linha por objeto, com as chaves do cabeçalho.
/// Os valores são texto; `numbers: true` converte os que são número e faz da célula vazia `null` (o dado que falta,
/// não zero). O separador padrão é a vírgula, ou o ponto e vírgula quando o cabeçalho só tem ele (o CSV do Excel em
/// português); com `;`, o decimal é a vírgula (`"1.234,5"` → 1234.5), a não ser que `decimal: '.'` diga outra coisa.
pub fn read_csv(it: &mut super::Interp, _: &Value, a: &[Value]) -> R<Value> {
    let raw = a.first().map(Value::to_js_string).unwrap_or_default();
    let text = read_data(it, &raw, "readCsv")?;
    let option = |k: &str| match a.get(1) {
        Some(Value::Object(o)) => o.get(k).cloned(),
        _ => None,
    };
    let separator = option("separator").map(|v| v.to_js_string()).and_then(|s| s.chars().next()).unwrap_or_else(|| guess_separator(&text));
    let numbers = option("numbers").is_some_and(|v| v.truthy());
    let decimal = option("decimal").map(|v| v.to_js_string()).and_then(|s| s.chars().next()).unwrap_or(if separator == ';' { ',' } else { '.' });
    let rows = parse_csv(&text, separator);
    let Some((header, body)) = rows.split_first() else { return Ok(arr_val(Vec::new())) };
    let header: Vec<String> = header.iter().map(|h| h.trim().to_string()).collect();
    let cell = |v: &str| {
        if !numbers {
            return str_val(v);
        }
        if v.trim().is_empty() {
            return Value::Null;
        }
        parse_number(v, decimal).map_or_else(|| str_val(v), Value::Num)
    };
    let objects = body
        .iter()
        .filter(|row| row.iter().any(|v| !v.trim().is_empty()))
        .map(|row| {
            let mut o = Obj::new();
            for (i, key) in header.iter().enumerate() {
                o.insert(Rc::from(key.as_str()), row.get(i).map_or(str_val(""), |v| cell(v)));
            }
            obj_val(o)
        })
        .collect();
    Ok(arr_val(objects))
}

/// A parte inteira com milhar no padrão certo (`1.234.567`): 1 a 3 dígitos e depois grupos de exatamente 3.
fn grouped(int: &str, group: char) -> bool {
    let digits = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit());
    let mut parts = int.strip_prefix('-').unwrap_or(int).split(group);
    parts.next().is_some_and(|first| digits(first) && first.len() <= 3) && parts.all(|p| digits(p) && p.len() == 3)
}

/// Um número do CSV com este separador decimal: com `,`, o ponto é de milhar (`"1.234,5"`); com `.`, a vírgula é
/// (`"1,234.5"`). O milhar só vale no padrão de milhar: `"3.5"` num CSV de vírgula decimal (ou `"1,5"` num de
/// ponto) é ambíguo e fica texto, em vez de virar 35 ou 15 calado.
fn parse_number(raw: &str, decimal: char) -> Option<f64> {
    let t = raw.trim();
    let group = if decimal == ',' { '.' } else { ',' };
    let (int, frac) = t.split_once(decimal).map_or((t, None), |(i, f)| (i, Some(f)));
    if int.contains(group) && !grouped(int, group) {
        return None;
    }
    if frac.is_some_and(|f| f.contains(group) || f.contains(decimal)) {
        return None;
    }
    let plain = format!("{}{}", int.replace(group, ""), frac.map(|f| format!(".{f}")).unwrap_or_default());
    plain.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Vírgula, a não ser que a 1ª linha tenha ponto e vírgula e nenhuma vírgula.
fn guess_separator(text: &str) -> char {
    let first = text.lines().next().unwrap_or("");
    if first.contains(';') && !first.contains(',') { ';' } else { ',' }
}

/// CSV (RFC 4180): campos entre aspas podem ter separador, quebra de linha e `""` (uma aspa); CRLF ou LF.
fn parse_csv(text: &str, separator: char) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' if quoted => quoted = false,
            '"' if field.is_empty() => quoted = true,
            c if c == separator && !quoted => row.push(std::mem::take(&mut field)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

pub fn node_module(spec: &str) -> Option<Obj> {
    let name = spec.strip_prefix("node:").unwrap_or(spec);
    Some(match name {
        "fs" | "fs/promises" => {
            let mut m = module(&[
                ("readFileSync", |it, _, a| {
                    let path = resolve(it, &arg_str(a, 0));
                    allowed(it, &path)?;
                    fs::read_to_string(&path).map(|s| str_val(&s)).or_else(|e| fail(format!("{}: {e}", path.display())))
                }),
                // existsSync não lê conteúdo: um DS sonda fontes do sistema com ele
                // (ds-orbit/src/fonts.ts), então fica livre; readFileSync e readdirSync não.
                ("existsSync", |it, _, a| Ok(Value::Bool(resolve(it, &arg_str(a, 0)).exists()))),
                ("readdirSync", |it, _, a| {
                    let path = resolve(it, &arg_str(a, 0));
                    allowed(it, &path)?;
                    let mut names: Vec<String> = match fs::read_dir(&path) {
                        Ok(entries) => entries.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect(),
                        Err(e) => return fail(format!("{}: {e}", path.display())),
                    };
                    names.sort();
                    Ok(arr_val(names.iter().map(|n| str_val(n)).collect()))
                }),
            ]);
            for name in ["writeFileSync", "mkdirSync", "rmSync", "unlinkSync", "appendFileSync", "copyFileSync", "renameSync"] {
                m.insert(Rc::from(name), native(name, read_only, Value::Undefined));
            }
            m
        }
        "path" => {
            let mut m = module(&[
                ("join", |_, _, a| Ok(path_str(&normalize(&a.iter().fold(PathBuf::new(), |acc, p| acc.join(p.to_js_string())))))),
                ("resolve", |_, _, a| {
                    let base = std::env::current_dir().unwrap_or_default();
                    Ok(path_str(&normalize(&a.iter().fold(base, |acc, p| acc.join(p.to_js_string())))))
                }),
                ("dirname", |_, _, a| Ok(path_str(to_path(&arg_str(a, 0)).parent().unwrap_or(Path::new("."))))),
                ("basename", |_, _, a| {
                    let p = to_path(&arg_str(a, 0));
                    let base = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    let ext = arg_str(a, 1);
                    Ok(str_val(base.strip_suffix(ext.as_str()).filter(|_| !ext.is_empty()).unwrap_or(&base)))
                }),
                ("extname", |_, _, a| Ok(str_val(&to_path(&arg_str(a, 0)).extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default()))),
                ("relative", |_, _, a| {
                    let (from, to) = (normalize(&to_path(&arg_str(a, 0))), normalize(&to_path(&arg_str(a, 1))));
                    Ok(path_str(to.strip_prefix(&from).unwrap_or(&to)))
                }),
                ("isAbsolute", |_, _, a| Ok(Value::Bool(to_path(&arg_str(a, 0)).is_absolute()))),
            ]);
            m.insert(Rc::from("sep"), str_val("/"));
            m
        }
        "url" => module(&[
            ("fileURLToPath", |_, _, a| Ok(path_str(&to_path(&arg_str(a, 0))))),
            ("pathToFileURL", |_, _, a| Ok(str_val(&format!("file://{}", arg_str(a, 0))))),
        ]),
        "module" | "os" | "process" | "child_process" | "crypto" | "http" | "https" | "net" => Obj::new(),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_become_paths_on_every_system() {
        assert_eq!(to_path("file:///home/a/x.csv"), PathBuf::from("/home/a/x.csv"));
        assert_eq!(to_path("file:///C:/dados/x.csv"), PathBuf::from("C:/dados/x.csv"));
        assert_eq!(to_path("file://C:\\dados\\x.csv"), PathBuf::from("C:\\dados\\x.csv"));
        assert_eq!(to_path("./x.csv"), PathBuf::from("./x.csv"));
    }

    #[test]
    fn normalize_drops_dots_and_climbs_parents() {
        assert_eq!(normalize(Path::new("/a/b/./c/../d")), PathBuf::from("/a/b/d"));
    }

    #[test]
    fn csv_handles_quotes_separators_and_line_breaks_inside_fields() {
        let rows = parse_csv("regiao,receita,nota\r\nSul,\"1,5\",\"disse \"\"ok\"\"\"\nNorte,2,\"duas\nlinhas\"\n", ',');
        assert_eq!(rows, vec![
            vec!["regiao", "receita", "nota"],
            vec!["Sul", "1,5", "disse \"ok\""],
            vec!["Norte", "2", "duas\nlinhas"],
        ]);
        // Sem quebra no fim, a última linha entra igual.
        assert_eq!(parse_csv("a;b\n1;2", ';'), vec![vec!["a", "b"], vec!["1", "2"]]);
    }

    #[test]
    fn csv_numbers_follow_the_decimal_separator() {
        assert_eq!(parse_number("312,4", ','), Some(312.4));
        assert_eq!(parse_number("1.234,5", ','), Some(1234.5));
        assert_eq!(parse_number("1,234.5", '.'), Some(1234.5));
        assert_eq!(parse_number("300", ','), Some(300.0));
        assert_eq!(parse_number("-1.234.567", ','), Some(-1234567.0));
        assert_eq!(parse_number("Sul", ','), None);
        // Ambíguos ficam texto: o ponto de "3.5" não é milhar (seria 35), nem a vírgula de "1,5" num CSV de ponto.
        assert_eq!(parse_number("3.5", ','), None);
        assert_eq!(parse_number("1,5", '.'), None);
        assert_eq!(parse_number("1.23,4", ','), None);
    }

    #[test]
    fn csv_separator_is_a_semicolon_only_when_the_header_has_no_comma() {
        assert_eq!(guess_separator("regiao;receita\nSul;1,5"), ';');
        assert_eq!(guess_separator("regiao,receita\nSul;1"), ',');
        assert_eq!(guess_separator(""), ',');
    }
}
