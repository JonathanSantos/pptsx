//! O que o motor diz tem de ser o que aconteceu: saída que não gravou é erro, o MCP não devolve relatório de outro
//! build, o `--watch` vê tudo o que o deck leu e o texto do deck sai como o JavaScript daria.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_pptsx-rs");

/// Uma pasta temporária com os arquivos dados; apagada no fim do teste.
struct Project(PathBuf);

impl Project {
    fn new(name: &str, files: &[(&str, &str)]) -> Project {
        let dir = std::env::temp_dir().join(format!("pptsx-rs-reliability-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("pasta");
        let project = Project(dir);
        files.iter().for_each(|(file, text)| project.write(file, text));
        project
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().expect("pai")).expect("pasta");
        fs::write(path, text).expect("arquivo");
    }

    /// (código 0, stdout + stderr)
    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = Command::new(BIN).args(args).current_dir(&self.0).output().expect("rodar o binário");
        (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    }

    /// Chama uma ferramenta do MCP: (isError, o texto da primeira parte, a imagem em base64 da última).
    fn call(&self, tool: &str, arguments: Value) -> (bool, String, Option<String>) {
        let mut child = Command::new(BIN).arg("mcp").current_dir(&self.0).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("mcp");
        let message = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": arguments } });
        writeln!(child.stdin.take().expect("stdin"), "{message}").expect("escrever");
        let reply: Value = serde_json::from_slice(&child.wait_with_output().expect("saída").stdout).expect("resposta JSON");
        let result = &reply["result"];
        let parts = result["content"].as_array().expect("content");
        let image = parts.last().and_then(|p| p["data"].as_str()).map(str::to_string);
        (result["isError"] == true, parts[0]["text"].as_str().unwrap_or_default().to_string(), image)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn deck(before: &str, text: &str) -> String {
    format!("import {{ Box, Deck, Image, Slide, Text, defineDeck, readCsv }} from 'pptsx';\n{before}\nexport default defineDeck((ctx) => (<Deck><Slide>{text}</Slide></Deck>));\n")
}

/// O relatório (`files` e `diagnostics`) no fim do texto da ferramenta `build`.
fn report_of(text: &str) -> Value {
    let at = text.find("{\n  \"files\"").unwrap_or_else(|| panic!("sem relatório:\n{text}"));
    serde_json::from_str(&text[at..]).unwrap_or_else(|e| panic!("relatório inválido ({e}):\n{}", &text[at..]))
}

// ───────────── saídas que não gravam ─────────────

#[test]
fn an_output_that_cannot_be_written_fails_the_build_and_names_the_file() {
    // Uma pasta com o nome do arquivo impede a gravação nos três sistemas, até para root.
    for blocked in ["deck.16x9/slide-01.png", "deck.16x9.overview.png", "deck.diagnostics.json"] {
        let p = Project::new(&format!("blocked-{}", blocked.replace(['/', '.'], "-")), &[("deck.tsx", &deck("", "<Text>oi</Text>"))]);
        fs::create_dir_all(p.0.join("dist").join(blocked)).expect("pasta no lugar do arquivo");
        let (ok, all) = p.run(&["build", "deck.tsx"]);
        assert!(!ok, "{blocked}: o build tem de sair com 1\n{all}");
        assert!(all.contains("ao gravar") && all.contains(blocked.rsplit('/').next().expect("nome")), "{blocked}: a mensagem diz qual arquivo\n{all}");
        assert!(p.0.join("dist/deck.16x9.pptx").is_file(), "{blocked}: o .pptx sai do mesmo jeito");
    }
}

// ───────────── MCP ─────────────

#[test]
fn the_mcp_build_never_reports_a_previous_build() {
    let p = Project::new("stale", &[("deck.tsx", &deck("", "<Text>oi</Text>"))]);
    let (failed, text, _) = p.call("build", json!({ "deck": "deck.tsx" }));
    let report = report_of(&text);
    assert!(!failed && report["diagnostics"] == json!([]) && report["files"].as_array().is_some_and(|f| f.len() == 2), "{report:#}");
    // Um deck que não avalia: nada do build anterior, e o erro vem estruturado.
    p.write("deck.tsx", &deck("", "<Nada />"));
    let (failed, text, _) = p.call("build", json!({ "deck": "deck.tsx" }));
    let report = report_of(&text);
    assert!(failed && report["files"] == json!([]) && report["diagnostics"][0]["code"] == "deck-error", "{report:#}");
    // O relatório que não dá para gravar: os diagnósticos são os do deck de agora.
    p.write("deck.tsx", &deck("", "<Box width={900} height={20} flexShrink={0}><Text>x</Text></Box>"));
    fs::create_dir_all(p.0.join("dist/deck.diagnostics.json")).expect("pasta no lugar do arquivo");
    let (failed, text, _) = p.call("build", json!({ "deck": "deck.tsx" }));
    let report = report_of(&text);
    assert!(failed && report["diagnostics"].as_array().is_some_and(|d| d.iter().any(|d| d["severity"] == "error")), "{report:#}");
}

#[test]
fn the_mcp_report_is_json_with_a_decomposed_accent_in_the_path() {
    // Como o macOS costuma gravar "apresentação": letra e acento em caracteres separados.
    let folder = "apresentac\u{327}a\u{303}o";
    let p = Project::new("nfd", &[(&format!("{folder}/deck.tsx"), &deck("", "<Text>oi</Text>"))]);
    let (_, text, _) = p.call("build", json!({ "deck": format!("{folder}/deck.tsx") }));
    let files = report_of(&text)["files"].clone();
    assert!(files[0].as_str().is_some_and(|f| f.contains(folder)), "{files:#}");
}

#[test]
fn the_mcp_preview_takes_the_params_of_the_deck() {
    let p = Project::new("params", &[("deck.tsx", &deck("", "<Text fontSize={60}>{ctx.params.regiao ?? 'nenhuma'}</Text>"))]);
    let preview = |params: Value| p.call("preview", json!({ "deck": "deck.tsx", "size": "16x9", "slide": 1, "params": params })).2.expect("imagem");
    assert_ne!(preview(json!({ "regiao": "Sul" })), preview(json!({})), "o slide com a região é outro desenho");
}

// ───────────── --watch ─────────────

struct Watch {
    child: Child,
    builds: Receiver<()>,
}

impl Watch {
    /// Sobe o `build --watch` e espera o primeiro build terminar.
    fn start(p: &Project, extra: &[&str]) -> Watch {
        let mut child = Command::new(BIN).args(["build", "deck.tsx", "--preview", "none", "--watch"]).args(extra).current_dir(&p.0).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("watch");
        let lines = BufReader::new(child.stdout.take().expect("stdout")).lines();
        let (send, builds) = channel();
        std::thread::spawn(move || lines.map_while(Result::ok).filter(|l| l.contains("observando")).try_for_each(|_| send.send(())));
        let watch = Watch { child, builds };
        assert!(watch.builds.recv_timeout(Duration::from_secs(20)).is_ok(), "o primeiro build");
        watch
    }

    /// Muda o arquivo até um novo build terminar. Repete porque a observação começa logo depois do aviso.
    fn rebuilds_after(&self, change: impl Fn(usize)) -> bool {
        let started = Instant::now();
        (0..).take_while(|_| started.elapsed() < Duration::from_secs(10)).any(|i| {
            change(i);
            self.builds.recv_timeout(Duration::from_millis(700)).is_ok()
        })
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn watch_sees_a_module_with_each() {
    let p = Project::new("watch-each", &[("title.ts", "export const title = 'um';"), ("deck.tsx", &deck("import { title } from './title.ts';", "<Text>{title}</Text>"))]);
    let watch = Watch::start(&p, &["--each", "regiao=Sul,Norte"]);
    assert!(watch.rebuilds_after(|i| p.write("title.ts", &format!("export const title = 'dois {i}';"))));
}

#[test]
fn watch_sees_the_fix_of_a_broken_config() {
    let p = Project::new("watch-config", &[("pptsx.config.ts", "export default { sizes: ['16x9'"), ("deck.tsx", &deck("", "<Text>oi</Text>"))]);
    let watch = Watch::start(&p, &[]);
    assert!(watch.rebuilds_after(|i| p.write("pptsx.config.ts", &format!("export default {{ sizes: ['16x9'] }}; // {i}"))));
    assert!(p.0.join("dist/deck.16x9.pptx").is_file(), "com a config consertada, o build sai");
}

#[test]
fn watch_sees_the_data_the_deck_reads() {
    let p = Project::new("watch-data", &[("vendas.csv", "a,b\n1,2\n"), ("deck.tsx", &deck("const rows = readCsv('./vendas.csv');", "<Text>{String(rows.length)}</Text>"))]);
    let watch = Watch::start(&p, &[]);
    assert!(watch.rebuilds_after(|i| p.write("vendas.csv", &format!("a,b\n1,2\n3,{i}\n"))));
}

#[test]
fn watch_sees_the_images_of_the_deck() {
    let png = resvg_png("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\"/></svg>");
    let p = Project::new("watch-image", &[("deck.tsx", &deck("", "<Image src=\"./logo.png\" width={40} height={40} />"))]);
    fs::write(p.0.join("logo.png"), &png).expect("imagem");
    let watch = Watch::start(&p, &[]);
    assert!(watch.rebuilds_after(|_| fs::write(p.0.join("logo.png"), &png).expect("imagem")));
}

/// Um PNG de verdade, sem guardar um binário no repositório.
fn resvg_png(svg: &str) -> Vec<u8> {
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default()).expect("svg");
    let mut pixmap = resvg::tiny_skia::Pixmap::new(10, 10).expect("pixmap");
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    pixmap.encode_png().expect("png")
}

// ───────────── texto como no JavaScript ─────────────

/// O texto do único nó do deck que mostra `expression`.
fn shown(p: &Project, expression: &str) -> String {
    p.write("deck.tsx", &deck(&format!("const value = {expression};"), "<Text>{`[${value}]`}</Text>"));
    let (ok, all) = p.run(&["tree", "deck.tsx"]);
    assert!(ok, "{expression}\n{all}");
    all.split_once('[').and_then(|(_, rest)| rest.rsplit_once(']')).map(|(v, _)| v.to_string()).unwrap_or_else(|| panic!("{all}"))
}

#[test]
fn portuguese_text_sorts_and_normalizes_like_javascript() {
    let p = Project::new("text", &[]);
    assert_eq!(shown(&p, "['Zebra', 'Água', 'Bahia', 'Ceará'].sort((a, b) => a.localeCompare(b, 'pt-BR')).join(' ')"), "Água Bahia Ceará Zebra");
    assert_eq!(shown(&p, "['s10', 's2'].sort((a, b) => a.localeCompare(b, 'pt-BR', { numeric: true })).join(' ')"), "s2 s10");
    assert_eq!(shown(&p, r"'São João'.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/\s+/g, '-')"), "sao-joao");
    assert_eq!(shown(&p, r"'2026-12'.replace(/(?<ano>\d+)-(?<mes>\d+)/, '$<mes>/$<ano>')"), "12/2026");
    assert_eq!(shown(&p, r"'2026-12'.match(/(?<ano>\d+)-/).groups.ano"), "2026");
}

#[test]
fn an_unknown_collation_option_is_an_error_with_the_position() {
    let p = Project::new("collation", &[("deck.tsx", &deck("const order = 'a'.localeCompare('b', 'pt-BR', { ignorePunctuation: true });", "<Text>{String(order)}</Text>"))]);
    let (ok, all) = p.run(&["check", "deck.tsx"]);
    assert!(!ok && all.contains("ignorePunctuation") && all.contains("deck.tsx:2:"), "{all}");
}
