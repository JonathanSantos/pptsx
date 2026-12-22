//! `pptsx-rs init [pasta] [--force] [--json]`: os mesmos arquivos do `pptsx init` do TS
//! (cli/scaffold.ts, cli/init.ts, cli/tsconfig.ts): deck.tsx de exemplo, tsconfig.json com o JSX
//! do pptsx, pptsx.config.ts, assets/.gitkeep, .gitignore e package.json. Sem `--force` um
//! deck.tsx existente aborta; .gitignore, package.json e tsconfig.json existentes são mesclados,
//! nunca apagados. `--ds <pacote|caminho>` monta o deck com os componentes do DS (um slide por
//! caso de catálogo) e a config que o registra, lendo o manifesto pelo avaliador (dsinfo.rs).
//! Sempre grava os tipos do pptsx e do `@pptsx/ds-kit` em `.pptsx/types/` e o `typeRoots` do tsconfig
//! (types.rs): o editor entende o deck e um DS sem `npm install`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use crate::js::value::{Obj, Value, arr_val, obj_val, str_val};

const DECK_FILE: &str = "deck.tsx";
const TSCONFIG_FILE: &str = "tsconfig.json";
const GITIGNORE_FILE: &str = ".gitignore";
const PACKAGE_FILE: &str = "package.json";
const GITIGNORE_ENTRY: &str = "dist/";
const NEXT_COMMAND: &str = "pptsx-rs build deck.tsx --size 16x9,4x3";

const DECK_TEMPLATE: &str = r##"// Deck criado por `pptsx-rs init`. Para gerar dist/deck.16x9.pptx, dist/deck.4x3.pptx e as prévias em PNG:
//   pptsx-rs build deck.tsx --size 16x9,4x3
// Durante a edição, `--watch` refaz o build a cada mudança salva.
import { Box, Deck, Shape, Slide, Text, defineDeck } from 'pptsx';

// O mesmo código serve para todos os tamanhos: valores responsivos ({ base, tall, wide })
// trocam o layout por breakpoint, sem ler ctx. Fonte e cor definidas no Slide descem para os Text.
export default defineDeck(() => (
  <Deck>
    <Slide backgroundColor="#1B2A4A" padding={48} justifyContent="flex-end" gap={16} color="#FFFFFF">
      <Shape kind="rect" width={56} height={6} fill="#F2A541" />
      <Text fontSize={44} fontWeight="bold">
        Meu primeiro deck
      </Text>
      <Text fontSize={20} color="#C9D3E8">
        TSX entra, PPTX editável sai.
      </Text>
    </Slide>

    <Slide backgroundColor="#FFFFFF" padding={48} gap={24} color="#44506A">
      <Text fontSize={32} fontWeight="bold" color="#1B2A4A">
        Como funciona
      </Text>
      <Box display="grid" gridTemplateColumns={{ base: 'repeat(2, minmax(0, 1fr))', tall: 'minmax(0, 1fr)' }} gap={24} flex={1}>
        <Box backgroundColor="#F4F6FA" borderRadius={8} padding={20} gap={8}>
          <Text fontSize={20} fontWeight="bold" color="#2F6FED">
            Layout em CSS
          </Text>
          <Text fontSize={16}>
            Box, Slide e Text usam box model, flexbox e grid: posições e tamanhos são calculados para cada formato.
          </Text>
        </Box>
        <Box backgroundColor="#F4F6FA" borderRadius={8} padding={20} gap={8}>
          <Text fontSize={20} fontWeight="bold" color="#2F6FED">
            Texto que cabe
          </Text>
          <Text fontSize={16}>
            Se o texto não couber, a fonte encolhe; o que não tiver jeito vira diagnóstico com o caminho até o nó.
          </Text>
        </Box>
      </Box>
      <Text fontSize={12} marginTop="auto" color="#667085">
        Rodapé no fim do slide com marginTop="auto".
      </Text>
    </Slide>
  </Deck>
));
"##;

const TSCONFIG_TEMPLATE: &str = r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",
    "strict": true,
    "jsx": "react-jsx",
    "jsxImportSource": "pptsx",
    "allowImportingTsExtensions": true,
    "noEmit": true,
    "skipLibCheck": true,
    "typeRoots": ["./.pptsx/types", "./node_modules/@types"]
  },
  "include": ["**/*.ts", "**/*.tsx"],
  "exclude": ["dist", ".pptsx"]
}
"#;

