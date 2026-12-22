//! `pptsx.config.ts` (src/config.ts do pptsx): a da pasta do deck ou a mais próxima acima.
//! Avaliada pelo mesmo interpretador; daqui saem fontes, tamanhos, idioma, tema e título.

use std::path::{Path, PathBuf};

use crate::js::Value;
use crate::js::value::Obj;
use crate::text::FontFile;

pub const CONFIG_FILE: &str = "pptsx.config.ts";

#[derive(Clone, Default)]
pub struct Theme {
    pub name: Option<String>,
    /// (slot do tema, hex sem '#'), só os declarados.
    pub colors: Vec<(String, String)>,
    pub heading: Option<String>,
    pub body: Option<String>,
}

#[derive(Clone, Default)]
pub struct Document {
    pub author: Option<String>,
    pub company: Option<String>,
    pub subject: Option<String>,
    /// Lista juntada com ", " (emit/document.ts keywordsOf).
    pub keywords: Option<String>,
}

#[derive(Default)]
pub struct Config {
    pub path: Option<PathBuf>,
    pub fonts: Vec<FontFile>,
    pub sizes: Vec<String>,
    pub lang: Option<String>,
    pub theme: Option<Theme>,
    pub title: Option<String>,
    /// `document` da config: autor, empresa, assunto e palavras-chave do arquivo.
    pub document: Document,
    /// DEFAULTS.textSafety (largura de quebra = disponível × isto).
    pub text_safety: Option<f32>,
    /// "forced" (padrão) ou "auto".
    pub line_breaks: Option<String>,
    /// M8: embute no .pptx as faces do autor que o deck usa (EOT); a flag --embed-fonts vence.
    pub embed_fonts: bool,
    /// `editable: true` (config ou DS): o time vai editar no PowerPoint. Liga `lineBreaks: 'auto'` e
    /// `embedFonts` onde a config e o DS não disseram nada.
    pub editable: bool,
    /// Onde o deck vai ser visto (`projetor`, `tela`, `celular`): a régua do `text-small` no lint.
    pub target: Option<String>,
    pub warnings: Vec<String>,
}

/// O `pptsx.config.ts` mais próximo do deck (a pasta dele ou uma acima), canônico.
pub fn find(deck: &Path) -> Option<PathBuf> {
    let mut dir = std::fs::canonicalize(deck).ok()?.parent()?.to_path_buf();
    loop {
        let candidate = dir.join(CONFIG_FILE);
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn get<'a>(o: &'a Obj, k: &str) -> Option<&'a Value> {
    o.get(k).filter(|v| !v.is_nullish())
}

fn string(o: &Obj, k: &str) -> Option<String> {
    get(o, k).map(Value::to_js_string)
}

/// Tema (M15): `{ name, colors: { accent1: '#…' }, fonts: { heading, body } }`.
pub fn theme_of(v: &Value) -> Option<Theme> {
    let Value::Object(o) = v else { return None };
    let mut theme = Theme { name: string(o, "name"), ..Theme::default() };
    if let Some(Value::Object(colors)) = get(o, "colors") {
        for (k, v) in colors.iter() {
            if let Some(c) = crate::css::parse_color(&v.to_js_string()) {
                theme.colors.push((k.to_string(), c.hex()));
            }
        }
    }
    if let Some(Value::Object(fonts)) = get(o, "fonts") {
        theme.heading = string(fonts, "heading");
        theme.body = string(fonts, "body");
    }
    Some(theme)
}

/// Cores de `theme.colors` que não são cor: ficam fora do tema, e quem escreveu precisa saber.
fn invalid_theme_colors(v: &Value) -> Vec<String> {
    let Value::Object(o) = v else { return Vec::new() };
    let Some(Value::Object(colors)) = get(o, "colors") else { return Vec::new() };
    colors
        .iter()
        .filter(|(_, c)| crate::css::parse_color(&c.to_js_string()).is_none())
        .map(|(k, c)| format!("theme.colors.{k}: \"{}\" não é uma cor; ficou fora do tema", c.to_js_string()))
        .collect()
}

