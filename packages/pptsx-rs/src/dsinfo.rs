//! Um design system visto pelo binário (`init --ds`, `skill --ds`, `mcp --ds`): o manifesto que
//! `createDs`/`defineDs` exportam (`ds` nomeado ou default), lido pelo avaliador do módulo do DS, e
//! o schema das props lido dos tipos (dsprops.rs). O módulo pode ser um caminho `.ts`/`.tsx`, uma
//! pasta ou um pacote em `node_modules`.

use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::js::value::{Obj, Value, to_json};

pub struct DsComponent {
    pub name: String,
    pub display_name: Option<String>,
    pub guide: Option<String>,
    /// Props do 1º caso do catálogo (o exemplo do deck inicial e do ds.md).
    pub props: Option<Rc<Obj>>,
    /// Já é um slide inteiro (a raiz do que devolve é `<Slide>`): no deck inicial vai direto no `<Deck>`.
    pub slide: bool,
}

pub struct DsInfo {
    pub name: String,
    pub version: String,
    /// O especificador que o deck e a config importam (o pacote, ou um caminho relativo com extensão).
    pub import_from: String,
    /// `import { ds } from …` (nomeado) ou `import ds from …` (default).
    pub named: bool,
    pub has_theme: bool,
    /// `light1` e `dark1` do tema, para o fundo e o texto do deck inicial.
    pub background: Option<String>,
    pub ink: Option<String>,
    pub components: Vec<DsComponent>,
    pub rules: Vec<(String, String, Option<String>)>,
    pub guide: Option<String>,
    pub schema: Option<Value>,
    /// O arquivo de entrada do DS (canônico) e se ele veio de um caminho local (e não de um pacote).
    pub entry: PathBuf,
    pub by_path: bool,
    /// O DS vem de dentro do binário (`@pptsx/ds`): o import funciona em qualquer pasta, sem config nem cópia.
    pub embedded: bool,
    /// Pasta do DS relativa ao deck quando ele é um caminho `.ts`/`.tsx` fora da pasta (entra no `include`).
    pub ds_dir: Option<String>,
    /// `extends` do tsconfig quando o deck fica dentro do monorepo do pptsx.
    pub tsconfig_extends: Option<String>,
    /// `sizes` do manifesto (`createDs({ sizes })`): os tamanhos para que o DS foi desenhado.
    pub sizes: Vec<String>,
    /// `fonts` do manifesto, como "Família peso" (o deck que registra o DS herda essas faces).
    pub fonts: Vec<String>,
    /// O DS traz `starter.tsx` (o deck inicial do `init --ds`).
    pub has_starter: bool,
    /// O que o módulo exporta além do manifesto e dos componentes (`tokens`, `theme`…).
    pub extra_exports: Vec<String>,
}

const DS_ENTRIES: [&str; 7] = ["index.ts", "index.tsx", "ds.ts", "index.js", "src/index.ts", "src/index.tsx", "src/ds.ts"];

fn get<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key).filter(|v| !v.is_nullish()),
        _ => None,
    }
}

fn get_str(v: &Value, key: &str) -> Option<String> {
    get(v, key).map(Value::to_js_string).filter(|s| !s.is_empty())
}

/// Caminho relativo com `/`, começando por `./` ou `../`.
/// O caminho absoluto e sem `.`/`..`, com os links simbólicos resolvidos até onde o caminho existe. Uma pasta
/// que o `init` ainda vai criar não existe para o `canonicalize`: sem isto, `init ../../decks/novo` contava os
/// `..` como pastas de verdade e o import do DS saía com níveis a mais.
fn resolved(path: &Path) -> PathBuf {
    if let Ok(real) = std::fs::canonicalize(path) {
        return real;
    }
    let absolute = if path.is_absolute() { path.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(path) };
    let mut clean = PathBuf::new();
    for part in absolute.components() {
        match part {
            std::path::Component::ParentDir => {
                clean.pop();
            }
            std::path::Component::CurDir => {}
            other => clean.push(other.as_os_str()),
        }
    }
    // O ancestral que já existe pode estar atrás de um link (/tmp → /private/tmp): resolve-o e recoloca o resto.
    let existing = clean.ancestors().find(|dir| dir.exists()).map(Path::to_path_buf).unwrap_or_default();
    let rest = clean.strip_prefix(&existing).map(Path::to_path_buf).unwrap_or_default();
    std::fs::canonicalize(&existing).unwrap_or(existing).join(rest)
}

