//! pptsx-rs — MVP do pptsx em Rust: TSX → PPTX num binário só, sem Node e sem motor JS.

// Tuplas e closures nomeadas pelo uso (ícones por célula, testes por kind): um alias por tipo
// não ajudaria a ler.
#![allow(clippy::type_complexity)]

mod config;
mod containers;
mod contrast;
mod css;
mod diag;
mod dsinfo;
mod dsprops;
mod embed;
mod emit;
mod gradient;
mod grid;
mod init;
mod js;
mod layout;
mod legibility;
mod limits;
mod lint;
mod mcp;
mod model;
mod numfmt;
mod objects;
mod package;
mod pdf;
mod preview;
mod report;
mod serve;
mod skill;
mod text;
mod types;
mod validate;
mod yoga;
mod yoga_layout;
mod vector;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use diag::{Diags, Level};

const USAGE: &str = "pptsx-rs — TSX → PPTX num binário só

uso:
  pptsx-rs build <deck.tsx> [--size 16x9,4x3] [--out dist/] [--lang pt-BR] [--line-breaks forced|auto]
                 [--preview native|none] [--preview-width 1280] [--only 3,5-7] [--pdf] [--embed-fonts]
                 [--param chave=valor]... [--each chave=a,b,c]... [--name <nome>] [--watch] [--serve [--port 4173]]
                 --only: PNG só desses slides (o .pptx e os diagnósticos saem inteiros);
                 --param: ctx.params.chave no deck; --each: um build por valor (repetível: as combinações;
                 lang=pt-BR,en-US troca ctx.lang), em <out>/<valores>/<deck>-<valores>.*; --name: o nome dos arquivos;
                 --pdf: <deck>.<tamanho>.pdf vetorial ao lado do .pptx (texto em contorno, não selecionável)
  pptsx-rs check <deck.tsx> [--size 16x9] [--debug] [--json]   avalia, faz o layout e mostra diagnósticos
                                                   (--debug: frames em pt de cada nó)
  pptsx-rs tree  <deck.tsx> [--size 16x9]     mostra a árvore avaliada do deck
  pptsx-rs lint  <deck.tsx> [--size 16x9,4x3] [--json] [--verbose]
                 regras da engine e as dos DS registrados no pptsx.config.ts; os achados que são
                 do DS (não do deck) só saem com --verbose ou no --json (\"origin\": \"ds\")
  pptsx-rs init  [pasta] [--ds <pacote|caminho> | --no-ds] [--force] [--json]
                                                   cria deck.tsx, tsconfig.json, pptsx.config.ts e os tipos do
                                                   pptsx para o editor (.pptsx/types). O deck usa o @pptsx/ds (o
                                                   design system do binário); --ds usa outro, --no-ds só primitivas
  pptsx-rs types [pasta]                          (re)grava os tipos do pptsx e do @pptsx/ds-kit e o `typeRoots` do tsconfig
  pptsx-rs skill [--out <pasta>] [--name <nome>] [--description <texto>] [--ds <caminho|pacote>]
                 [--bin <binário> | --no-bin] [--bins <pasta>] [--force] [--verify]
                                                   a skill para agentes (SKILL.md, references/, mcp/) com este
                                                   binário em bin/; com --ds <caminho>, o DS vai junto em ds/ e a
                                                   pasta skill/ dele (SKILL.md, references/*.md) entra na skill;
                                                   --bins: os binários de outros sistemas (as pastas da release);
                                                   --force: recria a pasta da skill; --verify: roda init + build
                                                   com o binário dela numa pasta limpa
  pptsx-rs limits --ds <caminho|pacote> [--size 16x9,4x3] [--json]
                                                   quantos caracteres cabem em cada prop de texto dos componentes
                                                   do DS (com caso de catálogo), sem reduzir e reduzindo
  pptsx-rs mcp [--ds <caminho|pacote>]...         servidor MCP por stdio (build, diagnose,
                                                   preview, lint, guide, schema)

@pptsx/ds-kit (tokens, tema, variantes, slots, regras, createDs) vem dentro do binário: um DS que o importa
compila sem node_modules.

tamanhos: 16x9, 16x10, 4x3, wide ou <L>x<A>in (ex.: 10x7.5in)";

#[derive(Clone)]
struct Args {
    command: String,
    deck: PathBuf,
    /// None = sem --size: vale o da config, senão 16x9.
    sizes: Option<Vec<js::DeckCtx>>,
    out: PathBuf,
    lang: Option<String>,
    /// check --debug: árvore posicionada (frames em pt) de cada slide.
    debug: bool,
    /// build: PNG de cada slide e overview (como o `--preview native` do pptsx).
    preview: bool,
    preview_width: u32,
    /// build --watch: refaz o build quando o deck, um módulo importado ou a config mudam.
    watch: bool,
    /// lint --json.
    json: bool,
    /// lint --verbose: mostra também os achados do design system (`origin: "ds"`).
    verbose: bool,
    /// lint --deck-only: tira os achados do design system também do --json (o MCP usa).
    deck_only: bool,
    /// --line-breaks: "forced" (uma quebra por linha calculada) ou "auto" (o renderizador quebra).
    line_breaks: Option<String>,
    /// Interno (o `--watch` usa): grava os arquivos lidos pela avaliação, um por linha.
    deps_out: Option<PathBuf>,
    /// build --serve: preview ao vivo no navegador (implica --watch).
    serve: bool,
    /// --embed-fonts: embute as faces do autor usadas (vence `embedFonts` da config).
    embed_fonts: bool,
    port: u16,
    /// Interno (o `--serve` usa): grava state.json, diagnostics.json e os SVGs dos slides nesta pasta.
    state_out: Option<PathBuf>,
    /// build --only: os PNGs só destes slides (números de saída, base 1); o .pptx e os diagnósticos, inteiros.
    only: Option<Vec<usize>>,
    /// --param chave=valor (repetível): `ctx.params`.
    params: Vec<(String, String)>,
    /// --each chave=a,b,c (repetível): um build por combinação, em `<out>/<valores>/`; `lang` troca o idioma.
    each: Vec<(String, Vec<String>)>,
    /// --name: o nome dos arquivos de saída (padrão: o do arquivo do deck).
    name: Option<String>,
    /// build --pdf: `<deck>.<tamanho>.pdf` do SVG da prévia (uma página por slide visível).
    pdf: bool,
}

/// `--only 3`, `--only 2,5`, `--only 2-4,7`: números de slide (base 1), sem repetir, em ordem.
fn parse_only(v: &str) -> Result<Vec<usize>, String> {
    let bad = || format!("--only inválido: \"{v}\" (use números de slide: 3, 2,5 ou 2-4)");
    let mut out: Vec<usize> = Vec::new();
    for part in v.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (a, b) = part.split_once('-').map_or((part, part), |(a, b)| (a.trim(), b.trim()));
        let (a, b): (usize, usize) = (a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?);
        if a == 0 || b < a {
            return Err(bad());
        }
        out.extend(a..=b);
    }
    out.sort_unstable();
    out.dedup();
    if out.is_empty() { Err(bad()) } else { Ok(out) }
}

/// `chave=valor` de `--param`/`--each`: chave de identificador JS.
fn parse_pair(flag: &str, v: &str) -> Result<(String, String), String> {
    let (k, val) = v.split_once('=').ok_or_else(|| format!("{flag} precisa de chave=valor (ex.: {flag} regiao=Sul)"))?;
    let k = k.trim();
    if k.is_empty() || !k.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(format!("{flag}: chave \"{k}\" inválida (letras, números e _)"));
    }
    Ok((k.to_string(), val.to_string()))
}

/// Nome de pasta para um valor de `--each`: letras e números ficam, o resto vira "-" (nunca sobe de pasta).
fn folder_of(value: &str) -> String {
    let slug: String = value.chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '-' }).collect();
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() { "valor".into() } else { slug }
}

fn parse_size(token: &str) -> Result<js::DeckCtx, String> {
    let preset = |name: &str, w: f64, h: f64| js::DeckCtx { name: name.into(), width: w, height: h, ..js::DeckCtx::default() };
    match token {
        "16x9" => return Ok(preset("16x9", 720.0, 405.0)),
        "16x10" => return Ok(preset("16x10", 720.0, 450.0)),
        "4x3" => return Ok(preset("4x3", 720.0, 540.0)),
        "wide" => return Ok(preset("wide", 960.0, 540.0)),
        _ => {}
    }
    let custom = token.strip_suffix("in").and_then(|t| t.split_once('x')).and_then(|(w, h)| Some((w.parse::<f64>().ok()?, h.parse::<f64>().ok()?)));
    match custom {
        Some((w, h)) if w > 0.0 && h > 0.0 => Ok(js::DeckCtx { name: format!("custom-{w}x{h}"), width: w * 72.0, height: h * 72.0, ..js::DeckCtx::default() }),
        _ => Err(format!("tamanho \"{token}\" desconhecido. Válidos: 16x9, 16x10, 4x3, wide; custom: \"<L>x<A>in\" (ex.: \"10x7.5in\")")),
    }
}

fn parse_args() -> Result<Args, String> {
    let mut raw = std::env::args().skip(1);
    let command = raw.next().ok_or_else(|| USAGE.to_string())?;
    if command == "--version" || command == "-V" {
        println!("pptsx-rs {}", env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }
    let mut deck = None;
    let mut sizes = None;
    let mut out = PathBuf::from("dist");
    let mut lang = None;
    let mut debug = false;
    let mut preview = true;
    let mut watch = false;
    let mut json = false;
    let mut verbose = false;
    let mut deck_only = false;
    let mut line_breaks = None;
    let mut deps_out = None;
    let mut serve = false;
    let mut embed_fonts = false;
    let mut port: u16 = 4173;
    let mut state_out = None;
    let mut preview_width = preview::PREVIEW_WIDTH;
    let mut only = None;
    let mut params: Vec<(String, String)> = Vec::new();
    let mut each: Vec<(String, Vec<String>)> = Vec::new();
    let mut name = None;
    let mut pdf = false;
    while let Some(a) = raw.next() {
        match a.as_str() {
            "--pdf" => pdf = true,
            "--only" => only = Some(parse_only(&raw.next().ok_or("--only precisa de números de slide (ex.: 3 ou 2,5)")?)?),
            "--param" => {
                let pair = parse_pair("--param", &raw.next().ok_or("--param precisa de chave=valor")?)?;
                params.retain(|(k, _)| *k != pair.0);
                params.push(pair);
            }
            "--each" => {
                let (k, list) = parse_pair("--each", &raw.next().ok_or("--each precisa de chave=a,b,c")?)?;
                let values: Vec<String> = list.split(',').map(|v| v.trim().to_string()).filter(|v| !v.is_empty()).collect();
                if values.is_empty() {
                    return Err(format!("--each {k}= sem valores (ex.: --each {k}=Sul,Norte)"));
                }
                each.retain(|(other, _)| *other != k);
                each.push((k, values));
            }
            "--name" => name = Some(folder_of(&raw.next().ok_or("--name precisa de um nome")?)),
            "--size" => {
                let v = raw.next().ok_or("--size precisa de um valor")?;
                sizes = Some(v.split(',').map(str::trim).filter(|s| !s.is_empty()).map(parse_size).collect::<Result<_, _>>()?);
            }
            "--out" => out = PathBuf::from(raw.next().ok_or("--out precisa de uma pasta")?),
            "--deps-out" => deps_out = Some(PathBuf::from(raw.next().ok_or("--deps-out precisa de um arquivo")?)),
            "--state-out" => state_out = Some(PathBuf::from(raw.next().ok_or("--state-out precisa de uma pasta")?)),
            "--serve" => {
                serve = true;
                watch = true;
            }
            "--embed-fonts" => embed_fonts = true,
            "--port" => port = raw.next().and_then(|v| v.parse().ok()).ok_or("--port precisa de um número")?,
            "--lang" => lang = Some(raw.next().ok_or("--lang precisa de um valor")?),
            // Como o pptsx: error sempre sai com 1; a flag fica aceita por compatibilidade.
            "--strict" => {}
            "--debug" => debug = true,
            "--watch" => watch = true,
            "--json" => json = true,
            "--verbose" => verbose = true,
            "--deck-only" => deck_only = true,
            "--line-breaks" => {
                line_breaks = match raw.next().as_deref() {
                    Some(v @ ("forced" | "auto")) => Some(v.to_string()),
                    other => return Err(format!("--line-breaks inválido: {:?} (use forced ou auto)", other.unwrap_or(""))),
                }
            }
            "--preview" => {
                preview = match raw.next().as_deref() {
                    Some("native") => true,
                    Some("none") => false,
                    other => return Err(format!("--preview inválido: {:?} (use native ou none)", other.unwrap_or(""))),
                }
            }
            "--preview-width" => {
                preview_width = raw.next().and_then(|v| v.parse().ok()).filter(|w| *w > 0).ok_or("--preview-width precisa de um inteiro positivo (px)")?;
            }
            other if other.starts_with('-') => return Err(format!("opção desconhecida: {other}\n\n{USAGE}")),
            other => deck = Some(PathBuf::from(other)),
        }
    }
    let deck = deck.ok_or_else(|| format!("faltou o arquivo do deck\n\n{USAGE}"))?;
    Ok(Args { command, deck, sizes, out, lang, debug, preview, preview_width, watch, json, verbose, deck_only, line_breaks, deps_out, serve, port, state_out, embed_fonts, only, params, each, name, pdf })
}

fn dump(v: &js::Value, depth: usize) {
    let pad = "  ".repeat(depth);
    match v {
        js::Value::Element(e) => {
            let mut props = String::new();
            for (k, val) in e.props.iter() {
                let mut s = String::new();
                js::value::to_json(val, &mut s);
                props.push_str(&format!(" {k}={s}"));
            }
            println!("{pad}<{}{props}>", e.kind.name());
            for c in &e.children {
                dump(c, depth + 1);
            }
        }
        other => println!("{pad}{:?}", other.to_js_string()),
    }
}

/// Linhas de progresso: no stdout, ou no stderr quando o stdout é só o JSON.
fn progress(json: bool, line: &str) {
    if json {
        eprintln!("{line}");
    } else {
        println!("{line}");
    }
}

/// O arquivo, a linha e a coluna de um erro de avaliação (`deck.tsx:11:8: mensagem`), para o `data` do JSON.
fn location_of(message: &str) -> Option<(String, f64, f64)> {
    static LOCATION_RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"^(.+?):(\d+):(\d+): ").expect("regex fixa"));
    let c = LOCATION_RE.captures(message)?;
    Some((c[1].to_string(), c[2].parse().ok()?, c[3].parse().ok()?))
}

/// O deck que não avalia ou não resolve, no formato do `--json` de cada comando (um diagnóstico `error` no slide
/// 0). Antes o stdout saía vazio e quem fazia o parse do JSON quebrava; a mensagem no stderr continua igual.
fn fatal_json(command: &str, size: &str, code: &'static str, path: &str, message: &str) -> Option<String> {
    let message = mcp::strip_ansi(message);
    match command {
        "check" => {
            let diag = diag::Diag::new(diag::Level::Error, code, 0, path, message.clone());
            let diag = match location_of(&message) {
                Some((file, line, column)) => diag.with("file", diag::Data::Str(file)).num("line", line).num("column", column),
                None => diag,
            };
            Some(report::json(&[(size.to_string(), diag)]))
        }
        "lint" => {
            let finding = lint::Finding { severity: "error".into(), code: code.into(), size: None, slide: 0, path: path.into(), message, origin: None };
            Some(lint::json(&[finding], true))
        }
        _ => None,
    }
}

/// Erro que para o comando: no stderr para quem lê e, com `--json`, também no stdout para quem faz o parse.
fn fail(args: &Args, size: &str, code: &'static str, path: &str, message: &str, shown: &str) -> ExitCode {
    eprintln!("{shown}");
    if args.json
        && let Some(json) = fatal_json(&args.command, size, code, path, message)
    {
        println!("{json}");
    }
    ExitCode::from(1)
}

/// O código de um erro do validador, o mesmo do `lint`: prop da 0.x ou estrutura.
fn fatal_code(f: &validate::Fatal) -> &'static str {
    if f.removed { "legacy-prop" } else { "structure" }
}

fn json_string(s: &str) -> String {
    let mut out = String::new();
    js::value::to_json(&js::value::str_val(s), &mut out);
    out
}

fn stem_of(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "deck".into())
}

/// Pediu ajuda (`--help`/`-h`, sozinho ou depois de um comando): o texto, antes de o comando tratar a flag
/// como pasta (`types --help` criava a pasta `--help`) ou subir o servidor (`mcp --help`).
fn help_text(raw: &[String]) -> Option<String> {
    if !raw.iter().any(|a| a == "--help" || a == "-h") {
        return None;
    }
    let block = raw.first().and_then(|command| usage_of(command));
    Some(block.map_or_else(|| USAGE.to_string(), |b| format!("uso:\n{b}\n`pptsx-rs --help` lista todos os comandos.")))
}

/// O bloco de um comando no USAGE: a linha dele e as de continuação, até o próximo comando ou linha vazia.
fn usage_of(command: &str) -> Option<String> {
    let head = format!("  pptsx-rs {command}");
    let mut lines = USAGE.lines().skip_while(|l| l.strip_prefix(&head).is_none_or(|rest| !rest.is_empty() && !rest.starts_with(' ')));
    let first = lines.next()?;
    let rest = lines.take_while(|l| !l.is_empty() && !l.starts_with("  pptsx-rs "));
    Some(std::iter::once(first).chain(rest).collect::<Vec<_>>().join("\n"))
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if let Some(text) = help_text(&raw) {
        println!("{text}");
        return ExitCode::SUCCESS;
    }
    if raw.first().map(String::as_str) == Some("init") {
        return init::run(&raw[1..]);
    }
    if raw.first().map(String::as_str) == Some("types") {
        return init::run_types(&raw[1..]);
    }
    if raw.first().map(String::as_str) == Some("skill") {
        return skill::run(&raw[1..]);
    }
    if raw.first().map(String::as_str) == Some("limits") {
        return limits::run(&raw[1..]);
    }
    if raw.first().map(String::as_str) == Some("mcp") {
        let ds: Vec<String> = raw.iter().enumerate().filter(|(i, a)| *i > 0 && raw[i - 1] == "--ds" && !a.starts_with("--")).map(|(_, a)| a.clone()).collect();
        return mcp::serve(&ds);
    }
    let args = match parse_args() {
        Ok(a) => a,
        Err(msg) => {
            eprintln!("{msg}");
            return ExitCode::from(2);
        }
    };
    if !matches!(args.command.as_str(), "build" | "check" | "tree" | "lint") {
        eprintln!("comando desconhecido: {}\n\n{USAGE}", args.command);
        return ExitCode::from(2);
    }
    if !args.watch {
        let mut deps = Vec::new();
        let code = if args.each.is_empty() { run(&args, &mut deps) } else { run_each(&args, &mut deps) };
        if let Some(file) = &args.deps_out {
            deps.sort();
            deps.dedup();
            let lines: Vec<String> = deps.iter().map(|d| d.display().to_string()).collect();
            let _ = std::fs::write(file, lines.join("\n"));
        }
        return code;
    }
    watch_loop(&raw, &args)
}

/// As combinações de vários `--each` (o produto, na ordem em que vieram).
fn combinations(each: &[(String, Vec<String>)]) -> Vec<Vec<(String, String)>> {
    each.iter().fold(vec![Vec::new()], |acc, (key, values)| {
        acc.iter().flat_map(|combo| values.iter().map(move |v| combo.iter().cloned().chain(std::iter::once((key.clone(), v.clone()))).collect())).collect()
    })
}

/// `--each chave=a,b,c` (repetível): um build (ou check) por combinação, com `ctx.params.chave` = o valor (`lang`
/// troca `ctx.lang`), a saída em `<out>/<valores>/` e os arquivos como `<deck>-<valores>.*` (o PDF anexado ao
/// e-mail diz de qual região é). Sai 1 se alguma combinação falhar; as outras seguem.
fn run_each(args: &Args, deps: &mut Vec<PathBuf>) -> ExitCode {
    let base = args.name.clone().unwrap_or_else(|| stem_of(&args.deck));
    let mut failed = false;
    for combo in combinations(&args.each) {
        let mut one = Args { each: Vec::new(), ..args.clone() };
        for (key, value) in &combo {
            if key == "lang" {
                one.lang = Some(value.clone());
            } else {
                one.params.retain(|(k, _)| k != key);
                one.params.push((key.clone(), value.clone()));
            }
        }
        let tag = combo.iter().map(|(_, v)| folder_of(v)).collect::<Vec<_>>().join("-");
        one.out = args.out.join(&tag);
        one.name = Some(format!("{base}-{tag}"));
        progress(args.json, &format!("\x1b[1m── {}\x1b[0m", combo.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" ")));
        failed |= run(&one, deps) != ExitCode::SUCCESS;
    }
    if failed { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

fn mtimes(files: &[PathBuf]) -> Vec<Option<std::time::SystemTime>> {
    files.iter().map(|f| std::fs::metadata(f).and_then(|m| m.modified()).ok()).collect()
}

/// Observa o deck, a config, os módulos, os dados e as imagens que ele usou; refaz o build a cada mudança
/// (debounce de 150 ms, DEFAULTS.watchDebounceMs). Cada build roda num processo filho (o mesmo
/// binário, sem `--watch` e com `--deps-out`): o avaliador vaza a AST de propósito (`Box::leak`,
/// processo curto), e assim a memória volta a zero a cada rebuild. Ctrl+C sai.
fn watch_loop(raw: &[String], args: &Args) -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("\x1b[31merro\x1b[0m não achei o próprio binário: {e}");
            return ExitCode::from(1);
        }
    };
    let deps_file = std::env::temp_dir().join(format!("pptsx-rs-deps-{}.txt", std::process::id()));
    // --serve e --port são do pai; o filho recebe --state-out com a pasta que o servidor lê.
    let mut skip_next = false;
    let child_args: Vec<&String> = raw
        .iter()
        .filter(|a| {
            if skip_next {
                skip_next = false;
                return false;
            }
            if *a == "--port" {
                skip_next = true;
                return false;
            }
            *a != "--watch" && *a != "--serve"
        })
        .collect();
    let state_dir = std::env::temp_dir().join(format!("pptsx-rs-serve-{}", std::process::id()));
    let server = if args.serve {
        let _ = std::fs::create_dir_all(&state_dir);
        match serve::Server::start(args.port, state_dir.clone()) {
            Ok(s) => {
                println!("  preview ao vivo em \x1b[1mhttp://127.0.0.1:{}/\x1b[0m", s.port);
                Some(s)
            }
            Err(e) => {
                eprintln!("\x1b[31merro\x1b[0m não consegui abrir a porta {}: {e}", args.port);
                return ExitCode::from(1);
            }
        }
    } else {
        None
    };
    loop {
        let mut deps = vec![std::fs::canonicalize(&args.deck).unwrap_or_else(|_| args.deck.clone())];
        let _ = std::fs::remove_file(&deps_file);
        let mut command = std::process::Command::new(&exe);
        command.args(&child_args).arg("--deps-out").arg(&deps_file);
        if args.serve {
            command.arg("--state-out").arg(&state_dir);
        }
        // Com servidor, a saída do filho é repetida aqui e o erro (deck que não avalia) vai à página.
        let outcome = if server.is_some() { command.output().map(|o| (o.status, Some(o))) } else { command.status().map(|s| (s, None)) };
        let (status, captured) = match outcome {
            Ok(v) => v,
            Err(e) => {
                eprintln!("\x1b[31merro\x1b[0m não consegui rodar o build: {e}");
                return ExitCode::from(1);
            }
        };
        if let (Some(server), Some(out)) = (&server, captured) {
            print!("{}", String::from_utf8_lossy(&out.stdout));
            eprint!("{}", String::from_utf8_lossy(&out.stderr));
            let stderr = String::from_utf8_lossy(&out.stderr);
            let error = (!status.success() && !state_dir.join("state.json").exists() || stderr.contains("\x1b[31merro")).then(|| mcp::strip_ansi(stderr.trim()));
            server.notify(error);
        }
        if let Ok(list) = std::fs::read_to_string(&deps_file) {
            deps.extend(list.lines().filter(|l| !l.is_empty()).map(PathBuf::from));
        }
        deps.sort();
        deps.dedup();
        println!("\x1b[2m  observando {} arquivo(s)… (Ctrl+C para sair)\x1b[0m", deps.len());
        let before = mtimes(&deps);
        loop {
            std::thread::sleep(std::time::Duration::from_millis(150));
            if mtimes(&deps) != before {
                // Editor que salva em duas etapas: espera assentar antes de reconstruir.
                std::thread::sleep(std::time::Duration::from_millis(150));
                println!();
                break;
            }
        }
    }
}

/// Grava uma saída do build; o erro leva o caminho.
fn save(path: &Path, bytes: impl AsRef<[u8]>) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| format!("ao gravar {}: {e}", path.display()))
}

/// Grava o PNG desenhado; o que não saiu do desenho também é erro (o arquivo faltaria sem explicação).
fn save_png(path: &Path, png: Option<Vec<u8>>) -> Result<(), String> {
    png.map_or_else(|| Err(format!("{}: não foi possível desenhar a imagem", path.display())), |bytes| save(path, bytes))
}

fn run(args: &Args, deps: &mut Vec<PathBuf>) -> ExitCode {
    let started = Instant::now();
    // Flags da CLI vencem a config; o que nenhuma das duas define fica com o padrão.
    let config = match config::load(&args.deck, deps) {
        Ok(c) => c,
        Err(e) => return fail(args, "", "deck-error", "", &e, &format!("\x1b[31merro\x1b[0m {e}")),
    };
    // Flags vencem a config: largura de quebra e modo das quebras de linha no arquivo.
    let text_options = text::TextOptions {
        safety: config.text_safety.unwrap_or(0.97),
        auto_breaks: args.line_breaks.clone().or_else(|| config.line_breaks.clone()).as_deref() == Some("auto"),
    };
    let lang = args.lang.clone().or_else(|| config.lang.clone()).unwrap_or_else(|| "pt-BR".into());
    let sizes = match args.sizes.clone() {
        Some(s) => s,
        None if !config.sizes.is_empty() => match config.sizes.iter().map(|t| parse_size(t)).collect::<Result<Vec<_>, _>>() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("\x1b[31merro\x1b[0m pptsx.config.ts: {e}");
                return ExitCode::from(2);
            }
        },
        None => vec![parse_size("16x9").expect("preset")],
    };
    // O que o deck lê do contexto além do tamanho: `ctx.params` e `ctx.lang`.
    let sizes: Vec<js::DeckCtx> = sizes.into_iter().map(|c| js::DeckCtx { params: args.params.clone(), lang: lang.clone(), ..c }).collect();
    if args.command == "lint" {
        return match lint::lint(&args.deck, &sizes, &config, text_options) {
            Ok(findings) => {
                println!("{}", if args.json { lint::json(&findings, !args.deck_only) } else { lint::summary(&findings, args.verbose && !args.deck_only) });
                // Como o pptsx lint: sai 1 quando há achado error ou warning.
                if findings.iter().any(|f| f.severity != "info") { ExitCode::from(1) } else { ExitCode::SUCCESS }
            }
            Err(e) => fail(args, "", "deck-error", "", &e, &format!("\x1b[31merro\x1b[0m {e}")),
        };
    }
    let (interp, decks) = match js::evaluate_deck_with(&args.deck, &sizes, deps) {
        Ok(d) => d,
        Err(e) => return fail(args, sizes.first().map_or("", |c| c.name.as_str()), "deck-error", "", &e, &format!("\x1b[31merro\x1b[0m {e}")),
    };
    if args.command == "tree" {
        dump(&js::Value::Element(decks[0].clone()), 0);
        return ExitCode::SUCCESS;
    }
    let eval_ms = started.elapsed().as_secs_f64() * 1000.0;
    if let Some(p) = &config.path {
        progress(args.json, &format!("  config {}", p.display()));
    }
    let (fonts, font_warnings) = text::Fonts::new(&config.fonts, text_options);
    let stem = args.name.clone().unwrap_or_else(|| stem_of(&args.deck));
    let title = config.title.clone().unwrap_or_else(|| stem_of(&args.deck));
    let deck_path = std::fs::canonicalize(&args.deck).unwrap_or(args.deck.clone());
    if args.command == "build"
        && let Err(e) = std::fs::create_dir_all(&args.out) {
            let hint = if args.out.is_file() { " (já existe um arquivo com esse nome: --out precisa ser uma pasta)" } else { "" };
            eprintln!("\x1b[31merro\x1b[0m não foi possível criar {}: {e}{hint}", args.out.display());
            return ExitCode::from(1);
        }
    let mut failed = false;
    // Saídas que não foram gravadas: o build segue (o resto do que ele fez vale), diz quais e sai com 1.
    let mut unwritten: Vec<String> = Vec::new();
    let mut all: Vec<(String, diag::Diag)> = Vec::new();
    // --serve (state_out): um JSON por tamanho com os slides, os frames por path e os diagnósticos.
    let mut state_sizes: Vec<String> = Vec::new();
    let mut notes: Vec<String> = config.warnings.iter().chain(&font_warnings).cloned().collect();
    let mut interp = interp;
    // console.warn/error de módulos do deck e dos DS: diagnósticos do deck inteiro (slide 0).
    let module_notes: Vec<String> = std::mem::take(&mut interp.notes);
    let containers = std::cell::RefCell::new(model::ContainerRun::new(interp));
    for (ctx, deck) in sizes.iter().zip(&decks) {
        let t0 = Instant::now();
        // Como o resolve do pptsx: prop removida ou inválida derruba o build (sem .pptx).
        let mut checked = validate::validate(deck, ctx);
        if let Some(f) = &checked.fatal {
            return fail(args, &ctx.name, fatal_code(f), &f.path, &f.text(), &f.text());
        }
        let (spec, diags) = match containers::resolve(deck, ctx, &deck_path, &fonts, &containers) {
            Ok(r) => r,
            Err(f) => return fail(args, &ctx.name, fatal_code(&f), &f.path, &f.text(), &f.text()),
        };
        // css-not-emitted do conteúdo dos Containers entra com o do resto do slide.
        checked.notes.append(&mut containers.borrow_mut().notes);
        checked.notes.sort_by_key(|(slide, _)| *slide);
        let mut families: Vec<&str> = Vec::new();
        let mut used_faces: Vec<usize> = Vec::new();
        let mut media = emit::Media::default();
        // Paginação primeiro (o deck de saída pode ter mais slides), depois a numeração.
        let mut output: Vec<model::SlideSpec> = Vec::new();
        // Slide do autor (base 1) de cada slide de saída: as seções apontam para o do autor.
        let mut sources: Vec<usize> = Vec::new();
        // slide-continued vai junto dos diagnósticos da 1ª parte.
        let mut continued: Vec<(usize, diag::Diag)> = Vec::new();
        for (i, slide) in spec.slides.iter().enumerate() {
            match layout::paginate(slide, &fonts) {
                Some(parts) => {
                    let counts: Vec<usize> = parts.iter().map(|(_, n)| *n).collect();
                    let (kind, path) = layout::paginate_target(slide).unwrap_or(("box", String::from("Slide")));
                    continued.push((output.len() + 1, report::slide_continued(output.len() + 1, &path, i + 1, &counts, kind)));
                    sources.extend(std::iter::repeat_n(i + 1, parts.len()));
                    output.extend(parts.into_iter().map(|(p, _)| p));
                }
                None => {
                    sources.push(i + 1);
                    output.push(slide.clone());
                }
            }
        }
        // emit/sections.ts: seção começa na 1ª parte do slide `from`; antes da 1ª, a seção padrão.
        let mut sections: Vec<(String, usize)> = spec
            .sections
            .iter()
            .map(|(title, from)| (title.clone(), sources.iter().position(|s| s >= from).unwrap_or(sources.len())))
            .collect();
        if sections.first().is_some_and(|(_, start)| *start > 0) {
            sections.insert(0, ("Seção padrão".into(), 0));
        }
        // css-not-emitted em cada slide de saída do slide do autor, agrupado por mensagem (fit/css.ts).
        let css: Vec<diag::Diag> = sources
            .iter()
            .enumerate()
            .flat_map(|(i, src)| checked.notes.iter().filter(move |(s, _)| s == src).map(move |(_, n)| validate::note_diag(i + 1, n)))
            .collect();
        for d in report::group_by_message(css) {
            diags.add(d);
        }
        let total = output.len();
        for (i, s) in output.iter_mut().enumerate() {
            model::number_slide(&mut s.root, i + 1, total);
        }
        let theme = spec.theme.clone().or_else(|| config.theme.clone());
        let mut slides = Vec::new();
        let mut layouts: Vec<(std::rc::Rc<model::LayoutSpec>, Option<emit::LayoutPart>)> = Vec::new();
        let mut svgs: Vec<String> = Vec::new();
        let mut state_slides: Vec<String> = Vec::new();
        for (i, slide) in output.iter().enumerate() {
            let own = Diags::default();
            if let Some((_, d)) = continued.iter().find(|(at, _)| *at == i + 1) {
                own.add(d.clone());
            }
            let laid = layout::layout_slide(slide, &fonts, i + 1, &own);
            // Contraste na ordem de pintura (o layout já devolve assim): o que pinta antes e cobre o texto é o fundo.
            for d in contrast::diagnostics(&laid.placed, contrast::slide_base(slide, theme.as_ref()), i + 1) {
                own.add(d);
            }
            // fit/deck.ts withSources: partes de paginação e slides deslocados dizem o slide do autor.
            let source = sources[i];
            let paginated = sources.iter().filter(|&&s| s == source).count() > 1;
            for mut d in own.into_vec() {
                if paginated || source != i + 1 {
                    d.set("sourceSlide", diag::Data::Num(source as f64));
                }
                diags.add(d);
            }
            if args.debug {
                println!("── slide {} ({})", i + 1, ctx.name);
                for p in laid.placed.iter() {
                    let depth = p.node.label.matches(" > ").count();
                    let text = p.text.as_ref().map(|t| {
                        let first: String = t.laid.paragraphs.iter().flatten().next().map(|l| l.iter().map(|x| x.text.as_str()).collect()).unwrap_or_default();
                        format!(" {:.1}pt \"{}\"", t.size, first.chars().take(40).collect::<String>())
                    }).unwrap_or_default();
                    println!("{}{} [{:.1}, {:.1}, {:.1} × {:.1}]{text}", "  ".repeat(depth), p.node.label, p.frame.x, p.frame.y, p.frame.w, p.frame.h);
                }
            }
            for p in &laid.placed {
                if let model::NodeKind::Text(t) = &p.node.kind {
                    if !fonts.has_family(&t.family) && !families.contains(&t.family.as_str()) {
                        families.push(&t.family);
                    }
                    // M8: faces do autor que algum trecho usa (render.ts usedFacesOf).
                    for run in layout::runs_of(t, &fonts, 1.0) {
                        if fonts.author_face(run.face).is_some() && !used_faces.contains(&run.face) {
                            used_faces.push(run.face);
                        }
                    }
                }
            }
            if args.command == "build" && (args.preview || args.state_out.is_some() || args.pdf) {
                let svg = preview::slide_svg(slide, &laid, &fonts, spec.width, spec.height, &lang);
                if let Some(dir) = &args.state_out {
                    let size_dir = dir.join(&ctx.name);
                    let _ = std::fs::create_dir_all(&size_dir);
                    unwritten.extend(save(&size_dir.join(format!("{}.svg", i + 1)), &svg).err());
                    let nodes: Vec<String> = laid
                        .placed
                        .iter()
                        .map(|p| format!("{{\"path\":{},\"frame\":{{\"x\":{},\"y\":{},\"width\":{},\"height\":{}}}}}", json_string(&p.node.label), p.frame.x, p.frame.y, p.frame.w, p.frame.h))
                        .collect();
                    state_slides.push(format!("{{\"number\":{},\"sourceSlide\":{},\"nodes\":[{}]}}", i + 1, source, nodes.join(",")));
                }
                if args.preview || args.pdf {
                    svgs.push(svg);
                }
            }
            // M15: cada defineLayout vira um slideLayout; o 1º slide dele dá posições e conteúdo fixo.
            let layout_index = slide.layout.as_ref().map(|l| match layouts.iter().position(|(spec, _): &(std::rc::Rc<model::LayoutSpec>, _)| spec.name == l.name) {
                Some(i) => (i, false),
                None => {
                    layouts.push((l.clone(), None));
                    (layouts.len() - 1, true)
                }
            });
            let first = layout_index.is_some_and(|(_, first)| first);
            let mut xml = emit::slide_xml(slide, &laid, &mut media, &lang, &fonts, first);
            if let (Some((li, true)), Some(part)) = (layout_index, xml.layout.take()) {
                let declared = &layouts[li].0.placeholders;
                // Opcional (`'title?'`) pode faltar: o layout do arquivo sai sem ele, de propósito.
                let absent = |n: &&String| !part.placeholders.iter().any(|p| &p.name == *n) && !layouts[li].0.optional.contains(n);
                let missing: Vec<String> = declared.iter().filter(absent).map(|n| format!("\"{n}\"")).collect();
                if !missing.is_empty() {
                    let names: Vec<String> = declared.iter().filter(absent).cloned().collect();
                    let many = names.len() > 1;
                    diags.add(
                        diag::Diag::new(Level::Info, "placeholder-unused", i + 1, slide.root.label.clone(), format!(
                            "O layout \"{}\" declara {} mas nenhum nó do 1º slide dele marca {}, então {} no layout do arquivo (as posições vêm do 1º slide). Marque um nó com placeholder=\"…\", tire o nome do defineLayout ou marque-o como opcional (\"title?\").",
                            layouts[li].0.name,
                            missing.join(", "),
                            if many { "esses placeholders" } else { "esse placeholder" },
                            if many { "eles não saem" } else { "ele não sai" }
                        ))
                        .with("layout", diag::Data::Str(layouts[li].0.name.clone()))
                        .with("placeholders", diag::Data::List(names)),
                    );
                }
                layouts[li].1 = Some(part);
            }
            slides.push(package::SlideOut { slide: xml, notes: slide.notes.clone(), notes_runs: slide.notes_runs.clone(), layout: layout_index.map(|(i, _)| i) });
        }
        deps.extend(media.files.iter().filter_map(|(_, source)| match source {
            emit::MediaSource::File(path) => Some(path.clone()),
            emit::MediaSource::Bytes(_) => None,
        }));
        for f in families {
            notes.push(format!("fonte \"{f}\" medida com a métrica da Liberation Sans (Arial); quebras podem diferir"));
        }
        // Notas dos módulos (avaliação do deck e funções de Container), sem repetir.
        let container_notes: Vec<String> = std::mem::take(&mut containers.borrow_mut().interp.notes);
        let mut seen_notes: Vec<String> = Vec::new();
        for note in module_notes.iter().cloned().chain(container_notes) {
            if !seen_notes.contains(&note) {
                diags.add(diag::Diag::new(Level::Warn, "module-warning", 0, "", format!("{note} (aviso de um módulo do deck ou do design system, via console.warn)")));
                seen_notes.push(note);
            }
        }
        // M8: EOT das faces usadas; o que não dá para embutir vira warning (font-not-embeddable).
        let mut font_parts: Vec<embed::FontPart> = Vec::new();
        if args.embed_fonts || config.embed_fonts {
            used_faces.sort_unstable();
            for face in used_faces {
                let Some(author) = fonts.author_face(face) else { continue };
                let label = format!("{} {}{}", author.family, author.weight, if author.italic { " italic" } else { "" });
                if author.index > 0 || !embed::is_truetype(author.data) {
                    diags.add(diag::Diag::new(Level::Warn, "font-not-embeddable", 0, "", format!("A fonte \"{label}\" não é um TrueType de uma face só (.otf CFF ou coleção .ttc) e não foi embutida.")));
                    continue;
                }
                match embed::fs_type_of(author.data) {
                    Ok(fs) if embed::is_embeddable(fs) => {}
                    Ok(_) => {
                        diags.add(diag::Diag::new(Level::Warn, "font-not-embeddable", 0, "", format!("A fonte \"{label}\" não permite embed (fsType restrito) e não foi embutida.")));
                        continue;
                    }
                    Err(e) => {
                        diags.add(diag::Diag::new(Level::Warn, "font-not-embeddable", 0, "", format!("A fonte \"{label}\": {e}")));
                        continue;
                    }
                }
                // Peso fora de 400/700 vai sob o nome da própria face ("Inter SemiBold"), como regular: é o typeface dos runs.
                let canonical = author.weight == 400 || author.weight == 700;
                let (family, style) = if canonical { (author.family.clone(), embed::style_of(author.weight == 700, author.italic)) } else { (fonts.face_name(face).to_string(), embed::style_of(false, author.italic)) };
                if font_parts.iter().any(|p| p.family == family && p.style == style) {
                    continue;
                }
                match embed::eot_of(author.data, &family) {
                    Ok(eot) => font_parts.push(embed::FontPart { family, style, eot }),
                    Err(e) => diags.add(diag::Diag::new(Level::Warn, "font-not-embeddable", 0, "", format!("A fonte \"{label}\": {e}"))),
                }
            }
        }
        let list = diags.into_vec();
        failed |= list.iter().any(|d| d.level == Level::Error);
        if args.state_out.is_some() {
            let diagnostics: Vec<(String, diag::Diag)> = list.iter().map(|d| (ctx.name.clone(), d.clone())).collect();
            state_sizes.push(format!(
                "{{\"size\":{},\"width\":{},\"height\":{},\"slides\":[{}],\"diagnostics\":{}}}",
                json_string(&ctx.name),
                spec.width,
                spec.height,
                state_slides.join(","),
                report::json(&diagnostics)
            ));
        }
        let count = slides.len();
        if args.command == "build" {
            let file = args.out.join(format!("{stem}.{}.pptx", ctx.name));
            let out = package::DeckOut { title: &title, document: config.document.clone(), width: spec.width, height: spec.height, slides, media, lang: &lang, theme, sections, layouts, fonts: font_parts };
            if let Err(e) = package::write_pptx(&file, &out) {
                eprintln!("\x1b[31merro\x1b[0m ao gravar {}: {e}", file.display());
                return ExitCode::from(1);
            }
            if args.pdf {
                // Como "Salvar como PDF" do PowerPoint: os slides ocultos ficam de fora.
                let pages: Vec<String> = svgs.iter().zip(&output).filter(|(_, s)| !s.hidden).map(|(svg, _)| svg.clone()).collect();
                let file = args.out.join(format!("{stem}.{}.pdf", ctx.name));
                match pdf::write(&pages, &title) {
                    Ok((bytes, skipped)) => {
                        if let Err(e) = std::fs::write(&file, bytes) {
                            eprintln!("\x1b[31merro\x1b[0m ao gravar {}: {e}", file.display());
                            return ExitCode::from(1);
                        }
                        if !skipped.is_empty() {
                            notes.push(format!("{}: sem {} (o PDF sai do SVG da prévia)", file.display(), skipped.join(", ")));
                        }
                        progress(args.json, &format!("\x1b[32m✓\x1b[0m {} ({} páginas)", file.display(), pages.len()));
                    }
                    Err(e) => {
                        eprintln!("\x1b[31merro\x1b[0m PDF de {}: {e}", file.display());
                        return ExitCode::from(1);
                    }
                }
            }
            if args.preview && !svgs.is_empty() {
                // <deck>.<size>/slide-NN.png e <deck>.<size>.overview.png, como no pptsx.
                let dir = args.out.join(format!("{stem}.{}", ctx.name));
                let _ = std::fs::create_dir_all(&dir);
                // Um PNG por slide, em paralelo; com --only, só os pedidos.
                let wanted = |n: usize| args.only.as_ref().is_none_or(|only| only.contains(&n));
                if let Some(only) = &args.only {
                    let missing: Vec<String> = only.iter().filter(|n| **n > svgs.len()).map(usize::to_string).collect();
                    if !missing.is_empty() {
                        notes.push(format!("--only: o deck {} tem {} slides; sem PNG para {}", ctx.name, svgs.len(), missing.join(", ")));
                    }
                }
                let jobs: Vec<(usize, &String)> = svgs.iter().enumerate().map(|(i, svg)| (i + 1, svg)).filter(|(n, _)| wanted(*n)).collect();
                let (dir, width) = (&dir, args.preview_width);
                let results: Vec<Result<(), String>> = std::thread::scope(|scope| {
                    let handles: Vec<_> = jobs.iter().map(|(n, svg)| scope.spawn(move || save_png(&dir.join(format!("slide-{n:02}.png")), preview::render_png(svg, width)))).collect();
                    handles.into_iter().map(|h| h.join().expect("thread do PNG")).collect()
                });
                unwritten.extend(results.into_iter().filter_map(Result::err));
                // O overview é do deck inteiro: com --only (olhar um slide rápido), fica de fora.
                let marks: Vec<(String, Option<Level>, bool)> = if args.only.is_some() { Vec::new() } else { svgs }
                    .into_iter()
                    .enumerate()
                    .map(|(i, svg)| (svg, preview::slide_badge(&list, i + 1), output[i].hidden))
                    .collect();
                if !marks.is_empty() {
                    let png = preview::render_overview(&preview::overview_svg(&marks, spec.width, spec.height, &fonts));
                    unwritten.extend(save_png(&args.out.join(format!("{stem}.{}.overview.png", ctx.name)), png).err());
                }
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            progress(args.json, &format!("\x1b[32m✓\x1b[0m {} ({count} slides, {ms:.1} ms)", file.display()));
        } else {
            progress(args.json, &format!("\x1b[32m✓\x1b[0m {stem} {} ({count} slides)", ctx.name));
        }
        all.extend(list.into_iter().map(|d| (ctx.name.clone(), d)));
    }
    // Avisos do Rust sem código do pptsx (resolve, fontes) vão à parte; o resto é o contrato do pptsx.
    for d in all.iter().filter(|(_, d)| d.code == "note").map(|(_, d)| d) {
        let place = if d.slide == 0 { "deck".to_string() } else { format!("slide {}", d.slide) };
        notes.push(format!("[{place}] {}", d.msg));
    }
    all.retain(|(_, d)| d.code != "note");
    for n in &notes {
        eprintln!("  \x1b[33maviso\x1b[0m {n}");
    }
    if args.command == "build" {
        unwritten.extend(save(&args.out.join(format!("{stem}.diagnostics.json")), report::json(&all)).err());
    }
    if let Some(dir) = &args.state_out {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let built_at = format!("{:02}:{:02}:{:02} UTC", secs / 3600 % 24, secs / 60 % 60, secs % 60);
        unwritten.extend(save(&dir.join("diagnostics.json"), report::json(&all)).err());
        unwritten.extend(save(&dir.join("state.json"), format!("{{\"builtAt\":{},\"sizes\":[{}]}}", json_string(&built_at), state_sizes.join(","))).err());
    }
    // check --json: os diagnósticos estruturados (o MCP e agentes leem isto).
    if args.json && args.command == "check" {
        println!("{}", report::json(&all));
    } else {
        println!("{}", report::summary(&all));
    }
    let total = started.elapsed().as_secs_f64() * 1000.0;
    progress(args.json, &format!("  avaliação do TSX {eval_ms:.1} ms · total {total:.1} ms"));
    for e in &unwritten {
        eprintln!("\x1b[31merro\x1b[0m {e}");
    }
    // Sai 1 com qualquer error e com qualquer saída que não foi gravada (agentes e CI dependem disso).
    if failed || !unwritten.is_empty() {
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn a_fatal_error_is_one_error_diagnostic_in_the_json_of_the_command() {
        let check = fatal_json("check", "16x9", "deck-error", "", "\x1b[31m/tmp/deck.tsx:11:8: `Card` não está definido\x1b[0m").expect("check");
        assert!(check.starts_with('[') && check.contains("\"severity\": \"error\"") && check.contains("\"code\": \"deck-error\"") && check.contains("\"slide\": 0"), "{check}");
        assert!(check.contains("\"file\": \"/tmp/deck.tsx\"") && check.contains("\"line\": 11") && check.contains("\"column\": 8") && !check.contains("\\u001b"), "{check}");
        let lint = fatal_json("lint", "", "deck-error", "", "x").expect("lint");
        assert!(lint.contains("\"findings\"") && lint.contains("\"code\": \"deck-error\""), "{lint}");
        assert!(fatal_json("build", "16x9", "deck-error", "", "x").is_none());
    }

    #[test]
    fn location_is_read_only_from_a_file_line_column_prefix() {
        assert_eq!(location_of("C:\\decks\\deck.tsx:3:11: Date não é suportado"), Some(("C:\\decks\\deck.tsx".to_string(), 3.0, 11.0)));
        assert_eq!(location_of("o export default do deck precisa ser defineDeck"), None);
    }

    #[test]
    fn help_is_only_for_the_help_flags() {
        assert!(help_text(&args(&["build", "deck.tsx"])).is_none());
        assert!(help_text(&args(&[])).is_none());
    }

    #[test]
    fn plain_help_is_the_whole_usage() {
        assert_eq!(help_text(&args(&["--help"])).as_deref(), Some(USAGE));
        assert_eq!(help_text(&args(&["-h"])).as_deref(), Some(USAGE));
        assert_eq!(help_text(&args(&["nada", "--help"])).as_deref(), Some(USAGE));
    }

    #[test]
    fn command_help_is_the_block_of_that_command_with_its_continuation_lines() {
        let build = help_text(&args(&["build", "deck.tsx", "-h"])).expect("ajuda");
        assert!(build.contains("pptsx-rs build <deck.tsx>") && build.contains("--watch") && build.contains("--serve"), "{build}");
        assert!(!build.contains("pptsx-rs check"), "{build}");
        let types = help_text(&args(&["types", "--help"])).expect("ajuda");
        assert!(types.contains("pptsx-rs types [pasta]") && !types.contains("pptsx-rs skill"), "{types}");
        let mcp = help_text(&args(&["mcp", "--help"])).expect("ajuda");
        assert!(mcp.contains("servidor MCP por stdio") && mcp.contains("preview, lint, guide, schema"), "{mcp}");
    }

    #[test]
    fn skill_help_names_its_flags() {
        let skill = help_text(&args(&["skill", "--help"])).expect("ajuda");
        assert!(["--bin ", "--bins", "--force", "--verify"].iter().all(|flag| skill.contains(flag)), "{skill}");
    }

    #[test]
    fn every_command_in_the_usage_has_a_block() {
        for command in ["build", "check", "tree", "lint", "init", "types", "skill", "mcp"] {
            assert!(usage_of(command).is_some_and(|b| b.starts_with(&format!("  pptsx-rs {command} "))), "{command}");
        }
        assert!(usage_of("buil").is_none());
    }
}
