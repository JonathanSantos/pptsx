//! `pptsx-rs limits --ds <DS>`: quantos caracteres cabem em cada prop de texto de cada componente do DS, por
//! tamanho de slide. Em vez de o autor do DS medir à mão (e errar pelo `textSafety`), o comando monta um deck com
//! uma escada de comprimentos (um slide por comprimento, as outras props do caso do catálogo) e roda o `check` de
//! verdade: com as fontes do DS, a quebra e o fit do motor. Diz até onde cabe sem reduzir o corpo e até onde cabe
//! reduzindo (o `text-shrunk`), antes de estourar.
//!
//! Este é o IO (pasta temporária, processo do próprio binário); a escada e a leitura do resultado são puras.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use crate::dsinfo::{self, DsComponent};
use crate::js::Value;

/// Comprimentos testados (caracteres): finos no começo, onde ficam títulos e rótulos, e largos no fim.
const LADDER: [usize; 20] = [4, 8, 12, 16, 20, 24, 30, 36, 44, 52, 60, 72, 84, 100, 120, 150, 180, 220, 280, 360];

/// Texto de amostra (palavras de tamanho comum em português, sem nada que o JSX precise escapar).
const SAMPLE: &str = "Uma frase de exemplo para medir quanto texto cabe neste componente sem estourar a área que ele tem no slide e continuar legível para quem lê a apresentação inteira ";

/// Diagnósticos que dizem "não coube" (o corpo reduzido, `text-shrunk`, ainda é "coube reduzindo").
const OVERFLOW_CODES: [&str; 6] = ["text-overflow", "text-word-broken", "text-truncated", "text-illegible", "box-overflow", "out-of-slide"];

/// Nomes de prop que são texto, mesmo quando o exemplo do catálogo é uma palavra só.
const TEXT_PROPS: [&str; 14] = ["title", "subtitle", "text", "label", "body", "caption", "quote", "name", "description", "value", "note", "kicker", "eyebrow", "heading"];

/// `n` caracteres do texto de amostra, sem espaço no fim.
fn sample(n: usize) -> String {
    SAMPLE.repeat(n / SAMPLE.len() + 1).chars().take(n).collect::<String>().trim_end().to_string()
}

/// A prop é de texto? O exemplo tem espaço (uma frase) ou o nome é de texto; um token (`variant="dark"`), não.
fn is_text_prop(name: &str, example: &str) -> bool {
    let token = !example.contains(char::is_whitespace);
    let looks_like_value = example.starts_with('#') || example.contains("://") || example.ends_with(".png") || example.ends_with(".svg") || example.ends_with(".jpg");
    !looks_like_value && (!token || TEXT_PROPS.contains(&name))
}

/// O resultado de uma prop num tamanho: o maior comprimento da escada sem reduzir e o maior sem estourar.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fit {
    plain: Option<usize>,
    shrunk: Option<usize>,
    /// O último degrau da escada coube: o limite é maior.
    open: bool,
}

/// Um diagnóstico do `check --json`: tamanho, slide, código e path.
type Found = (String, usize, String, String);

/// Lê o `check --json` do deck da escada e diz até onde coube, num tamanho. O slide 1 é o caso do catálogo como
/// está (a linha de base): o que já aparece nele (mesmo código, mesmo nó) não é culpa da prop medida. O degrau
/// `i` da escada é o slide `i + 2`.
fn fit_of(diagnostics: &[Found], size: &str) -> Fit {
    let baseline: Vec<(&str, &str)> = diagnostics.iter().filter(|(s, slide, ..)| s == size && *slide == 1).map(|(_, _, code, path)| (code.as_str(), path.as_str())).collect();
    let at = |rung: usize, codes: &[&str]| {
        diagnostics.iter().any(|(s, slide, code, path)| s == size && *slide == rung + 2 && codes.contains(&code.as_str()) && !baseline.contains(&(code.as_str(), path.as_str())))
    };
    // O maior degrau antes do 1º que falha: a escada é monótona na prática, e um degrau maior que passasse depois
    // de um que falhou seria acaso de quebra de linha.
    let last_before = |codes: &[&str]| LADDER.iter().enumerate().take_while(|(i, _)| !at(*i, codes)).last().map(|(_, n)| *n);
    let shrunk = last_before(&OVERFLOW_CODES);
    let plain = last_before(&[OVERFLOW_CODES.as_slice(), &["text-shrunk"]].concat());
    Fit { plain, shrunk, open: shrunk == LADDER.last().copied() }
}