fn relative_import(from: &Path, to: &Path) -> String {
    let (from, to) = (resolved(from), resolved(to));
    let f: Vec<_> = from.components().collect();
    let t: Vec<_> = to.components().collect();
    let common = f.iter().zip(&t).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = (common..f.len()).map(|_| "..".to_string()).collect();
    parts.extend(t[common..].iter().map(|c| c.as_os_str().to_string_lossy().into_owned()));
    let rel = parts.join("/");
    if rel.starts_with("..") { rel } else { format!("./{rel}") }
}

fn is_path_spec(spec: &str, cwd: &Path) -> bool {
    spec.starts_with('.') || Path::new(spec).is_absolute() || cwd.join(spec).exists()
}

/// Caminho → o arquivo de entrada (pasta: index.ts, ds.ts…); pacote → resolvido como o deck resolveria.
pub fn entry_of(spec: &str, cwd: &Path) -> Result<(PathBuf, bool), String> {
    if !is_path_spec(spec, cwd) {
        let file = crate::js::resolve_import(cwd, spec).ok_or_else(|| format!("--ds {spec}: pacote não encontrado em node_modules a partir de {}", cwd.display()))?;
        return Ok((file, false));
    }
    let target = if Path::new(spec).is_absolute() { PathBuf::from(spec) } else { cwd.join(spec) };
    if target.is_dir() {
        let file = DS_ENTRIES.iter().map(|e| target.join(e)).find(|p| p.is_file()).ok_or_else(|| format!("--ds {spec}: a pasta não tem {}", DS_ENTRIES.join(", ")))?;
        return Ok((file, true));
    }
    if !target.is_file() {
        return Err(format!("--ds {spec}: arquivo não encontrado"));
    }
    Ok((target, true))
}