pub fn load(deck: &Path, deps: &mut Vec<PathBuf>) -> Result<Config, String> {
    let Some(path) = find(deck) else { return Ok(Config::default()) };
    // Antes de avaliar: uma config com erro de sintaxe também é observada, e o conserto dela refaz o build.
    deps.push(path.clone());
    let value = crate::js::evaluate_default(&path, deps)?;
    let Value::Object(o) = value else {
        return Err(format!("{} precisa exportar default defineConfig({{ ... }})", path.display()));
    };
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut config = Config { path: Some(path.clone()), ..Config::default() };
    if let Some(Value::Array(sizes)) = get(&o, "sizes") {
        config.sizes = sizes_of(&sizes.borrow());
    }
    config.lang = string(&o, "lang");
    config.text_safety = match get(&o, "textSafety") {
        Some(Value::Num(n)) if *n > 0.0 && *n <= 1.0 => Some(*n as f32),
        _ => None,
    };
    config.line_breaks = string(&o, "lineBreaks");
    config.embed_fonts = matches!(get(&o, "embedFonts"), Some(Value::Bool(true)));
    config.theme = get(&o, "theme").and_then(theme_of);
    config.warnings.extend(get(&o, "theme").map(invalid_theme_colors).unwrap_or_default());
    if let Some(Value::Object(doc)) = get(&o, "document") {
        config.title = string(doc, "title");
        config.document = Document {
            author: string(doc, "author"),
            company: string(doc, "company"),
            subject: string(doc, "subject"),
            keywords: match get(doc, "keywords") {
                Some(Value::Array(list)) => Some(list.borrow().iter().map(Value::to_js_string).collect::<Vec<_>>().join(", ")),
                Some(other) => Some(other.to_js_string()),
                None => None,
            },
        };
    }
    let mut system: Option<Vec<SystemFace>> = None;
    if let Some(Value::Array(fonts)) = get(&o, "fonts") {
        let list: Vec<Value> = fonts.borrow().clone();
        add_fonts(&list, &dir, &mut config, &mut system);
    }
    // Um DS pode declarar as fontes e os tamanhos dele (`createDs({ fonts, sizes })`): o deck que o registra
    // os herda sem repetir na config. A config vence: face já registrada e `sizes` próprio ficam como estão.
    for ds in ds_manifests(&o) {
        if let Some(Value::Array(fonts)) = get(&ds, "fonts") {
            let list: Vec<Value> = fonts.borrow().clone();
            add_fonts(&list, &dir, &mut config, &mut system);
        }
        if config.sizes.is_empty()
            && let Some(Value::Array(sizes)) = get(&ds, "sizes")
        {
            config.sizes = sizes_of(&sizes.borrow());
        }
        // Um DS de marca que o time edita no PowerPoint pede `lineBreaks: 'auto'` e `embedFonts`.
        if config.line_breaks.is_none() {
            config.line_breaks = string(&ds, "lineBreaks");
        }
        if get(&o, "embedFonts").is_none() && matches!(get(&ds, "embedFonts"), Some(Value::Bool(true))) {
            config.embed_fonts = true;
        }
    }
    apply_editable(&o, &mut config);
    config.target = string(&o, "target").or_else(|| ds_manifests(&o).iter().find_map(|ds| string(ds, "target")));
    if let Some(t) = config.target.as_deref().filter(|t| crate::legibility::Target::parse(t).is_none()) {
        config.warnings.push(format!("target: \"{t}\" não é um destino conhecido (projetor, tela ou celular); o lint não confere o corpo"));
    }
    Ok(config)
}