const CONFIG_TEMPLATE: &str = r#"import { defineConfig } from 'pptsx';

// Opções (todas opcionais; flags da CLI vencem a config):
//   sizes: ['16x9', '4x3']            tamanhos gerados quando --size não é passado
//   lang: 'pt-BR'                     idioma do texto (corretor ortográfico do PowerPoint)
//   fonts: [{ family, weight, file }] fontes próprias, caminhos relativos a este arquivo
//   textSafety: 0.97                  folga da quebra de linha (largura usada = disponível * fator)
//   lineBreaks: 'forced' | 'auto'     forced = linhas exatas do layout; auto = o PowerPoint requebra
export default defineConfig({});
"#;

const REQUIRED_JSX: &str = "react-jsx";
const REQUIRED_JSX_IMPORT_SOURCE: &str = "pptsx";

struct Args {
    dir: PathBuf,
    force: bool,
    json: bool,
    ds: Option<String>,
    /// `--no-ds`: o deck de exemplo só com primitivas, sem o design system do binário.
    no_ds: bool,
}

const USAGE: &str = "uso: pptsx-rs init [pasta] [--ds <pacote|caminho> | --no-ds] [--force] [--json]";

fn parse(argv: &[String]) -> Result<Args, String> {
    let mut dir = None;
    let mut force = false;
    let mut json = false;
    let mut ds = None;
    let mut no_ds = false;
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--force" => force = true,
            "--json" => json = true,
            "--ds" => ds = Some(it.next().ok_or("--ds precisa de um pacote ou caminho")?.to_string()),
            "--no-ds" => no_ds = true,
            other if other.starts_with('-') => return Err(format!("opção desconhecida: {other}\n{USAGE}")),
            other if dir.is_none() => dir = Some(PathBuf::from(other)),
            _ => return Err(USAGE.into()),
        }
    }
    if no_ds && ds.is_some() {
        return Err(format!("--ds e --no-ds não vão juntos\n{USAGE}"));
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let dir = dir.map_or(cwd.clone(), |d| if d.is_absolute() { d } else { cwd.join(d) });
    Ok(Args { dir, force, json, ds, no_ds })
}

struct Plan {
    writes: Vec<(String, String)>,
    kept: Vec<String>,
    warnings: Vec<String>,
    updated: Vec<String>,
    /// Os tipos do pptsx gravados em .pptsx/types (types.rs), quando deu certo.
    types: Option<String>,
}

// ───────────── mesclas (scaffold.ts, tsconfig.ts) ─────────────

fn gitignore_content(existing: Option<&str>) -> String {
    let Some(existing) = existing else { return format!("{GITIGNORE_ENTRY}\n") };
    if existing.lines().any(|l| l.trim() == GITIGNORE_ENTRY || l.trim() == "dist") {
        return existing.to_string();
    }
    let separator = if existing.is_empty() || existing.ends_with('\n') { "" } else { "\n" };
    format!("{existing}{separator}{GITIGNORE_ENTRY}\n")
}

/// Nome de pacote npm válido a partir do nome da pasta (minúsculas, sem espaços nem símbolos).
fn package_name_of(dir_name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in dir_name.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
            out.push(c);
            dash = false;
        } else if !dash {
            out.push('-');
            dash = true;
        }
    }
    let trimmed = out.trim_start_matches(['.', '_', '-']).trim_end_matches('-');
    if trimmed.is_empty() { "pptsx-deck".into() } else { trimmed.to_string() }
}

fn package_json_content(dir_name: &str) -> String {
    let mut o = Obj::new();
    o.insert(Rc::from("name"), str_val(&package_name_of(dir_name)));
    o.insert(Rc::from("private"), Value::Bool(true));
    o.insert(Rc::from("type"), str_val("module"));
    format!("{}\n", crate::mcp::pretty_json(&obj_val(o)))
}

enum Merge {
    Write { content: String, warning: Option<String> },
    Keep,
    Warn(String),
}

fn parse_object(raw: &str) -> Option<Obj> {
    match crate::js::parse_json(raw)? {
        Value::Object(o) => Some((*o).clone()),
        _ => None,
    }
}