fn monorepo_tsconfig(deck_dir: &Path) -> Option<String> {
    let mut dir = std::fs::canonicalize(deck_dir).ok()?;
    loop {
        let candidate = dir.join("tsconfig.monorepo.json");
        if candidate.is_file() {
            return Some(relative_import(deck_dir, &candidate));
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn components_of(manifest: &Value) -> Vec<DsComponent> {
    let Some(Value::Array(list)) = get(manifest, "components") else { return Vec::new() };
    list.borrow()
        .iter()
        .filter_map(|meta| {
            let name = get_str(meta, "name")?;
            let props = match get(meta, "catalog") {
                Some(Value::Array(cases)) => cases.borrow().first().and_then(|case| match get(case, "props") {
                    Some(Value::Object(p)) => Some(p.clone()),
                    _ => None,
                }),
                _ => None,
            };
            Some(DsComponent { name, display_name: get_str(meta, "displayName"), guide: get_str(meta, "guide"), props, slide: false })
        })
        .collect()
}

/// Marca os componentes que já são um slide inteiro, chamando cada um com as props do catálogo: sem isso o
/// catálogo do `init --ds` os punha dentro de outro `<Slide>` e o deck inicial não compilava. A função vem do
/// export com o nome do componente ou de `implementations` (createDs), na ordem de `components`.
fn mark_slides(interp: &mut crate::js::Interp, manifest: &Value, exports: &Obj, components: &mut [DsComponent]) {
    let metas: Vec<Value> = match get(manifest, "components") {
        Some(Value::Array(list)) => list.borrow().clone(),
        _ => return,
    };
    let implementations: Vec<Value> = match get(manifest, "implementations") {
        Some(Value::Array(list)) => list.borrow().clone(),
        _ => Vec::new(),
    };
    for c in components.iter_mut() {
        let Some(props) = &c.props else { continue };
        let position = metas.iter().position(|m| get_str(m, "name").as_deref() == Some(c.name.as_str()));
        let Some(f) = exports.get(c.name.as_str()).cloned().or_else(|| position.and_then(|i| implementations.get(i).cloned())) else { continue };
        c.slide = matches!(interp.call(&f, vec![crate::js::value::obj_val((**props).clone())]), Ok(Value::Element(e)) if e.kind == crate::js::Kind::Slide);
    }
}

/// Os itens de uma lista do manifesto que `f` sabe ler.
fn list_of(manifest: &Value, key: &str, f: impl Fn(&Value) -> Option<String>) -> Vec<String> {
    match get(manifest, key) {
        Some(Value::Array(items)) => items.borrow().iter().filter_map(f).collect(),
        _ => Vec::new(),
    }
}

/// (id, severidade, descrição) de cada regra do manifesto; a descrição vem de `defineRule(..., description)`.
fn rules_of(manifest: &Value) -> Vec<(String, String, Option<String>)> {
    let Some(Value::Array(list)) = get(manifest, "rules") else { return Vec::new() };
    list.borrow().iter().filter_map(|r| Some((get_str(r, "id")?, get_str(r, "severity").unwrap_or_else(|| "warning".into()), get_str(r, "description")))).collect()
}

/// O manifesto entre os exports de um módulo de DS: `ds` nomeado (true) ou o default (false).
pub fn manifest_of(exports: &Obj) -> Option<(Value, bool)> {
    let named = |key: &str| exports.get(key).filter(|v| get_str(v, "name").is_some()).cloned();
    named("ds").map(|v| (v, true)).or_else(|| named("default").map(|v| (v, false)))
}

/// Carrega o módulo do DS e lê o manifesto. `deck_dir` é a pasta do deck que vai importá-lo.
pub fn load(spec: &str, deck_dir: &Path, cwd: &Path) -> Result<DsInfo, String> {
    let (file, by_path) = entry_of(spec, cwd)?;
    let (mut interp, exports) = crate::js::evaluate_exports(&file)?;
    let Some((manifest, named)) = manifest_of(&exports) else {
        return Err(format!("--ds {spec}: o módulo precisa exportar \"ds\" (ou default) um defineDs/createDs"));
    };
    let is_ts = file.extension().is_some_and(|e| e == "ts" || e == "tsx");
    let import_from = if by_path { relative_import(deck_dir, &file) } else { spec.to_string() };
    let inside = std::fs::canonicalize(&file).ok().zip(std::fs::canonicalize(deck_dir).ok()).is_some_and(|(f, d)| f.starts_with(&d));
    let ds_dir = (by_path && is_ts && !inside).then(|| file.parent().map(|p| relative_import(deck_dir, p)).unwrap_or_else(|| ".".into()));
    let theme = get(&manifest, "theme").and_then(crate::config::theme_of);
    let color = |slot: &str| theme.as_ref().and_then(|t| t.colors.iter().find(|(k, _)| k == slot).map(|(_, hex)| format!("#{hex}")));
    let mut components = components_of(&manifest);
    mark_slides(&mut interp, &manifest, &exports, &mut components);
    let entry = std::fs::canonicalize(&file).unwrap_or(file);
    let has_starter = starter_template(&entry).is_some();
    let extra_exports: Vec<String> = exports
        .keys()
        .map(|k| k.to_string())
        .filter(|k| k != "ds" && k != "default" && !components.iter().any(|c| &c.name == k))
        .collect();
    Ok(DsInfo {
        name: get_str(&manifest, "name").unwrap_or_else(|| spec.to_string()),
        version: get_str(&manifest, "version").unwrap_or_else(|| "0.0.0".into()),
        import_from,
        named,
        has_theme: theme.is_some(),
        background: color("light1"),
        ink: color("dark1"),
        components,
        rules: rules_of(&manifest),
        guide: get_str(&manifest, "guide"),
        schema: crate::dsprops::schema_of(&interp, &manifest),
        sizes: list_of(&manifest, "sizes", |v| match v {
            Value::Str(s) => Some(s.to_string()),
            _ => None,
        }),
        fonts: list_of(&manifest, "fonts", |f| {
            let family = get_str(f, "family")?;
            let weight = get(f, "weight").map_or_else(|| "400".to_string(), |w| match w.to_js_string().as_str() {
                "regular" => "400".to_string(),
                "bold" => "700".to_string(),
                other => other.to_string(),
            });
            let italic = matches!(get(f, "italic"), Some(Value::Bool(true)));
            Some(format!("{family} {weight}{}", if italic { " itálico" } else { "" }))
        }),
        has_starter,
        extra_exports,
        embedded: crate::js::is_embedded(&entry),
        entry,
        by_path,
        ds_dir,
        tsconfig_extends: monorepo_tsconfig(deck_dir),
    })
}

fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$') && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn is_safe_string(s: &str) -> bool {
    !s.chars().any(|c| matches!(c, '"' | '{' | '}' | '<' | '>' | '\\' | '\n'))
}

/// O componente em JSX com as props de um caso do catálogo (ds-scaffold.ts componentUsageOf): um
/// elemento (slot) vira `{<Text>nome</Text>}` para o autor trocar.
pub fn usage_of(component: &DsComponent) -> String {
    let mut attrs: Vec<String> = Vec::new();
    if let Some(props) = &component.props {
        for (name, value) in props.iter() {
            if !is_identifier(name) {
                continue;
            }
            let attr = match value {
                Value::Undefined => continue,
                Value::Element(_) => format!("{name}={{<Text>{name}</Text>}}"),
                Value::Str(s) if is_safe_string(s) => format!("{name}=\"{s}\""),
                Value::Bool(true) => name.to_string(),
                other => {
                    let mut json = String::new();
                    to_json(other, &mut json);
                    format!("{name}={{{json}}}")
                }
            };
            attrs.push(attr);
        }
    }
    if attrs.is_empty() { format!("<{} />", component.name) } else { format!("<{} {} />", component.name, attrs.join(" ")) }
}

/// Nome do deck inicial que um DS pode trazer na própria raiz.
pub const STARTER_FILE: &str = "starter.tsx";

/// O texto do `starter.tsx` de um DS: do disco, ou de dentro do binário quando o DS é embutido.
fn starter_template(entry: &Path) -> Option<String> {
    let own = entry.parent()?;
    let read = |dir: &Path| {
        let file = dir.join(STARTER_FILE);
        if crate::js::is_embedded(&file) { crate::js::embedded_text(&file).map(str::to_string) } else { std::fs::read_to_string(file).ok() }
    };
    [Some(own), own.parent()].into_iter().flatten().find_map(read)
}

/// O deck inicial do próprio DS: `starter.tsx` na pasta da entrada ou na de cima (a raiz do pacote), com
/// `{{ds}}` trocado pelo especificador de import. Um DS com layouts de slide sabe começar um deck melhor do
/// que um catálogo em `<Slide>` cru, e o agente parte de um exemplo que segue as regras do DS.
fn starter_of(ds: &DsInfo) -> Option<String> {
    let template = starter_template(&ds.entry)?;
    // `{{ds-dir}}`: a pasta da entrada do DS (para chegar a assets/ ao lado dela sem `{{ds}}/..`).
    let dir = ds.import_from.rsplit_once('/').map_or(ds.import_from.as_str(), |(d, _)| d);
    Some(template.replace("{{ds-dir}}", dir).replace("{{ds}}", &ds.import_from))
}

/// Deck inicial com o DS: o `starter.tsx` dele, se houver; senão um slide por componente com caso de catálogo.
pub fn deck_content(ds: &DsInfo) -> String {
    if let Some(starter) = starter_of(ds) {
        return starter;
    }
    catalog_deck(ds)
}

/// Deck de catálogo (ds-scaffold.ts dsDeckContent): um slide por componente com caso de catálogo.
fn catalog_deck(ds: &DsInfo) -> String {
    let mut slide_props = vec!["padding={40}".to_string(), "gap={16}".to_string()];
    if let Some(bg) = &ds.background {
        slide_props.push(format!("backgroundColor=\"{bg}\""));
    }
    if let Some(ink) = &ds.ink {
        slide_props.push(format!("color=\"{ink}\""));
    }
    let slide_props = slide_props.join(" ");
    let shown: Vec<&DsComponent> = ds.components.iter().filter(|c| c.props.is_some()).collect();
    let names: Vec<&str> = shown.iter().map(|c| c.name.as_str()).collect();
    let slides: Vec<String> = if shown.is_empty() {
        vec![format!("    <Slide {slide_props}>\n      <Text fontSize={{24}}>Nenhum componente do {} tem caso de catálogo.</Text>\n    </Slide>", ds.name)]
    } else {
        shown
            .iter()
            .map(|c| if c.slide { format!("    {}", usage_of(c)) } else { format!("    <Slide {slide_props}>\n      <Text fontSize={{24}} fontWeight=\"bold\">{}</Text>\n      {}\n    </Slide>", c.name, usage_of(c)) })
            .collect()
    };
    let mut out = vec![
        format!("// Deck criado por `pptsx-rs init --ds`: um slide por componente do {}, com as props do catálogo.", ds.name),
        format!("//   {}", build_command(&ds.sizes)),
        "//   pptsx-rs lint deck.tsx   (regras do núcleo + as do DS registrado no pptsx.config.ts)".to_string(),
        "import { Deck, Slide, Text, defineDeck } from 'pptsx';".to_string(),
    ];
    if !names.is_empty() {
        out.push(format!("import {{ {} }} from '{}';", names.join(", "), ds.import_from));
    }
    out.push(String::new());
    out.push("export default defineDeck(() => (".into());
    out.push("  <Deck>".into());
    out.push(slides.join("\n\n"));
    out.push("  </Deck>".into());
    out.push("));".into());
    out.push(String::new());
    out.join("\n")
}

/// O comando de build que um `init` sugere: com os tamanhos do DS, sem `--size` (a config herda os dele);
/// sem DS ou sem `sizes`, os dois formatos de sempre.
pub fn build_command(ds_sizes: &[String]) -> String {
    if ds_sizes.is_empty() {
        return "pptsx-rs build deck.tsx --size 16x9,4x3".into();
    }
    format!("pptsx-rs build deck.tsx   (sem --size: os tamanhos do DS, {})", ds_sizes.join(","))
}

/// `pptsx.config.ts` que registra o DS (regras no lint, tema no arquivo).
pub fn config_content(ds: &DsInfo) -> String {
    let import_line = if ds.named { format!("import {{ ds }} from '{}';", ds.import_from) } else { format!("import ds from '{}';", ds.import_from) };
    let theme = if ds.has_theme { ", theme: ds.theme" } else { "" };
    format!(
        "import {{ defineConfig }} from 'pptsx';\n{import_line}\n\n// O {} no lint (regras) e no arquivo (tema). Outras opções: sizes, lang, fonts, textSafety, lineBreaks, embedFonts.\nexport default defineConfig({{ ds: [ds]{theme} }});\n",
        ds.name
    )
}

/// Onde o agente acha o DS, dito no `references/ds.md`: o especificador do import e como registrar.
pub struct DsLocation {
    /// O que vai no `from '…'` do deck (um pacote, um caminho, ou um caminho a completar).
    pub import_from: String,
    /// Frase sobre o `pptsx.config.ts` (onde está pronto, ou quem o cria).
    pub config_hint: String,
}

fn schema_of_component<'a>(ds: &'a DsInfo, name: &str) -> Option<&'a Value> {
    ds.schema.as_ref().and_then(|schema| get(schema, name))
}