/// `editable: true`: o texto reflui ao editar (sem uma quebra manual por linha medida) e a fonte da marca vai no
/// arquivo. Só preenche o que a config e o DS deixaram em aberto; `editable: false` na config desliga o do DS.
fn apply_editable(o: &Obj, config: &mut Config) {
    config.editable = match get(o, "editable") {
        Some(Value::Bool(b)) => *b,
        _ => ds_manifests(o).iter().any(|ds| matches!(get(ds, "editable"), Some(Value::Bool(true)))),
    };
    if !config.editable {
        return;
    }
    config.line_breaks.get_or_insert_with(|| "auto".into());
    let explicit = get(o, "embedFonts").is_some() || ds_manifests(o).iter().any(|ds| matches!(get(ds, "embedFonts"), Some(Value::Bool(false))));
    if !explicit {
        config.embed_fonts = true;
    }
}

/// Tamanhos da config ou de um DS: token (`"wide"`) ou `{ width, height }` em polegadas, que vira `"<L>x<A>in"`.
fn sizes_of(list: &[Value]) -> Vec<String> {
    list.iter()
        .map(|s| match s {
            Value::Object(wh) => format!("{}x{}in", wh.get("width").map(Value::to_js_string).unwrap_or_default(), wh.get("height").map(Value::to_js_string).unwrap_or_default()),
            other => other.to_js_string(),
        })
        .collect()
}

/// Os manifestos de `ds` na config (os objetos; o resto é ignorado aqui e cobrado pelo lint).
fn ds_manifests(o: &Obj) -> Vec<Obj> {
    match get(o, "ds") {
        Some(Value::Array(list)) => list.borrow().iter().filter_map(|d| match d {
            Value::Object(m) => Some((**m).clone()),
            _ => None,
        }).collect(),
        _ => Vec::new(),
    }
}

/// Registra as faces (`FontFace` da config ou de um DS). Face já registrada (família, peso, itálico) não entra
/// de novo: a primeira vence, e a config vem antes do DS. Sem `file`, procura nas pastas de fontes do sistema.
fn add_fonts(list: &[Value], dir: &Path, config: &mut Config, system: &mut Option<Vec<SystemFace>>) {
    for f in list {
        let Value::Object(face) = f else { continue };
        let family = string(face, "family").unwrap_or_default();
        let weight: u16 = match get(face, "weight") {
            Some(Value::Num(n)) => n.clamp(1.0, 1000.0) as u16,
            Some(Value::Str(s)) if &**s == "bold" => 700,
            Some(Value::Str(s)) => s.parse::<f64>().map_or(400, |n| n.clamp(1.0, 1000.0) as u16),
            _ => 400,
        };
        let italic = matches!(get(face, "italic"), Some(Value::Bool(true)));
        if config.fonts.iter().any(|r| r.family.eq_ignore_ascii_case(&family) && r.weight == weight && r.italic == italic) {
            continue;
        }
        let postscript = string(face, "postscriptName");
        let file = match string(face, "file") {
            Some(file) => {
                let p = PathBuf::from(&file);
                if p.is_absolute() { p } else { dir.join(p) }
            }
            None => {
                // M8: sem `file`, procura a face nas pastas de fontes do sistema.
                let list = system.get_or_insert_with(system_faces);
                match list.iter().filter(|s| s.family.eq_ignore_ascii_case(&family) && s.italic == italic).min_by_key(|s| s.weight.abs_diff(weight)) {
                    Some(found) => config.fonts.push(FontFile { family, weight, italic, path: found.path.clone(), postscript: Some(found.postscript.clone()) }),
                    None => config.warnings.push(format!("fonte \"{family}\" não encontrada no sistema")),
                }
                continue;
            }
        };
        config.fonts.push(FontFile { family, weight, italic, path: file, postscript });
    }
}