/// Sem `type` ou com "commonjs" vira "module" (o deck é ESM), preservando o resto; um `type`
/// desconhecido só avisa.
fn merge_package_json(existing: Option<&str>, dir_name: &str) -> Merge {
    let Some(existing) = existing else { return Merge::Write { content: package_json_content(dir_name), warning: None } };
    let Some(mut pkg) = parse_object(existing) else {
        return Merge::Warn("package.json não é um JSON válido; mantido como está. Adicione \"type\": \"module\" à mão.".into());
    };
    let ty = pkg.get("type").cloned();
    match &ty {
        Some(Value::Str(s)) if &**s == "module" => return Merge::Keep,
        Some(Value::Str(s)) if &**s == "commonjs" => {}
        None | Some(Value::Undefined) => {}
        Some(other) => {
            let mut s = String::new();
            crate::js::value::to_json(other, &mut s);
            return Merge::Warn(format!("package.json tem \"type\": {s}; o deck precisa de \"type\": \"module\". Mantido como está: ajuste à mão."));
        }
    }
    let switched = matches!(&ty, Some(Value::Str(s)) if &**s == "commonjs");
    pkg.insert(Rc::from("type"), str_val("module"));
    let content = format!("{}\n", crate::mcp::pretty_json(&obj_val(pkg)));
    let warning = switched.then(|| "package.json: \"type\" trocado de \"commonjs\" para \"module\" (o deck é ESM). Se este pacote tem código CommonJS, deixe o deck numa pasta própria com o seu package.json.".to_string());
    Merge::Write { content, warning }
}