fn prop_names(schema: &Value) -> Vec<String> {
    match get(schema, "properties") {
        Some(Value::Object(p)) => p.keys().map(|k| k.to_string()).collect(),
        _ => Vec::new(),
    }
}

fn required_names(schema: &Value) -> Vec<String> {
    match get(schema, "required") {
        Some(Value::Array(a)) => a.borrow().iter().map(Value::to_js_string).collect(),
        _ => Vec::new(),
    }
}

/// A assinatura numa linha: obrigatórias primeiro, opcionais com `?`, e os filhos quando há `children`.
pub fn signature_of(name: &str, schema: &Value) -> String {
    let required = required_names(schema);
    let names = prop_names(schema);
    let attrs = |wanted: bool| names.iter().filter(|n| n.as_str() != "children" && required.contains(n) == wanted).map(|n| if wanted { n.clone() } else { format!("{n}?") }).collect::<Vec<_>>();
    let all: Vec<String> = attrs(true).into_iter().chain(attrs(false)).collect();
    let open = if all.is_empty() { format!("<{name}") } else { format!("<{name} {}", all.join(" ")) };
    if names.iter().any(|n| n == "children") { format!("{open}>…</{name}>") } else { format!("{open} />") }
}

/// O que as props herdam e o binário não abriu (`x-extends` do schema lido dos tipos).
fn extends_line(schema: &Value) -> Option<String> {
    let Some(Value::Array(list)) = get(schema, "x-extends") else { return None };
    let names: Vec<String> = list.borrow().iter().map(|v| format!("`{}`", v.to_js_string())).collect();
    (!names.is_empty()).then(|| format!("Aceita também as props de {}.", names.join(", ")))
}