fn cell(fit: Fit) -> String {
    let fmt = |n: Option<usize>, open: bool| match n {
        None => "0".to_string(),
        Some(n) if open => format!("≥{n}"),
        Some(n) => n.to_string(),
    };
    match (fit.plain, fit.shrunk) {
        (p, s) if p == s => fmt(p, fit.open),
        (p, s) => format!("{} (até {} reduzindo)", fmt(p, false), fmt(s, fit.open)),
    }
}

/// O deck da escada para uma prop: um slide por comprimento, com as outras props do caso do catálogo.
fn ladder_deck(info: &dsinfo::DsInfo, component: &DsComponent, prop: &str) -> String {
    let base = component.props.as_ref().map(|p| (**p).clone()).unwrap_or_default();
    let slide_of = |props: crate::js::value::Obj| {
        let usage = dsinfo::usage_of(&DsComponent { name: component.name.clone(), display_name: None, guide: None, props: Some(Rc::new(props)), slide: component.slide });
        if component.slide { format!("    {usage}") } else { format!("    <Slide padding={{40}}>\n      {usage}\n    </Slide>") }
    };
    // O 1º slide é o caso do catálogo como está: a linha de base.
    let slides: Vec<String> = std::iter::once(slide_of(base.clone()))
        .chain(LADDER.iter().map(|n| {
            let mut props = base.clone();
            props.insert(Rc::from(prop), crate::js::value::str_val(&sample(*n)));
            slide_of(props)
        }))
        .collect();
    format!(
        "import {{ Deck, Slide, defineDeck }} from 'pptsx';\nimport {{ {} }} from '{}';\n\nexport default defineDeck(() => (\n  <Deck>\n{}\n  </Deck>\n));\n",
        component.name,
        info.import_from,
        slides.join("\n")
    )
}

/// (tamanho, slide, código, path) de cada diagnóstico do `check --json`.
fn diagnostics_of(json: &str) -> Option<Vec<Found>> {
    let Value::Array(list) = crate::js::parse_json(json.trim())? else { return None };
    let get = |o: &crate::js::value::Obj, k: &str| o.get(k).map(Value::to_js_string).unwrap_or_default();
    Some(
        list.borrow()
            .iter()
            .filter_map(|d| match d {
                Value::Object(o) => Some((get(o, "size"), o.get("slide").map_or(0, |s| s.to_num() as usize), get(o, "code"), get(o, "path"))),
                _ => None,
            })
            .collect(),
    )
}

struct Args {
    ds: String,
    sizes: Option<String>,
    json: bool,
}

const USAGE: &str = "uso: pptsx-rs limits --ds <caminho|pacote> [--size 16x9,4x3] [--json]
  quantos caracteres cabem em cada prop de texto de cada componente do DS (com caso de catálogo), por tamanho";

fn parse(argv: &[String]) -> Result<Args, String> {
    let (mut ds, mut sizes, mut json) = (None, None, false);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--ds" => ds = Some(it.next().ok_or("--ds precisa de um caminho ou pacote")?.clone()),
            "--size" => sizes = Some(it.next().ok_or("--size precisa de um valor")?.clone()),
            "--json" => json = true,
            other => return Err(format!("opção desconhecida: {other}\n{USAGE}")),
        }
    }
    Ok(Args { ds: ds.ok_or_else(|| USAGE.to_string())?, sizes, json })
}