struct SystemFace {
    family: String,
    weight: u16,
    italic: bool,
    path: PathBuf,
    postscript: String,
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/System/Library/Fonts"), PathBuf::from("/Library/Fonts"), PathBuf::from("/usr/share/fonts"), PathBuf::from("/usr/local/share/fonts")];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(&home).join("Library/Fonts"));
        dirs.push(PathBuf::from(&home).join(".fonts"));
        dirs.push(PathBuf::from(&home).join(".local/share/fonts"));
    }
    if let Some(windir) = std::env::var_os("WINDIR") {
        dirs.push(PathBuf::from(windir).join("Fonts"));
    }
    dirs
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() && depth < 4 {
            walk(&p, out, depth + 1);
        } else if p.extension().and_then(|x| x.to_str()).is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc")) {
            out.push(p);
        }
    }
}

fn system_faces() -> Vec<SystemFace> {
    use rustybuzz::ttf_parser::{Face, fonts_in_collection, name_id};

    let mut files = Vec::new();
    for d in font_dirs() {
        walk(&d, &mut files, 0);
    }
    let mut out = Vec::new();
    for path in files {
        let Ok(data) = std::fs::read(&path) else { continue };
        for i in 0..fonts_in_collection(&data).unwrap_or(1) {
            let Ok(face) = Face::parse(&data, i) else { continue };
            let name = |id: u16| crate::text::font_name(&face, id);
            let Some(family) = name(name_id::TYPOGRAPHIC_FAMILY).or_else(|| name(name_id::FAMILY)) else { continue };
            out.push(SystemFace { family, weight: face.weight().to_number(), italic: face.is_italic(), path: path.clone(), postscript: name(name_id::POST_SCRIPT_NAME).unwrap_or_default() });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme_value(colors: &str) -> Value {
        crate::js::parse_json(&format!("{{ \"name\": \"t\", \"colors\": {colors} }}")).expect("JSON fixo")
    }

    #[test]
    fn theme_keeps_valid_colors_as_hex_and_drops_the_rest() {
        let theme = theme_of(&theme_value(r##"{ "accent1": "#112233", "accent2": "red", "accent3": "#aéaaa", "accent4": "azul" }"##)).expect("tema");
        assert_eq!(theme.colors, [("accent1".to_string(), "112233".to_string()), ("accent2".to_string(), "FF0000".to_string())]);
        assert_eq!(theme.name.as_deref(), Some("t"));
    }

    #[test]
    fn invalid_theme_colors_are_reported_by_key() {
        let warnings = invalid_theme_colors(&theme_value(r##"{ "accent1": "#112233", "accent3": "#aéaaa" }"##));
        assert_eq!(warnings, ["theme.colors.accent3: \"#aéaaa\" não é uma cor; ficou fora do tema"]);
        assert!(invalid_theme_colors(&Value::Undefined).is_empty());
    }

    fn obj(json: &str) -> Obj {
        match crate::js::parse_json(json).expect("JSON fixo") {
            Value::Object(o) => (*o).clone(),
            other => panic!("não é objeto: {}", other.type_of()),
        }
    }

    #[test]
    fn editable_turns_on_auto_breaks_and_embedded_fonts_where_nothing_was_said() {
        let mut c = Config::default();
        apply_editable(&obj(r#"{ "editable": true }"#), &mut c);
        assert!(c.editable && c.embed_fonts && c.line_breaks.as_deref() == Some("auto"));
        // O que a config disse vence.
        let mut c = Config { line_breaks: Some("forced".into()), ..Config::default() };
        apply_editable(&obj(r#"{ "editable": true, "embedFonts": false }"#), &mut c);
        assert!(c.editable && !c.embed_fonts && c.line_breaks.as_deref() == Some("forced"));
        // Vindo do DS; e `editable: false` na config desliga o do DS.
        let mut c = Config::default();
        apply_editable(&obj(r#"{ "ds": [{ "editable": true }] }"#), &mut c);
        assert!(c.editable && c.embed_fonts && c.line_breaks.as_deref() == Some("auto"));
        let mut c = Config::default();
        apply_editable(&obj(r#"{ "editable": false, "ds": [{ "editable": true }] }"#), &mut c);
        assert!(!c.editable && !c.embed_fonts && c.line_breaks.is_none());
    }
}