fn component_section(ds: &DsInfo, c: &DsComponent, props_table: &impl Fn(&Value) -> String) -> Vec<String> {
    let mut out = vec![format!("### {}", c.display_name.as_deref().unwrap_or(&c.name)), String::new()];
    if let Some(g) = &c.guide {
        out.push(g.trim().to_string());
        out.push(String::new());
    }
    let schema = schema_of_component(ds, &c.name);
    if let Some(schema) = schema {
        out.push(format!("Assinatura: `{}`", signature_of(&c.name, schema)));
        out.push(String::new());
    }
    if c.props.is_some() {
        out.push("```tsx".into());
        out.push(usage_of(c));
        out.push("```".into());
        out.push(String::new());
    }
    let Some(schema) = schema else { return out };
    if !prop_names(schema).is_empty() {
        out.push(props_table(schema).trim_end().to_string());
        out.push(String::new());
    }
    if let Some(line) = extends_line(schema) {
        out.push(line);
        out.push(String::new());
    }
    out
}

/// O que um agente precisa saber antes do primeiro slide com o DS: como o deck nasce, os tamanhos, as fontes,
/// quais componentes são slides inteiros e o índice dos componentes (o detalhe de cada um vem depois).
pub fn getting_started(ds: &DsInfo) -> Vec<String> {
    let mut out = vec!["## Como começar".to_string(), String::new()];
    if ds.embedded {
        out.push(format!("- O `{0}` vem dentro do binário: `import … from '{0}'` funciona em qualquer pasta, sem config e sem instalar nada. `pptsx-rs init <pasta>` cria um `deck.tsx` que já o usa.", ds.name));
    }
    let start = if ds.has_starter { "a partir do deck inicial do DS (`starter.tsx`), que segue as regras dele" } else { "com um slide por componente (o catálogo): troque pelo seu conteúdo" };
    if !ds.embedded {
        out.push(format!("- `pptsx-rs init <pasta> --ds <entrada do DS>` cria o `pptsx.config.ts` que registra o DS e o `deck.tsx` {start}."));
    }
    if !ds.sizes.is_empty() {
        let sizes: Vec<String> = ds.sizes.iter().map(|s| format!("`{s}`")).collect();
        out.push(format!("- Tamanhos do DS: {}. Sem `--size`, `check` e `build` usam estes; entregue nesses formatos (`wide` e `16x9` têm a mesma proporção em escalas diferentes, e um DS desenhado num estoura no outro).", sizes.join(", ")));
    }
    if !ds.fonts.is_empty() {
        out.push(format!("- Fontes que o DS registra (o deck herda, não precisa repetir na config): {}.", ds.fonts.join(", ")));
    }
    let slides: Vec<String> = ds.components.iter().filter(|c| c.slide).map(|c| format!("`{}`", c.name)).collect();
    if !slides.is_empty() {
        out.push(format!("- Slides inteiros (vão direto no `<Deck>`, nunca dentro de outro `<Slide>`): {}. Os demais componentes vão dentro de um `<Slide>` ou de um desses.", slides.join(", ")));
    }
    if !ds.extra_exports.is_empty() {
        let names: Vec<String> = ds.extra_exports.iter().map(|n| format!("`{n}`")).collect();
        out.push(format!("- O módulo também exporta {}: importe do mesmo lugar (ex.: os tokens para cor e tamanho fora dos componentes{}).", names.join(", "), if ds.rules.is_empty() { "" } else { "; o lint cobra as cores fora deles" }));
    }
    out.push(String::new());
    if ds.components.is_empty() {
        return out;
    }
    out.push("| componente | é | para quê |".into());
    out.push("|---|---|---|".into());
    for c in &ds.components {
        let what = if c.slide { "slide inteiro" } else { "bloco" };
        let purpose = c.guide.as_deref().map(crate::skill::first_line_sentence).unwrap_or_default();
        out.push(format!("| `{}` | {what} | {} |", c.name, purpose.replace('|', "\\|")));
    }
    out.push(String::new());
    out
}

