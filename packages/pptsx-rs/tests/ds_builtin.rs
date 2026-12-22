//! O design system do binário (`@pptsx/ds`), de ponta a ponta: um deck solto numa pasta vazia o importa, a
//! marca entra por `brand()`, o `init` parte dele e um erro de uso diz o conserto.

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

const ALL_COMPONENTS: &str = include_str!("ds/all-components.tsx");
const DEFAULT_IMPORT: &str = "import { Deck, Cover, Section, Content, Closing, Bullets, Stats, BigNumber, Columns, Steps, Quote, Split, Graph, DataTable, defineDeck } from '@pptsx/ds';";
/// Cada componente no limite que o guia do DS promete ("Quanto cabe"), com `lead` e `source`, blocos dentro de
/// `Split` e componentes com `key` saídos de um `map`.
const LIMITS: &str = include_str!("ds/limits.tsx");
const SIZES: &str = "16x9,4x3,wide";

struct Project(PathBuf);

impl Project {
    fn new(name: &str, files: &[(&str, &str)]) -> Project {
        let dir = std::env::temp_dir().join(format!("pptsx-rs-ds-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("pasta");
        for (file, text) in files {
            fs::write(dir.join(file), text).expect("arquivo");
        }
        Project(dir)
    }

    /// Roda o binário nesta pasta: (sucesso, stdout, stdout + stderr).
    fn run(&self, args: &[&str]) -> (bool, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_pptsx-rs")).args(args).current_dir(&self.0).output().expect("rodar o binário");
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
        (out.status.success(), stdout, all)
    }

    fn check(&self, deck: &str) -> Vec<Value> {
        let (_, stdout, all) = self.run(&["check", deck, "--json", "--size", SIZES]);
        serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("check --json não deu lista ({e}):\n{all}"))
    }

    fn part(&self, pptx: &str, name: &str) -> String {
        let mut text = String::new();
        zip::ZipArchive::new(fs::File::open(self.0.join(pptx)).expect("pptx")).expect("zip").by_name(name).expect("parte").read_to_string(&mut text).expect("xml");
        text
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// O import padrão trocado pelos mesmos componentes vindos de `brand(<input>)`.
fn branded_import(input: &str) -> String {
    let names = DEFAULT_IMPORT.trim_start_matches("import { ").split(", defineDeck").next().expect("nomes");
    format!("import {{ brand, defineDeck }} from '@pptsx/ds';\nconst {{ {names} }} = brand({input});")
}

/// O deck com todos os componentes, com os componentes vindos de `brand(<input>)`.
fn branded(input: &str) -> String {
    assert!(ALL_COMPONENTS.starts_with(DEFAULT_IMPORT), "a 1ª linha do deck de teste é o import padrão");
    ALL_COMPONENTS.replacen(DEFAULT_IMPORT, &branded_import(input), 1)
}

/// A altura (pt) do frame do `Graph` na saída do `check --debug` (`… > Graph [x, y, largura × altura]`).
fn chart_height(debug: &str) -> Option<f64> {
    let line = debug.lines().find(|l| l.contains("> Graph ["))?;
    line.rsplit_once("× ")?.1.trim_end_matches(']').trim().parse().ok()
}

#[test]
fn every_component_fits_in_every_size_light_dark_and_with_a_brand() {
    let dark = branded("{ accent: '#E30613', mode: 'dark', org: 'Aurora Logística' }");
    // Amarelo sobre branco: o destaque como texto cai para a tinta, e o contraste não reclama.
    let yellow = branded("{ accent: '#FFD400', org: 'Aurora Logística' }");
    let p = Project::new("all", &[("deck.tsx", ALL_COMPONENTS), ("dark.tsx", &dark), ("yellow.tsx", &yellow)]);
    for deck in ["deck.tsx", "dark.tsx", "yellow.tsx"] {
        let diags = p.check(deck);
        assert!(diags.is_empty(), "{deck} em {SIZES} sem diagnóstico algum: {diags:#?}");
        let (_, stdout, all) = p.run(&["lint", deck, "--json"]);
        let lint: Value = serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("lint --json ({e}):\n{all}"));
        assert_eq!(lint["findings"].as_array().map(Vec::len), Some(0), "{deck}: {lint:#}");
    }
}

#[test]
fn the_documented_limits_fit_without_error_or_warning() {
    let dark = LIMITS.replacen(DEFAULT_IMPORT, &branded_import("{ mode: 'dark', org: 'Aurora Logística' }"), 1);
    assert_ne!(dark, LIMITS);
    let p = Project::new("limits", &[("light.tsx", LIMITS), ("dark.tsx", &dark)]);
    for deck in ["light.tsx", "dark.tsx"] {
        let worse: Vec<Value> = p.check(deck).into_iter().filter(|d| d["severity"] != "info").collect();
        assert!(worse.is_empty(), "{deck} em {SIZES}: no limite o texto pode encolher (info), mas não estourar: {worse:#?}");
    }
}

/// Um gráfico no bloco de cima de um `Split` empilhado (4:3) não tem linha que lhe dê altura: sem a altura
/// mínima própria ele virava uma tira, sem diagnóstico algum.
#[test]
fn a_graph_keeps_its_height_when_the_split_stacks() {
    let deck = r#"import { Bullets, Content, Deck, Graph, Split, defineDeck } from '@pptsx/ds';
export default defineDeck(() => (<Deck><Content title="Receita"><Split left={<Graph kind="line" data={{ categories: ['T1', 'T2'], series: [{ name: 'Receita', values: [1, 2] }] }} />} right={<Bullets items={['a', 'b']} />} /></Content></Deck>));
"#;
    let p = Project::new("graph", &[("deck.tsx", deck)]);
    let (ok, stdout, all) = p.run(&["check", "deck.tsx", "--size", "4x3", "--debug"]);
    assert!(ok, "{all}");
    let height = chart_height(&stdout).unwrap_or_else(|| panic!("o frame do Chart no --debug:\n{stdout}"));
    // 120 pt é o mínimo do `chart-cramped` do lint.
    assert!(height >= 120.0, "o gráfico ficou com {height} pt de altura:\n{stdout}");
}

#[test]
fn the_mcp_serves_the_builtin_ds_guide_without_a_ds_flag() {
    use std::io::Write;
    let p = Project::new("mcp", &[]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_pptsx-rs")).arg("mcp").current_dir(&p.0).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().expect("mcp");
    let call = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"guide","arguments":{"source":"@pptsx/ds","section":"Marca"}}}"#;
    writeln!(child.stdin.take().expect("stdin"), "{call}").expect("escrever");
    let out = child.wait_with_output().expect("saída");
    let reply = String::from_utf8_lossy(&out.stdout);
    assert!(reply.contains(r#""isError":false"#) && reply.contains("brand("), "{reply}");
}

#[test]
fn the_brand_goes_to_the_file_theme_without_a_config() {
    let p = Project::new("theme", &[("deck.tsx", &branded("{ accent: '#E30613', mode: 'dark', org: 'Aurora' }"))]);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--out", "dist", "--preview", "none"]);
    assert!(ok, "{all}");
    let theme = p.part("dist/deck.16x9.pptx", "ppt/theme/theme1.xml");
    assert!(theme.contains("<a:accent1><a:srgbClr val=\"E30613\"/>"), "{theme}");
    assert!(theme.contains("<a:lt1><a:srgbClr val=\"16181C\"/>"), "o fundo do modo escuro é o light1 do tema: {theme}");
    // "Fundo escuro" vale no deck todo: a seção (slide 2) não inverte para claro no modo escuro.
    let section = p.part("dist/deck.16x9.pptx", "ppt/slides/slide2.xml");
    assert!(section.contains("0B0C0E") && !section.contains("F3F4F6\"/></a:solidFill></p:bgPr>"), "{section}");
    assert!(section.contains(">Aurora<"), "a seção mostra o nome da organização: {section}");
}

#[test]
fn init_starts_from_the_builtin_ds_and_no_ds_keeps_the_primitives() {
    let p = Project::new("init", &[]);
    let (ok, _, all) = p.run(&["init", "novo"]);
    assert!(ok, "{all}");
    let deck = fs::read_to_string(p.0.join("novo/deck.tsx")).expect("deck");
    assert!(deck.contains("from '@pptsx/ds';"), "{deck}");
    assert!(p.0.join("novo/.pptsx/types/@pptsx/ds/index.tsx").is_file(), "os tipos do DS vão para o editor");
    assert!(p.check("novo/deck.tsx").is_empty(), "o deck inicial não tem diagnóstico");
    let (ok, _, all) = p.run(&["init", "cru", "--no-ds"]);
    assert!(ok, "{all}");
    let deck = fs::read_to_string(p.0.join("cru/deck.tsx")).expect("deck");
    assert!(deck.contains("from 'pptsx';") && !deck.contains("@pptsx/ds"), "{deck}");
}

#[test]
fn a_wrong_prop_is_an_error_that_names_the_component_and_the_fix() {
    let deck = |body: &str| format!("import {{ Bullets, Content, Deck, Stats, defineDeck }} from '@pptsx/ds';\nexport default defineDeck(() => (<Deck>{body}</Deck>));\n");
    let cases = [
        ("typo.tsx", deck("<Content titel=\"Receita\" />"), "<Content>: a prop `titel` não existe. Você quis dizer `title`?"),
        ("missing.tsx", deck("<Content title=\"Receita\"><Stats /></Content>"), "<Stats>: falta a prop `items`."),
        ("many.tsx", deck("<Content title=\"Receita\"><Bullets items={['a', 'b', 'c', 'd', 'e', 'f', 'g']} /></Content>"), "<Bullets>: `items` tem 7 itens e o componente desenha de 1 a 6."),
        ("color.tsx", "import { brand, defineDeck } from '@pptsx/ds';\nconst { Deck, Cover } = brand({ accent: 'vermelho' });\nexport default defineDeck(() => (<Deck><Cover title=\"x\" /></Deck>));\n".to_string(), "\"vermelho\" não é uma cor"),
    ];
    let files: Vec<(&str, &str)> = cases.iter().map(|(file, text, _)| (*file, text.as_str())).collect();
    let p = Project::new("props", &files);
    for (file, _, expected) in &cases {
        let diags = p.check(file);
        let first = diags.first().unwrap_or_else(|| panic!("{file} sem diagnóstico"));
        assert_eq!(first["code"], "deck-error", "{first:#}");
        assert!(first["message"].as_str().is_some_and(|m| m.contains(expected)), "{file}: {first:#}");
    }
}

#[test]
fn the_complete_examples_of_the_ds_guide_build_clean() {
    let p = Project::new("guide", &[]);
    let (ok, stdout, all) = p.run(&["skill", "--out", "skill", "--no-bin"]);
    assert!(ok, "{all}{stdout}");
    let reference = fs::read_to_string(p.0.join("skill/references/ds.md")).expect("references/ds.md");
    let decks: Vec<&str> = reference.split("```tsx\n").skip(1).filter_map(|rest| rest.split("```").next()).filter(|code| code.contains("export default defineDeck")).collect();
    assert!(!decks.is_empty(), "o guia do DS tem um deck completo");
    for (i, code) in decks.iter().enumerate() {
        let file = format!("guide-{i}.tsx");
        fs::write(p.0.join(&file), code).expect("deck do guia");
        assert!(p.check(&file).is_empty(), "exemplo {i} do guia:\n{code}");
    }
}