/// tsconfig é JSONC: tira comentários e vírgulas finais, ciente de strings.
fn strip_jsonc(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '"' {
            let mut end = i + 1;
            while end < chars.len() && chars[end] != '"' {
                end += if chars[end] == '\\' { 2 } else { 1 };
            }
            out.extend(&chars[i..(end + 1).min(chars.len())]);
            i = end + 1;
        } else if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
        } else if c == ',' && chars[i + 1..].iter().find(|ch| !ch.is_whitespace()).is_some_and(|ch| matches!(ch, '}' | ']')) {
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// tsconfig existente: completa jsx/jsxImportSource ausentes; valores diferentes ficam e avisam.
fn merge_tsconfig(existing: &str) -> Merge {
    let hint = format!("O deck precisa de compilerOptions.jsx = \"{REQUIRED_JSX}\" e jsxImportSource = \"{REQUIRED_JSX_IMPORT_SOURCE}\".");
    let Some(mut tsconfig) = parse_object(&strip_jsonc(existing)) else {
        return Merge::Warn(format!("tsconfig.json não é um JSON válido; mantido como está. {hint}"));
    };
    let mut options = match tsconfig.get("compilerOptions") {
        Some(Value::Object(o)) => (**o).clone(),
        _ => Obj::new(),
    };
    let required: BTreeMap<&str, &str> = [("jsx", REQUIRED_JSX), ("jsxImportSource", REQUIRED_JSX_IMPORT_SOURCE)].into_iter().collect();
    let conflicts: Vec<String> = required
        .iter()
        .filter_map(|(k, v)| match options.get(*k) {
            None | Some(Value::Undefined) => None,
            Some(Value::Str(s)) if &**s == *v => None,
            Some(other) => {
                let mut s = String::new();
                crate::js::value::to_json(other, &mut s);
                Some(format!("{k} = {s}"))
            }
        })
        .collect();
    if !conflicts.is_empty() {
        return Merge::Warn(format!("tsconfig.json tem compilerOptions.{}; mantido como está. {hint}", conflicts.join(", ")));
    }
    let missing: Vec<(&str, &str)> = required.iter().filter(|(k, _)| matches!(options.get(**k), None | Some(Value::Undefined))).map(|(k, v)| (*k, *v)).collect();
    // `typeRoots` com a cópia local dos tipos (types.rs): ausente → o do scaffold; presente sem ela → entra na frente.
    let type_roots: Option<Vec<Value>> = match options.get("typeRoots") {
        None | Some(Value::Undefined) => Some(crate::types::TYPE_ROOTS.iter().map(|r| str_val(r)).collect()),
        Some(Value::Array(existing)) => {
            let items = existing.borrow();
            let has_local = items.iter().any(|v| matches!(v, Value::Str(s) if &**s == crate::types::TYPE_ROOTS[0]));
            if has_local { None } else { Some(std::iter::once(str_val(crate::types::TYPE_ROOTS[0])).chain(items.iter().cloned()).collect()) }
        }
        Some(_) => None,
    };
    if missing.is_empty() && type_roots.is_none() {
        return Merge::Keep;
    }
    for (k, v) in &missing {
        options.insert(Rc::from(*k), str_val(v));
    }
    if let Some(roots) = &type_roots {
        options.insert(Rc::from("typeRoots"), arr_val(roots.clone()));
    }
    tsconfig.insert(Rc::from("compilerOptions"), obj_val(options));
    let mut added: Vec<String> = missing.iter().map(|(k, v)| format!("{k} = \"{v}\"")).collect();
    if type_roots.is_some() {
        added.push(format!("typeRoots com os tipos do pptsx em {}", crate::types::TYPES_ROOT));
    }
    Merge::Write {
        content: format!("{}\n", crate::mcp::pretty_json(&obj_val(tsconfig))),
        warning: Some(format!("tsconfig.json: adicionado compilerOptions.{} (o deck compila o JSX contra o pptsx).", added.join(" e "))),
    }
}

// ───────────── plano e IO (init.ts) ─────────────

/// tsconfig com o DS (ds-scaffold.ts dsTsconfigOf): a pasta do DS em .ts entra no `include`; no
/// monorepo do pptsx, `extends` traz os paths para o fonte.
fn ds_tsconfig(ds: &crate::dsinfo::DsInfo) -> String {
    let Some(base) = parse_object(TSCONFIG_TEMPLATE) else { return TSCONFIG_TEMPLATE.into() };
    if let (Some(dir), Some(Value::Array(inc))) = (&ds.ds_dir, base.get("include")) {
        inc.borrow_mut().push(str_val(&format!("{dir}/**/*.ts")));
        inc.borrow_mut().push(str_val(&format!("{dir}/**/*.tsx")));
    }
    if let Some(ext) = &ds.tsconfig_extends {
        let mut out = Obj::new();
        out.insert(Rc::from("extends"), str_val(ext));
        for k in ["include", "exclude"] {
            if let Some(v) = base.get(k) {
                out.insert(Rc::from(k), v.clone());
            }
        }
        return format!("{}\n", crate::mcp::pretty_json(&obj_val(out)));
    }
    format!("{}\n", crate::mcp::pretty_json(&obj_val(base)))
}

fn scaffold_files(dir_name: &str, ds: Option<&crate::dsinfo::DsInfo>) -> Vec<(String, String)> {
    let (deck, tsconfig, config) = match ds {
        // O DS do binário não tem regra de lint e leva o tema pelo próprio `Deck`: a config fica a de sempre.
        Some(ds) if ds.embedded => (crate::dsinfo::deck_content(ds), TSCONFIG_TEMPLATE.to_string(), CONFIG_TEMPLATE.to_string()),
        Some(ds) => (crate::dsinfo::deck_content(ds), ds_tsconfig(ds), crate::dsinfo::config_content(ds)),
        None => (DECK_TEMPLATE.to_string(), TSCONFIG_TEMPLATE.to_string(), CONFIG_TEMPLATE.to_string()),
    };
    vec![
        (DECK_FILE.into(), deck),
        (TSCONFIG_FILE.into(), tsconfig),
        ("pptsx.config.ts".into(), config),
        ("assets/.gitkeep".into(), String::new()),
        (GITIGNORE_FILE.into(), gitignore_content(None)),
        (PACKAGE_FILE.into(), package_json_content(dir_name)),
    ]
}

/// .gitignore e package.json são sempre mesclados (--force não apaga o que o usuário tinha);
/// tsconfig.json existente só ganha as chaves de JSX que faltam (--force o substitui).
fn plan(dir: &Path, force: bool, ds: Option<&crate::dsinfo::DsInfo>) -> Result<Plan, String> {
    let dir_name = dir.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "pptsx-deck".into());
    let files = scaffold_files(&dir_name, ds);
    let existing: BTreeMap<String, String> = files.iter().filter_map(|(p, _)| std::fs::read_to_string(dir.join(p)).ok().map(|c| (p.clone(), c))).collect();
    if existing.contains_key(DECK_FILE) && !force {
        return Err(format!("{} já existe; use --force para sobrescrever (pptsx-rs init <pasta> --force)", dir.join(DECK_FILE).display()));
    }
    let mut out = Plan { writes: Vec::new(), kept: Vec::new(), warnings: Vec::new(), updated: Vec::new(), types: None };
    for (path, content) in files {
        let current = existing.get(&path).map(String::as_str);
        let merge = match path.as_str() {
            GITIGNORE_FILE => {
                let merged = gitignore_content(current);
                if current == Some(merged.as_str()) && !force { Merge::Keep } else { Merge::Write { content: merged, warning: None } }
            }
            PACKAGE_FILE => merge_package_json(current, &dir_name),
            _ if current.is_none() || force => Merge::Write { content, warning: None },
            TSCONFIG_FILE => merge_tsconfig(current.unwrap_or_default()),
            _ => Merge::Keep,
        };
        match merge {
            Merge::Write { content, warning } => {
                if existing.contains_key(&path) {
                    out.updated.push(path.clone());
                }
                out.writes.push((path, content));
                out.warnings.extend(warning);
            }
            Merge::Keep => out.kept.push(path),
            Merge::Warn(w) => {
                out.kept.push(path);
                out.warnings.push(w);
            }
        }
    }
    Ok(out)
}