/// Uma linha do resultado: componente, prop e o que coube por tamanho (ou por que não deu para medir).
struct Row {
    component: String,
    prop: String,
    fits: Result<Vec<(String, Fit)>, String>,
}

pub fn run(argv: &[String]) -> ExitCode {
    let args = match parse(argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let cwd = std::env::current_dir().unwrap_or_default();
    let tmp = std::env::temp_dir().join(format!("pptsx-limits-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    if let Err(e) = std::fs::create_dir_all(&tmp) {
        eprintln!("\x1b[31merro\x1b[0m {}: {e}", tmp.display());
        return ExitCode::from(1);
    }
    let result = measure(&args, &cwd, &tmp);
    let _ = std::fs::remove_dir_all(&tmp);
    match result {
        Ok((name, sizes, rows)) => {
            println!("{}", if args.json { json(&rows) } else { table(&name, &sizes, &rows) });
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("\x1b[31merro\x1b[0m {e}");
            ExitCode::from(1)
        }
    }
}

fn measure(args: &Args, cwd: &Path, tmp: &Path) -> Result<(String, Vec<String>, Vec<Row>), String> {
    let info = dsinfo::load(&args.ds, tmp, cwd)?;
    std::fs::write(tmp.join("pptsx.config.ts"), dsinfo::config_content(&info)).map_err(|e| e.to_string())?;
    let sizes: Vec<String> = match &args.sizes {
        Some(s) => s.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
        None if !info.sizes.is_empty() => info.sizes.clone(),
        None => vec!["16x9".into(), "4x3".into()],
    };
    let exe: PathBuf = std::env::current_exe().map_err(|e| format!("não achei o próprio binário: {e}"))?;
    let mut rows = Vec::new();
    for component in info.components.iter().filter(|c| c.props.is_some()) {
        let props = component.props.as_ref().map(|p| (**p).clone()).unwrap_or_default();
        for (prop, value) in props.iter() {
            let Value::Str(example) = value else { continue };
            if !is_text_prop(prop, example) {
                continue;
            }
            let deck = tmp.join(format!("{}-{prop}.tsx", component.name));
            std::fs::write(&deck, ladder_deck(&info, component, prop)).map_err(|e| e.to_string())?;
            let out = std::process::Command::new(&exe).args(["check", &deck.display().to_string(), "--json", "--size", &sizes.join(",")]).current_dir(tmp).output().map_err(|e| e.to_string())?;
            let stdout = String::from_utf8_lossy(&out.stdout);
            let fits = match diagnostics_of(&stdout) {
                Some(d) => Ok(sizes.iter().map(|s| (s.clone(), fit_of(&d, s))).collect()),
                None => Err(String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("o deck de teste não rodou").to_string()),
            };
            rows.push(Row { component: component.name.clone(), prop: prop.to_string(), fits });
        }
    }
    if rows.is_empty() {
        return Err(format!("o {} não tem componente com caso de catálogo e prop de texto para medir (catalog: [{{ props: {{ title: '…' }} }}])", info.name));
    }
    Ok((info.name.clone(), sizes, rows))
}

fn table(name: &str, sizes: &[String], rows: &[Row]) -> String {
    let mut out = vec![
        format!("Limites do {name}: caracteres por prop de texto (texto corrido em português; \"reduzindo\" = cabe com o corpo encolhido pelo fit)."),
        String::new(),
        format!("| Componente | Prop | {} |", sizes.join(" | ")),
        format!("|---|---|{}", "---|".repeat(sizes.len())),
    ];
    for r in rows {
        let cells = match &r.fits {
            Ok(fits) => fits.iter().map(|(_, f)| cell(*f)).collect::<Vec<_>>().join(" | "),
            Err(e) => format!("não deu para medir: {e}"),
        };
        out.push(format!("| {} | {} | {cells} |", r.component, r.prop));
    }
    out.push(String::new());
    out.push("Medido com o caso do catálogo (as outras props como estão); com mais conteúdo no slide, o limite cai. \"≥360\" quer dizer que coube tudo: ali o limite é de leitura, não de espaço.".into());
    out.push("Ponha esses números no guia do componente (`guide`): é o que o agente lê antes de escrever o texto.".into());
    out.join("\n")
}

fn quote(s: &str) -> String {
    let mut out = String::new();
    crate::js::value::to_json(&crate::js::value::str_val(s), &mut out);
    out
}

fn json(rows: &[Row]) -> String {
    let items: Vec<String> = rows
        .iter()
        .map(|r| {
            let body = match &r.fits {
                Ok(fits) => {
                    let sizes: Vec<String> = fits
                        .iter()
                        .map(|(s, f)| format!("\"{s}\": {{ \"plain\": {}, \"shrunk\": {}, \"open\": {} }}", f.plain.map_or("0".into(), |n| n.to_string()), f.shrunk.map_or("0".into(), |n| n.to_string()), f.open))
                        .collect();
                    format!("\"sizes\": {{ {} }}", sizes.join(", "))
                }
                Err(e) => format!("\"error\": {}", quote(e)),
            };
            format!("    {{ \"component\": {}, \"prop\": {}, {body} }}", quote(&r.component), quote(&r.prop))
        })
        .collect();
    format!("{{\n  \"limits\": [\n{}\n  ]\n}}", items.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_has_the_asked_length_without_trailing_space() {
        assert_eq!(sample(4), "Uma");
        assert_eq!(sample(12).chars().count(), 12);
        assert!(sample(400).chars().count() <= 400 && !sample(400).ends_with(' '));
    }

    #[test]
    fn text_props_are_sentences_or_text_names() {
        assert!(is_text_prop("title", "Olá"));
        assert!(is_text_prop("caption", "Uma legenda"));
        assert!(is_text_prop("whatever", "duas palavras"));
        assert!(!is_text_prop("variant", "dark"));
        assert!(!is_text_prop("color", "#FF0000"));
        assert!(!is_text_prop("src", "./logo.png"));
    }

    fn found(size: &str, slide: usize, code: &str, path: &str) -> Found {
        (size.to_string(), slide, code.to_string(), path.to_string())
    }

    #[test]
    fn fit_stops_at_the_first_overflow_and_tracks_shrink() {
        // Degraus 4, 8, 12, 16 (slides 2–5) limpos; 20 e 24 (slides 6 e 7) reduzem; 30 (slide 8) estoura.
        let d = vec![found("16x9", 6, "text-shrunk", "T"), found("16x9", 7, "text-shrunk", "T"), found("16x9", 8, "text-overflow", "T"), found("4x3", 2, "text-overflow", "T")];
        assert_eq!(fit_of(&d, "16x9"), Fit { plain: Some(16), shrunk: Some(24), open: false });
        assert_eq!(fit_of(&d, "4x3"), Fit { plain: None, shrunk: None, open: false });
        assert_eq!(cell(fit_of(&d, "16x9")), "16 (até 24 reduzindo)");
        assert_eq!(cell(fit_of(&[], "16x9")), "≥360");
    }

    #[test]
    fn what_the_catalog_case_already_has_does_not_count() {
        // Outro texto do slide já reduz no caso do catálogo (slide 1): o mesmo aviso nos degraus não corta a escada.
        let d: Vec<Found> = std::iter::once(found("16x9", 1, "text-shrunk", "Outro")).chain((2..=21).map(|s| found("16x9", s, "text-shrunk", "Outro"))).chain([found("16x9", 9, "text-overflow", "Medido")]).collect();
        assert_eq!(fit_of(&d, "16x9"), Fit { plain: Some(30), shrunk: Some(30), open: false });
    }
}