/// `references/ds.md` da skill: import, cada componente com assinatura, exemplo e props (dos tipos do
/// DS, mesmo sem catálogo), as regras e o guia. `props_table` desenha a tabela de um componente.
pub fn markdown(ds: &DsInfo, location: &DsLocation, props_table: impl Fn(&Value) -> String) -> String {
    let mut out = vec![format!("# {} {}", ds.name, ds.version), String::new()];
    let first: Vec<&str> = ds.components.iter().take(3).map(|c| c.name.as_str()).collect();
    let import = format!("Importe de `{0}` (`import {{ {1} }} from '{0}';`)", location.import_from, first.join(", "));
    out.push(if ds.embedded { format!("{import}. Não precisa de `pptsx.config.ts`.") } else { format!("{import} e registre o DS no `pptsx.config.ts` da pasta do deck ({}).", location.config_hint) });
    out.push(String::new());
    out.extend(getting_started(ds));
    out.push("## Componentes".into());
    out.push(String::new());
    out.push("`*` = prop obrigatória. O tipo é o do TypeScript do DS; a nota traz a descrição, o padrão e exemplos do catálogo.".into());
    out.push(String::new());
    for c in &ds.components {
        out.extend(component_section(ds, c, &props_table));
    }
    if !ds.rules.is_empty() {
        out.push("## Regras de lint".into());
        out.push(String::new());
        out.push("O `lint` e o `build` apontam estas regras do DS, com o caminho do nó:".into());
        out.push(String::new());
        out.extend(ds.rules.iter().map(|(id, sev, description)| match description {
            Some(d) => format!("- `{id}` ({sev}): {d}."),
            None => format!("- `{id}` ({sev})"),
        }));
        out.push(String::new());
    }
    if let Some(guide) = &ds.guide {
        out.push("## Guia do design system".into());
        out.push(String::new());
        let body = guide.strip_prefix('#').map_or(guide.as_str(), |rest| rest.split_once('\n').map_or("", |(_, b)| b));
        out.push(body.trim().to_string());
        out.push(String::new());
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_import_resolves_parent_segments_of_a_folder_that_does_not_exist_yet() {
        let base = std::env::temp_dir().join(format!("pptsx-rel-{}", std::process::id()));
        std::fs::create_dir_all(base.join("a/b")).unwrap();
        std::fs::create_dir_all(base.join("ds/src")).unwrap();
        std::fs::write(base.join("ds/src/index.ts"), "").unwrap();
        // A pasta do deck ainda não existe e chega com `..`, como em `init ../../out/novo` rodado de a/b.
        let deck_dir = base.join("a/b/../../out/novo");
        assert_eq!(relative_import(&deck_dir, &base.join("ds/src/index.ts")), "../../ds/src/index.ts");
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// As listas do `guard` do `@pptsx/ds` (o que cada componente aceita em tempo de execução) são as props
    /// das interfaces: uma prop nova só no tipo seria recusada como desconhecida.
    #[test]
    fn the_builtin_ds_guards_the_same_props_its_types_declare() {
        let cwd = std::env::temp_dir();
        let ds = load(crate::js::DS, &cwd, &cwd).expect("o DS do binário carrega");
        assert!(ds.embedded && ds.has_starter);
        let re = regex::Regex::new(r"guard<\w+>\('(\w+)', \[([^\]]*)\], \[([^\]]*)\]").expect("regex fixa");
        let names = |list: &str| -> Vec<String> { list.split(',').map(|n| n.trim().trim_matches('\'').to_string()).filter(|n| !n.is_empty()).collect() };
        let mut guarded = 0;
        for (_, source) in crate::js::DS_FILES {
            for cap in re.captures_iter(source) {
                let schema = schema_of_component(&ds, &cap[1]).unwrap_or_else(|| panic!("{} sem schema", &cap[1]));
                let (mut required, mut all) = (names(&cap[2]), [names(&cap[2]), names(&cap[3])].concat());
                let (mut typed_required, mut typed_all) = (required_names(schema), prop_names(schema));
                for list in [&mut required, &mut all, &mut typed_required, &mut typed_all] {
                    list.sort();
                }
                assert_eq!(required, typed_required, "obrigatórias de {}", &cap[1]);
                assert_eq!(all, typed_all, "props de {}", &cap[1]);
                guarded += 1;
            }
        }
        assert_eq!(guarded, 11, "todo componente com props próprias passa pelo guard");
    }

    #[test]
    fn the_builtin_ds_starter_imports_it_by_name() {
        let cwd = std::env::temp_dir();
        let ds = load(crate::js::DS, &cwd, &cwd).expect("o DS do binário carrega");
        let deck = deck_content(&ds);
        assert!(deck.contains("from '@pptsx/ds';") && !deck.contains("{{ds}}"), "{deck}");
    }

    #[test]
    fn signature_lists_required_first_and_marks_optional() {
        let schema = crate::js::parse_json(r#"{ "properties": { "kicker": {}, "title": {}, "children": {} }, "required": ["title"] }"#).expect("json");
        assert_eq!(signature_of("Content", &schema), "<Content title kicker?>…</Content>");
        let empty = crate::js::parse_json(r#"{ "properties": {}, "required": [] }"#).expect("json");
        assert_eq!(signature_of("Divider", &empty), "<Divider />");
    }
}