fn summary(dir: &Path, p: &Plan, ds_sizes: &[String]) -> String {
    let cwd = std::env::current_dir().unwrap_or_default();
    let target = dir.strip_prefix(&cwd).map(|r| r.display().to_string()).unwrap_or_else(|_| dir.display().to_string());
    let mut lines = vec![format!("Projeto pptsx em {}:", dir.display())];
    lines.extend(p.writes.iter().map(|(path, _)| format!("  {} {path}", if p.updated.contains(path) { "atualizado" } else { "criado    " })));
    lines.extend(p.kept.iter().map(|path| format!("  mantido    {path}")));
    lines.extend(p.types.iter().map(|t| format!("  tipos      {t}")));
    lines.extend(p.warnings.iter().map(|w| format!("\n▲ {w}")));
    lines.push(String::new());
    lines.push("Próximos passos:".into());
    if !target.is_empty() {
        lines.push(format!("  cd {target}"));
    }
    let next = if ds_sizes.is_empty() { NEXT_COMMAND.to_string() } else { crate::dsinfo::build_command(ds_sizes) };
    lines.push(format!("  {next}"));
    lines.push(format!("  {} --watch", next.split("   (").next().unwrap_or(&next)));
    lines.join("\n")
}

/// `pptsx-rs types [pasta]`: só os tipos e o `typeRoots` do tsconfig (para um projeto que já tem deck).
pub fn run_types(argv: &[String]) -> ExitCode {
    let cwd = std::env::current_dir().unwrap_or_default();
    let dir = argv.first().map_or(cwd.clone(), |d| if Path::new(d).is_absolute() { PathBuf::from(d) } else { cwd.join(d) });
    if let Err(e) = std::fs::create_dir_all(&dir) {
        eprintln!("\x1b[31merro\x1b[0m não foi possível criar {}: {e}", dir.display());
        return ExitCode::from(1);
    }
    let n = match crate::types::write(&dir) {
        Ok(n) => n,
        Err(e) => {
            eprintln!("\x1b[31merro\x1b[0m {e}");
            return ExitCode::from(1);
        }
    };
    let tsconfig = dir.join(TSCONFIG_FILE);
    let note = match std::fs::read_to_string(&tsconfig) {
        Ok(existing) => match merge_tsconfig(&existing) {
            Merge::Write { content, warning } => {
                if let Err(e) = std::fs::write(&tsconfig, content) {
                    eprintln!("\x1b[31merro\x1b[0m {e}");
                    return ExitCode::from(1);
                }
                warning.unwrap_or_else(|| "tsconfig.json atualizado".into())
            }
            Merge::Keep => "tsconfig.json já aponta para os tipos".into(),
            Merge::Warn(w) => w,
        },
        Err(_) => {
            if let Err(e) = std::fs::write(&tsconfig, TSCONFIG_TEMPLATE) {
                eprintln!("\x1b[31merro\x1b[0m {e}");
                return ExitCode::from(1);
            }
            "tsconfig.json criado".into()
        }
    };
    println!("Tipos do pptsx {}, do @pptsx/ds e do @pptsx/ds-kit em {}/{} ({n} arquivos); {}.", env!("CARGO_PKG_VERSION"), dir.display(), crate::types::TYPES_ROOT, note.trim_end_matches('.'));
    ExitCode::SUCCESS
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
    // Sem `--ds`, o deck nasce com o design system do binário; `--no-ds` deixa só as primitivas.
    let spec = if args.no_ds { None } else { Some(args.ds.as_deref().unwrap_or(crate::js::DS)) };
    let ds = match spec.map(|spec| crate::dsinfo::load(spec, &args.dir, &cwd)).transpose() {
        Ok(info) => info,
        Err(e) => {
            eprintln!("\x1b[31merro\x1b[0m {e}");
            return ExitCode::from(1);
        }
    };
    let mut plan = match plan(&args.dir, args.force, ds.as_ref()) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("\x1b[31merro\x1b[0m {e}");
            return ExitCode::from(1);
        }
    };
    if let Err(e) = std::fs::create_dir_all(&args.dir) {
        eprintln!("\x1b[31merro\x1b[0m não foi possível criar {}: {e}", args.dir.display());
        return ExitCode::from(1);
    }
    match crate::types::write(&args.dir) {
        Ok(n) => plan.types = Some(format!("{}/ ({n} arquivos de tipos do pptsx {}, do @pptsx/ds e do @pptsx/ds-kit; typeRoots do tsconfig: o editor entende o deck e um DS sem npm install)", crate::types::TYPES_ROOT, env!("CARGO_PKG_VERSION"))),
        Err(e) => plan.warnings.push(format!("tipos do pptsx não gravados: {e}")),
    }
    for (path, content) in &plan.writes {
        let file = args.dir.join(path);
        if let Some(parent) = file.parent()
            && let Err(e) = std::fs::create_dir_all(parent) {
                eprintln!("\x1b[31merro\x1b[0m não foi possível criar {}: {e}", parent.display());
                return ExitCode::from(1);
            }
        if let Err(e) = std::fs::write(&file, content) {
            eprintln!("\x1b[31merro\x1b[0m não foi possível gravar {}: {e}", file.display());
            return ExitCode::from(1);
        }
    }
    if args.json {
        // No --json o stdout é só o JSON; os avisos vão para stderr para não se perder.
        for w in &plan.warnings {
            eprintln!("▲ {w}");
        }
        let files: Vec<Value> = plan.writes.iter().map(|(p, _)| str_val(&args.dir.join(p).display().to_string())).collect();
        let mut o = Obj::new();
        o.insert(Rc::from("files"), arr_val(files));
        if plan.types.is_some() {
            o.insert(Rc::from("types"), str_val(&args.dir.join(crate::types::TYPES_DIR).display().to_string()));
        }
        println!("{}", crate::mcp::pretty_json(&obj_val(o)));
    } else {
        println!("{}", summary(&args.dir, &plan, ds.as_ref().map_or(&[][..], |d| d.sizes.as_slice())));
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(merge: Merge) -> (Obj, Option<String>) {
        match merge {
            Merge::Write { content, warning } => (parse_object(&content).expect("JSON gravado"), warning),
            Merge::Keep => panic!("esperava Write, veio Keep"),
            Merge::Warn(w) => panic!("esperava Write, veio Warn: {w}"),
        }
    }

    fn str_of(o: &Obj, key: &str) -> String {
        o.get(key).map(Value::to_js_string).unwrap_or_default()
    }

    fn options_of(o: &Obj) -> Obj {
        match o.get("compilerOptions") {
            Some(Value::Object(opts)) => (**opts).clone(),
            _ => panic!("sem compilerOptions"),
        }
    }

    #[test]
    fn package_name_is_lowercase_ascii_with_single_dashes() {
        assert_eq!(package_name_of("Meu Deck"), "meu-deck");
        assert_eq!(package_name_of("Apresentações Clientes"), "apresenta-es-clientes");
        assert_eq!(package_name_of("Q3.2026_final"), "q3.2026_final");
        assert_eq!(package_name_of("__.deck-"), "deck");
    }

    #[test]
    fn package_name_falls_back_when_nothing_is_left() {
        assert_eq!(package_name_of("!!!"), "pptsx-deck");
        assert_eq!(package_name_of(""), "pptsx-deck");
    }

    #[test]
    fn gitignore_appends_dist_once_and_respects_the_missing_newline() {
        assert_eq!(gitignore_content(None), "dist/\n");
        assert_eq!(gitignore_content(Some("node_modules")), "node_modules\ndist/\n");
        assert_eq!(gitignore_content(Some("node_modules\n")), "node_modules\ndist/\n");
        assert_eq!(gitignore_content(Some("x\ndist\n")), "x\ndist\n");
        assert_eq!(gitignore_content(Some("  dist/  \n")), "  dist/  \n");
    }

    #[test]
    fn jsonc_loses_comments_and_trailing_commas_but_not_string_contents() {
        let raw = "{\n  // comentário\n  \"url\": \"http://x/*y*/\", /* bloco */\n  \"q\": \"a\\\"//b\",\n  \"list\": [1, 2,],\n}\n";
        let o = parse_object(&strip_jsonc(raw)).expect("JSON depois do strip");
        assert_eq!(str_of(&o, "url"), "http://x/*y*/");
        assert_eq!(str_of(&o, "q"), "a\"//b");
        assert_eq!(str_of(&o, "list"), "1,2");
    }

    #[test]
    fn tsconfig_without_jsx_gains_jsx_import_source_and_type_roots() {
        let (ts, warning) = written(merge_tsconfig("{ \"compilerOptions\": { \"strict\": true } }"));
        let opts = options_of(&ts);
        assert_eq!(str_of(&opts, "jsx"), REQUIRED_JSX);
        assert_eq!(str_of(&opts, "jsxImportSource"), REQUIRED_JSX_IMPORT_SOURCE);
        assert_eq!(str_of(&opts, "strict"), "true");
        assert_eq!(str_of(&opts, "typeRoots"), crate::types::TYPE_ROOTS.join(","));
        assert!(warning.is_some_and(|w| w.contains("jsx")));
    }

    #[test]
    fn tsconfig_type_roots_get_the_local_types_in_front() {
        let (ts, _) = written(merge_tsconfig("{ \"compilerOptions\": { \"jsx\": \"react-jsx\", \"jsxImportSource\": \"pptsx\", \"typeRoots\": [\"./types\"] } }"));
        assert_eq!(str_of(&options_of(&ts), "typeRoots"), format!("{},./types", crate::types::TYPE_ROOTS[0]));
    }

    #[test]
    fn tsconfig_already_complete_is_kept() {
        let complete = format!("{{ \"compilerOptions\": {{ \"jsx\": \"react-jsx\", \"jsxImportSource\": \"pptsx\", \"typeRoots\": [\"{}\"] }} }}", crate::types::TYPE_ROOTS[0]);
        assert!(matches!(merge_tsconfig(&complete), Merge::Keep));
    }

    #[test]
    fn tsconfig_with_another_jsx_or_invalid_json_only_warns() {
        assert!(matches!(merge_tsconfig("{ \"compilerOptions\": { \"jsx\": \"preserve\" } }"), Merge::Warn(w) if w.contains("jsx = \"preserve\"")));
        assert!(matches!(merge_tsconfig("{ nada"), Merge::Warn(w) if w.contains("não é um JSON válido")));
    }

    #[test]
    fn package_json_new_has_name_private_and_module() {
        let (pkg, warning) = written(merge_package_json(None, "Meu Deck"));
        assert_eq!((str_of(&pkg, "name"), str_of(&pkg, "private"), str_of(&pkg, "type")), ("meu-deck".into(), "true".into(), "module".into()));
        assert!(warning.is_none());
    }

    #[test]
    fn package_json_commonjs_becomes_module_with_a_warning_and_keeps_the_rest() {
        let (pkg, warning) = written(merge_package_json(Some("{ \"name\": \"legado\", \"type\": \"commonjs\" }"), "x"));
        assert_eq!((str_of(&pkg, "name"), str_of(&pkg, "type")), ("legado".into(), "module".into()));
        assert!(warning.is_some_and(|w| w.contains("commonjs")));
        let (pkg, warning) = written(merge_package_json(Some("{ \"name\": \"sem-type\" }"), "x"));
        assert_eq!(str_of(&pkg, "type"), "module");
        assert!(warning.is_none());
    }

    #[test]
    fn package_json_module_is_kept_and_odd_values_only_warn() {
        assert!(matches!(merge_package_json(Some("{ \"type\": \"module\" }"), "x"), Merge::Keep));
        assert!(matches!(merge_package_json(Some("{ \"type\": 3 }"), "x"), Merge::Warn(w) if w.contains("\"type\": 3")));
        assert!(matches!(merge_package_json(Some("não é json"), "x"), Merge::Warn(_)));
    }

    #[test]
    fn scaffold_without_ds_writes_the_six_files_of_a_deck_folder() {
        let names: Vec<String> = scaffold_files("deck", None).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, [DECK_FILE, TSCONFIG_FILE, "pptsx.config.ts", "assets/.gitkeep", GITIGNORE_FILE, PACKAGE_FILE]);
    }
}
