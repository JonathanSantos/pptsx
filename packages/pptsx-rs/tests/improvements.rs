//! Os pontos de melhoria de 23/11, de ponta a ponta: cada teste escreve um deck (e o que ele precisa) numa pasta
//! temporária e roda o binário como um agente rodaria.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// Uma pasta temporária com os arquivos dados (caminho relativo, conteúdo); apagada no fim do teste.
struct Project(PathBuf);

impl Project {
    fn new(name: &str, files: &[(&str, &[u8])]) -> Project {
        let dir = std::env::temp_dir().join(format!("pptsx-rs-improvements-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (file, bytes) in files {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().expect("pai")).expect("pasta");
            fs::write(path, bytes).expect("arquivo");
        }
        Project(dir)
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }

    /// Roda o binário nesta pasta: (sucesso, stdout, stdout + stderr).
    fn run(&self, args: &[&str]) -> (bool, String, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_pptsx-rs")).args(args).current_dir(&self.0).output().expect("rodar o binário");
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        let all = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
        (out.status.success(), stdout, all)
    }

    fn check_json(&self, deck: &str, extra: &[&str]) -> (Vec<Value>, String) {
        let mut args = vec!["check", deck, "--json"];
        args.extend_from_slice(extra);
        let (_, stdout, all) = self.run(&args);
        let list = serde_json::from_str::<Vec<Value>>(&stdout).unwrap_or_else(|e| panic!("check --json não deu lista ({e}):\n{all}"));
        (list, all)
    }

    fn lint_json(&self, deck: &str) -> (Vec<Value>, String) {
        let (_, stdout, all) = self.run(&["lint", deck, "--json"]);
        let v: Value = serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("lint --json inválido ({e}):\n{all}"));
        (v["findings"].as_array().cloned().unwrap_or_default(), all)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Um deck com estes slides e os imports comuns.
fn deck(slides: &str) -> String {
    format!("import {{ Box, Chart, Deck, Image, Shape, Slide, Span, Text, defineDeck }} from 'pptsx';\nexport default defineDeck((ctx) => (<Deck>{slides}</Deck>));\n")
}

fn with_code<'a>(list: &'a [Value], code: &str) -> Vec<&'a Value> {
    list.iter().filter(|d| d["code"] == code).collect()
}

/// Um arquivo de dentro de um .pptx.
fn part(pptx: &Path, name: &str) -> String {
    use std::io::Read;
    let mut s = String::new();
    zip::ZipArchive::new(fs::File::open(pptx).expect("pptx")).expect("zip").by_name(name).unwrap_or_else(|_| panic!("{name} no pptx")).read_to_string(&mut s).expect("xml");
    s
}

fn part_names(pptx: &Path) -> Vec<String> {
    let mut archive = zip::ZipArchive::new(fs::File::open(pptx).expect("pptx")).expect("zip");
    (0..archive.len()).filter_map(|i| archive.by_index(i).ok().and_then(|f| f.name().ok().map(|n| n.to_string()))).collect()
}

fn brand_font() -> Vec<u8> {
    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/LiberationSans-Regular.ttf")).expect("fonte de teste")
}

// ───────────── D1: flex={0} num Text de linha ─────────────

/// `flex={0}` é base 0 sem crescer: o texto fica com 0 pt de largura. A mensagem apontava `flexGrow` e a área; agora
/// diz que a causa é o `flex` e como trocar.
#[test]
fn flex_zero_text_in_a_row_names_the_flex_as_the_cause() {
    let row = |flex: &str| deck(&format!(r##"<Slide padding={{40}}><Box flexDirection="row" gap={{16}}><Text {flex} fontSize={{20}}>Estratégia de marca para a Brisa</Text><Box flex={{1}} height={{40}} backgroundColor="#EEEEEE" /></Box></Slide>"##));
    let p = Project::new("flex-zero", &[("deck.tsx", row("flex={0}").as_bytes()), ("ok.tsx", row("flexGrow={0}").as_bytes())]);
    let (list, all) = p.check_json("deck.tsx", &[]);
    let flagged: Vec<&Value> = list.iter().filter(|d| d["data"]["cause"] == "flex-basis-0").collect();
    assert!(!flagged.is_empty(), "{all}");
    for d in &flagged {
        let m = d["message"].as_str().expect("mensagem");
        assert!(m.contains("flex={0}") && m.contains("flexGrow={0}"), "{m}");
    }
    // Numa coluna (ou com flexGrow={0}), nada.
    let (list, all) = p.check_json("ok.tsx", &[]);
    assert!(list.is_empty(), "{all}");
}

// ───────────── P1: contraste ─────────────

/// Texto claro num cartão branco passava por `check` e `lint` sem aviso. O fundo é o que pinta antes do texto e cobre
/// o centro dele: a caixa, uma forma absoluta atrás, o fundo do slide ou o `light1` do tema.
#[test]
fn low_contrast_text_is_a_warning_against_what_is_painted_behind_it() {
    let slides = r##"<Slide padding={40} backgroundColor="#16141A" gap={12}>
      <Box backgroundColor="#FFFFFF" padding={16}><Text color="#D9D2C3" fontSize={16}>Claro num cartão branco</Text></Box>
      <Text color="#F4F1EA" fontSize={16}>Claro no escuro</Text>
      <Text color="#3A3640" fontSize={16}>Escuro no escuro</Text>
      <Box padding={16}><Shape kind="rect" position="absolute" inset={0} backgroundColor="#FFFFFF" zIndex={-1} /><Text color="#111111">Escuro sobre forma branca</Text></Box>
      <Box backgroundColor="#FFFFFF" padding={16}><Text color="#949494" fontSize={24} fontWeight="bold">Cinza grande</Text></Box>
    </Slide>"##;
    let p = Project::new("contrast", &[("deck.tsx", deck(slides).as_bytes())]);
    let (list, all) = p.check_json("deck.tsx", &[]);
    let low = with_code(&list, "contrast-low");
    let paths: Vec<&str> = low.iter().map(|d| d["path"].as_str().unwrap_or("")).collect();
    assert_eq!(paths, ["Slide > Box[0] > Text", "Slide > Text[1]"], "{all}");
    assert_eq!(low[0]["severity"], "warning", "{all}");
    assert_eq!((low[0]["data"]["color"].as_str(), low[0]["data"]["background"].as_str()), (Some("#D9D2C3"), Some("#FFFFFF")), "{all}");
    assert_eq!(low[0]["data"]["required"], 4.5, "{all}");
}

/// Sem fundo próprio, o slide mostra o `bg1` do tema (`light1`); com imagem atrás não há uma cor para medir.
#[test]
fn contrast_uses_the_theme_background_and_skips_images() {
    let png = resvg::tiny_skia::Pixmap::new(40, 40).expect("pixmap").encode_png().expect("png");
    let slides = r##"<Slide padding={40} gap={12}><Text color="#FFFFFF">Branco no light1 escuro do tema</Text><Box padding={16}><Image src="./foto.png" position="absolute" inset={0} width="100%" height="100%" zIndex={-1} /><Text color="#FFFFFF">Branco sobre foto</Text></Box></Slide>"##;
    let config = "import { defineConfig } from 'pptsx';\nexport default defineConfig({ theme: { colors: { light1: '#101010', dark1: '#FFFFFF' } } });\n";
    let p = Project::new("contrast-theme", &[("deck.tsx", deck(slides).as_bytes()), ("pptsx.config.ts", config.as_bytes()), ("foto.png", &png)]);
    let (list, all) = p.check_json("deck.tsx", &[]);
    assert!(with_code(&list, "contrast-low").is_empty(), "o light1 do tema é escuro e a foto não tem cor única:\n{all}");
    let light = Project::new("contrast-theme-light", &[("deck.tsx", deck(slides).as_bytes()), ("foto.png", &png)]);
    let (list, all) = light.check_json("deck.tsx", &[]);
    assert_eq!(with_code(&list, "contrast-low").iter().map(|d| d["path"].as_str().unwrap_or("")).collect::<Vec<_>>(), ["Slide > Text"], "{all}");
}

// ───────────── D2 e F6: fonte embutida e o preset editável ─────────────

const BRAND_DECK: &str = "import { Deck, Slide, Text, defineDeck } from 'pptsx';\nexport default defineDeck(() => (<Deck><Slide padding={40}><Text fontFamily=\"Marca\">Uma linha que quebra em duas no meio do caminho por ser longa e ter muitas palavras seguidas</Text></Slide></Deck>));\n";

fn brand_config(extra: &str) -> String {
    format!("import {{ defineConfig }} from 'pptsx';\nexport default defineConfig({{ fonts: [{{ family: 'Marca', weight: 400, file: './Marca.ttf' }}]{extra} }});\n")
}

/// A fonte da marca sem `embedFonts`: o lint avisa (info) que ela não vai no arquivo; com `embedFonts`, não.
#[test]
fn brand_font_not_embedded_is_a_lint_info() {
    let font = brand_font();
    let off = Project::new("font-off", &[("deck.tsx", BRAND_DECK.as_bytes()), ("pptsx.config.ts", brand_config("").as_bytes()), ("Marca.ttf", &font)]);
    let (list, all) = off.lint_json("deck.tsx");
    let found = with_code(&list, "font-not-embedded");
    assert_eq!(found.len(), 1, "{all}");
    assert_eq!(found[0]["severity"], "info", "{all}");
    assert!(found[0]["message"].as_str().is_some_and(|m| m.contains("\"Marca\"") && m.contains("embedFonts")), "{all}");
    let on = Project::new("font-on", &[("deck.tsx", BRAND_DECK.as_bytes()), ("pptsx.config.ts", brand_config(", embedFonts: true").as_bytes()), ("Marca.ttf", &font)]);
    let (list, all) = on.lint_json("deck.tsx");
    assert!(with_code(&list, "font-not-embedded").is_empty(), "{all}");
}

/// `editable: true`: a fonte vai no arquivo e o texto sai sem uma quebra manual por linha medida.
#[test]
fn editable_preset_embeds_the_font_and_lets_text_reflow() {
    let font = brand_font();
    let fixed = Project::new("editable-off", &[("deck.tsx", BRAND_DECK.as_bytes()), ("pptsx.config.ts", brand_config("").as_bytes()), ("Marca.ttf", &font)]);
    let (ok, _, all) = fixed.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    let pptx = fixed.path("dist/deck.16x9.pptx");
    assert!(part(&pptx, "ppt/slides/slide1.xml").contains("<a:br"), "sem editable, a quebra medida é manual");
    let editable = Project::new("editable-on", &[("deck.tsx", BRAND_DECK.as_bytes()), ("pptsx.config.ts", brand_config(", editable: true").as_bytes()), ("Marca.ttf", &font)]);
    let (ok, _, all) = editable.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    let pptx = editable.path("dist/deck.16x9.pptx");
    assert!(!part(&pptx, "ppt/slides/slide1.xml").contains("<a:br"), "editable deixa o texto refluir");
    assert!(part_names(&pptx).iter().any(|n| n.starts_with("ppt/fonts/")), "editable embute a fonte da marca");
    let (list, all) = editable.lint_json("deck.tsx");
    assert!(with_code(&list, "font-not-embedded").is_empty(), "{all}");
}

// ───────────── F1: estilo no gráfico ─────────────

const STYLED_CHARTS: &str = r##"<Slide padding={40} display="flex" flexDirection="row" gap={24}>
  <Chart kind="line" flex={1} colors={['#16141A']} data={{ categories: ['jan', 'fev', 'mar', 'abr', 'mai', 'jun'], series: [{ name: 'Seguidores', values: [18, 24, 31, 39, 50, 61], lineWidth: 4, pointColors: [null, null, null, null, null, '#FF4D2E'], labelPoints: [0, -1] }] }} />
  <Chart kind="bar" flex={1} colors={['#D9D2C3']} data={{ categories: ['Q1', 'Q2', 'Q3', 'Q4'], series: [{ name: 'Receita', values: [12, 15, 14, 22], pointColors: [null, null, null, '#FF4D2E'], labelPoints: [-1] }] }} />
</Slide>"##;

/// O slide que mais vendia o pitch da Faísca não tinha como engrossar a linha, pintar um ponto nem rotular só o
/// começo e o fim. Agora: `lineWidth`, `pointColors` e `labelPoints` (negativo conta do fim), no XML nativo.
#[test]
fn chart_series_take_line_width_point_colors_and_chosen_labels() {
    let p = Project::new("chart-style", &[("deck.tsx", deck(STYLED_CHARTS).as_bytes())]);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    let pptx = p.path("dist/deck.16x9.pptx");
    let line = part(&pptx, "ppt/charts/chart1.xml");
    assert!(line.contains("<a:ln w=\"50800\" cap=\"rnd\">"), "4 pt = 50 800 EMU: {line}");
    // Marcador de 10 pt (2,5 × 4) só no último ponto, entre o marker da série e os rótulos (ordem do CT_LineSer).
    assert!(line.contains("<c:marker><c:symbol val=\"none\"/></c:marker><c:dPt><c:idx val=\"5\"/><c:marker><c:symbol val=\"circle\"/><c:size val=\"10\"/><c:spPr><a:solidFill><a:srgbClr val=\"FF4D2E\"/>"), "{line}");
    assert_eq!(line.matches("<c:dPt>").count(), 1, "{line}");
    // Rótulos só no 1º e no último; o resto escondido.
    assert!(line.contains("<c:dLbl><c:idx val=\"0\"/>") && line.contains("<c:dLbl><c:idx val=\"5\"/>"), "{line}");
    assert_eq!(line.matches("<c:dLbl>").count(), 2, "{line}");
    assert!(line.contains("<c:showVal val=\"0\"/>"), "{line}");
    let bar = part(&pptx, "ppt/charts/chart2.xml");
    assert!(bar.contains("<c:invertIfNegative val=\"0\"/><c:dPt><c:idx val=\"3\"/><c:invertIfNegative val=\"0\"/><c:bubble3D val=\"0\"/><c:spPr><a:solidFill><a:srgbClr val=\"FF4D2E\"/>"), "{bar}");
    assert!(bar.contains("<c:dLbl><c:idx val=\"3\"/>") && bar.matches("<c:dLbl>").count() == 1, "{bar}");
}

/// Sem as props novas, o gráfico sai como sempre: sem `dPt`, sem `dLbl` e com a linha de 2 pt.
#[test]
fn charts_without_the_new_props_keep_their_xml() {
    let plain = STYLED_CHARTS.replace(", lineWidth: 4, pointColors: [null, null, null, null, null, '#FF4D2E'], labelPoints: [0, -1]", "").replace(", pointColors: [null, null, null, '#FF4D2E'], labelPoints: [-1]", "");
    let p = Project::new("chart-plain", &[("deck.tsx", deck(&plain).as_bytes())]);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    let pptx = p.path("dist/deck.16x9.pptx");
    let line = part(&pptx, "ppt/charts/chart1.xml");
    assert!(line.contains("<a:ln w=\"25400\" cap=\"rnd\">") && !line.contains("<c:dPt>") && !line.contains("<c:dLbl>") && !line.contains("<c:dLbls>"), "{line}");
}

/// Cor inválida num ponto, índice que não é inteiro e espessura 0 são erro de prop, com o caminho.
#[test]
fn chart_style_props_are_validated_with_the_path() {
    for (bad, path) in [
        ("pointColors: ['#zzz']", "data.series[0].pointColors[0]"),
        ("labelPoints: [1.5]", "data.series[0].labelPoints[0]"),
        ("lineWidth: 0", "data.series[0].lineWidth"),
    ] {
        let slide = format!("<Slide padding={{40}}><Chart kind=\"line\" flex={{1}} data={{{{ categories: ['a', 'b'], series: [{{ name: 's', values: [1, 2], {bad} }}] }}}} /></Slide>");
        let p = Project::new("chart-bad", &[("deck.tsx", deck(&slide).as_bytes())]);
        let (ok, _, all) = p.run(&["check", "deck.tsx"]);
        assert!(!ok && all.contains(path), "{bad}: {all}");
    }
}

/// A prévia desenha o que o arquivo tem: o ponto e a barra em laranja.
#[test]
fn chart_style_shows_in_the_preview() {
    let p = Project::new("chart-preview", &[("deck.tsx", deck(STYLED_CHARTS).as_bytes())]);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9"]);
    assert!(ok, "{all}");
    let png = resvg::tiny_skia::Pixmap::decode_png(&fs::read(p.path("dist/deck.16x9/slide-01.png")).expect("png")).expect("png válido");
    let w = png.width() as usize;
    let orange = |cols: std::ops::Range<usize>| png.pixels().iter().enumerate().filter(|(i, px)| cols.contains(&(i % w)) && (px.red(), px.green(), px.blue()) == (0xFF, 0x4D, 0x2E)).count();
    assert!(orange(0..w / 2) > 20, "o marcador laranja do último ponto da linha");
    assert!(orange(w / 2..w) > 500, "a barra do Q4 em laranja");
}

// ───────────── F2: build --only ─────────────

const THREE_SLIDES: &str = "<Slide padding={40}><Text>Um</Text></Slide><Slide padding={40}><Text>Dois</Text></Slide><Slide padding={40}><Text>Três</Text></Slide>";

/// Olhar um slide sem rasterizar o deck: `--only` gera só esses PNGs (sem overview); o .pptx sai inteiro.
#[test]
fn only_renders_the_requested_slides_and_keeps_the_whole_file() {
    let p = Project::new("only", &[("deck.tsx", deck(THREE_SLIDES).as_bytes())]);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--only", "2,9"]);
    assert!(ok, "{all}");
    let pngs: Vec<String> = fs::read_dir(p.path("dist/deck.16x9")).expect("pasta dos PNGs").flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(pngs, ["slide-02.png"], "{all}");
    assert!(!p.path("dist/deck.16x9.overview.png").exists(), "sem overview com --only");
    assert!(all.contains("sem PNG para 9"), "slide que não existe avisa: {all}");
    assert_eq!(part_names(&p.path("dist/deck.16x9.pptx")).iter().filter(|n| n.starts_with("ppt/slides/slide") && n.ends_with(".xml")).count(), 3);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--only", "0"]);
    assert!(!ok && all.contains("--only inválido"), "{all}");
}

// ───────────── P3: ctx.params, --each e ctx.lang ─────────────

const PARAM_DECK: &str = "import { Deck, Slide, Text, defineDeck } from 'pptsx';\nconst titulo = { 'pt-BR': 'Vendas', 'en-US': 'Sales' };\nexport default defineDeck((ctx) => (<Deck><Slide padding={40}><Text>{titulo[ctx.lang]} {ctx.params.regiao ?? 'Brasil'}</Text></Slide></Deck>));\n";

fn slide_text(pptx: &Path) -> String {
    let xml = part(pptx, "ppt/slides/slide1.xml");
    xml.split("<a:t>").skip(1).filter_map(|s| s.split("</a:t>").next()).collect()
}

/// Deck por região sem arquivo-sinal: `--param` chega em `ctx.params`, `--lang` em `ctx.lang`, e `--each` faz um
/// build por valor, cada um na sua pasta (o valor vira nome de pasta sem sair de `--out`).
#[test]
fn params_and_each_reach_the_deck_through_ctx() {
    let p = Project::new("params", &[("deck.tsx", PARAM_DECK.as_bytes())]);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    assert_eq!(slide_text(&p.path("dist/deck.16x9.pptx")), "Vendas Brasil");
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none", "--param", "regiao=Sul", "--lang", "en-US"]);
    assert!(ok, "{all}");
    assert_eq!(slide_text(&p.path("dist/deck.16x9.pptx")), "Sales Sul");
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none", "--each", "regiao=Sul,Centro-Oeste,../fora", "--out", "regioes"]);
    assert!(ok, "{all}");
    // Uma pasta por valor e o valor no nome do arquivo (o PDF anexado diz de qual região é).
    assert_eq!(slide_text(&p.path("regioes/Sul/deck-Sul.16x9.pptx")), "Vendas Sul");
    assert_eq!(slide_text(&p.path("regioes/Centro-Oeste/deck-Centro-Oeste.16x9.pptx")), "Vendas Centro-Oeste");
    assert_eq!(slide_text(&p.path("regioes/fora/deck-fora.16x9.pptx")), "Vendas ../fora", "o valor vai inteiro ao deck; a pasta é limpa");
    assert!(!p.path("fora").exists(), "--each não escreve fora de --out");
    // Região × idioma: dois --each fazem as combinações; `lang` troca o ctx.lang.
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none", "--each", "regiao=Sul,Norte", "--each", "lang=pt-BR,en-US", "--out", "combos"]);
    assert!(ok, "{all}");
    assert_eq!(slide_text(&p.path("combos/Sul-en-US/deck-Sul-en-US.16x9.pptx")), "Sales Sul");
    assert_eq!(slide_text(&p.path("combos/Norte-pt-BR/deck-Norte-pt-BR.16x9.pptx")), "Vendas Norte");
    // --name escolhe o nome dos arquivos.
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none", "--name", "vendas-setembro", "--out", "nomeado"]);
    assert!(ok && p.path("nomeado/vendas-setembro.16x9.pptx").exists(), "{all}");
    let (ok, _, all) = p.run(&["check", "deck.tsx", "--param", "sem-igual"]);
    assert!(!ok && all.contains("chave=valor"), "{all}");
}

// ───────────── F9: readCsv e readJson ─────────────

/// Dados ao lado do deck sem `node:fs` nem parser escrito à mão: aspas, vírgula dentro do campo e o `;` do Excel
/// em português; o caminho é relativo ao deck, de qualquer pasta de onde se rode.
#[test]
fn read_csv_and_json_load_data_next_to_the_deck() {
    let deck_src = "import { Deck, Slide, Text, defineDeck, readCsv, readJson } from 'pptsx';\nconst vendas = readCsv('./dados/vendas.csv', { numbers: true });\nconst br = readCsv('./dados/br.csv');\nconst meta = readJson('./dados/meta.json');\nconst total = vendas.reduce((s, v) => s + v.receita, 0);\nexport default defineDeck(() => (<Deck><Slide padding={40}><Text>{meta.titulo}: {total} | {vendas[1].nota} | {br[0].receita}</Text></Slide></Deck>));\n";
    let csv = "regiao,receita,nota\r\nSul,10.5,\"disse \"\"ok\"\", e saiu\"\nNorte,20,\"duas palavras\"\n";
    let p = Project::new("data", &[
        ("deck/deck.tsx", deck_src.as_bytes()),
        ("deck/dados/vendas.csv", csv.as_bytes()),
        ("deck/dados/br.csv", "\u{feff}regiao;receita\nSul;1,5\n".as_bytes()),
        ("deck/dados/meta.json", b"{ \"titulo\": \"Receita\" }"),
    ]);
    let (ok, _, all) = p.run(&["build", "deck/deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    assert_eq!(slide_text(&p.path("dist/deck.16x9.pptx")), "Receita: 30.5 | duas palavras | 1,5");
    // O CSV do Excel em português: `;`, vírgula decimal, milhar com ponto e célula vazia = null (não zero);
    // formatNumber escreve com os separadores do idioma.
    let excel = "import { Deck, Slide, Text, defineDeck, formatNumber, readCsv } from 'pptsx';\nconst v = readCsv('./dados.csv', { numbers: true });\nexport default defineDeck(() => (<Deck><Slide padding={40}><Text>{formatNumber(v[0].receita + v[1].receita, '#,##0.0', 'pt-BR')} | {String(v[2].receita)} | {formatNumber(v[1].receita, '#,##0.0', 'en-US')} | {formatNumber(0.384, '0%')}</Text></Slide></Deck>));\n";
    let r = Project::new("data-excel", &[("deck.tsx", excel.as_bytes()), ("dados.csv", "regiao;receita\nSul;312,4\nSudeste;1.204,0\nNorte;\n".as_bytes())]);
    let (ok, _, all) = r.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    assert_eq!(slide_text(&r.path("dist/deck.16x9.pptx")), "1.516,4 | null | 1,204.0 | 38%");
    // O deck numa subpasta (como o `init` cria) lê `../dados/` quando a config está na raiz do projeto: a pasta da
    // config é alcance de leitura, como a mensagem diz. Sem config lá, continua barrado.
    let sub = "import { Deck, Slide, Text, defineDeck, readJson } from 'pptsx';\nconst c = readJson('../dados/colecao.json');\nexport default defineDeck(() => (<Deck><Slide padding={40}><Text>{c.nome}</Text></Slide></Deck>));\n";
    let root_config = "import { defineConfig } from 'pptsx';\nexport default defineConfig({});\n";
    let q = Project::new("data-root-config", &[("deck/deck.tsx", sub.as_bytes()), ("dados/colecao.json", "{ \"nome\": \"Coleção\" }".as_bytes()), ("pptsx.config.ts", root_config.as_bytes())]);
    let (ok, _, all) = q.run(&["build", "deck/deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    assert_eq!(slide_text(&q.path("dist/deck.16x9.pptx")), "Coleção");
    let r = Project::new("data-no-root-config", &[("deck/deck.tsx", sub.as_bytes()), ("dados/colecao.json", b"{ \"nome\": \"x\" }")]);
    let (ok, _, all) = r.run(&["check", "deck/deck.tsx"]);
    assert!(!ok && all.contains("fora do alcance do deck"), "{all}");
    // Fora da pasta do deck continua barrado.
    let outside = "import { Deck, Slide, Text, defineDeck, readJson } from 'pptsx';\nconst x = readJson('../../segredo.json');\nexport default defineDeck(() => (<Deck><Slide><Text>{String(x)}</Text></Slide></Deck>));\n";
    let q = Project::new("data-outside", &[("deck/deck.tsx", outside.as_bytes())]);
    let (ok, _, all) = q.run(&["check", "deck/deck.tsx"]);
    assert!(!ok && all.contains("fora do alcance do deck"), "{all}");
}

// ───────────── P2: PDF ─────────────

/// `--pdf` ao lado do .pptx, do SVG da prévia: uma página por slide visível (o oculto fica de fora, como no
/// "Salvar como PDF"), no tamanho do slide em pt, com degradê, imagem com transparência (SMask) e opacidade.
#[test]
fn pdf_has_one_vector_page_per_visible_slide() {
    let mut pixmap = resvg::tiny_skia::Pixmap::new(20, 20).expect("pixmap");
    pixmap.fill(resvg::tiny_skia::Color::from_rgba8(255, 77, 46, 128));
    let png = pixmap.encode_png().expect("png");
    let slides = r##"<Slide padding={30} backgroundImage="linear-gradient(135deg, #16141A, #FF4D2E)" gap={12}><Image src="./marca.png" height={60} /><Text color="#FFFFFF" opacity={0.6}>Texto</Text><Chart kind="doughnut" flex={1} data={{ categories: ['a', 'b'], series: [{ name: 's', values: [3, 1] }] }} /></Slide><Slide hidden padding={30}><Text>Oculto</Text></Slide><Slide padding={30}><Text>Fim</Text></Slide>"##;
    let p = Project::new("pdf", &[("deck.tsx", deck(slides).as_bytes()), ("marca.png", &png)]);
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9,4x3", "--pdf", "--preview", "none"]);
    assert!(ok, "{all}");
    for (size, media) in [("16x9", "/MediaBox [0 0 720 405]"), ("4x3", "/MediaBox [0 0 720 540]")] {
        let bytes = fs::read(p.path(&format!("dist/deck.{size}.pdf"))).unwrap_or_else(|_| panic!("deck.{size}.pdf: {all}"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-") && text.trim_end().ends_with("%%EOF"), "{size}: arquivo PDF");
        assert_eq!(text.matches(media).count(), 2, "{size}: 2 páginas visíveis no tamanho do slide");
        assert!(text.contains("/Count 2"), "{size}: árvore de páginas com 2");
        assert!(text.contains("/ShadingType 2"), "{size}: o degradê vira sombra axial, vetorial");
        assert!(text.contains("/SMask"), "{size}: a transparência do PNG vai como máscara suave");
        assert!(text.contains("/ca 0.6"), "{size}: a opacidade do texto");
        assert!(!text.contains("/Font"), "{size}: o texto é contorno (sem fonte para faltar no leitor)");
    }
    assert!(all.contains("deck.16x9.pdf (2 páginas)"), "{all}");
    // Sem --pdf, nada de PDF.
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none", "--out", "sem-pdf"]);
    assert!(ok && !p.path("sem-pdf/deck.16x9.pdf").exists(), "{all}");
}

// ───────────── F3 e F4: a skill ─────────────

const SKILL_DS: &str = r#"import { Box, Image, Slide, Text, defineComponent } from 'pptsx';
import { createDs } from '@pptsx/ds-kit';

export const Capa = defineComponent({ name: 'Capa', catalog: [{ props: { title: 'Olá' } }] }, ({ title }: { title: string }) => (
  <Slide padding={40}><Text fontSize={40}>{title}</Text></Slide>
));

export const ds = createDs({ name: 'marca-skill', version: '0.0.1', components: [Capa], sizes: ['16x9'] });
"#;

/// O DS da skill, com `starter.tsx` e `skill/SKILL.md` que usam `{{ds-dir}}` (a pasta da entrada: o logo ao lado
/// dela, sem o `{{ds}}/..` que saía errado).
fn skill_ds_files() -> Vec<(&'static str, Vec<u8>)> {
    let png = resvg::tiny_skia::Pixmap::new(10, 10).expect("pixmap").encode_png().expect("png");
    vec![
        ("ds/src/index.tsx", SKILL_DS.as_bytes().to_vec()),
        ("ds/src/logo.png", png),
        ("ds/starter.tsx", b"import { Deck, Image, Slide, defineDeck } from 'pptsx';\nimport { Capa } from '{{ds}}';\nexport default defineDeck(() => (<Deck><Capa title=\"Oi\" /><Slide padding={40}><Image src=\"{{ds-dir}}/logo.png\" height={40} /></Slide></Deck>));\n".to_vec()),
        ("ds/skill/SKILL.md", b"---\nname: marca-skill\ndescription: \"Decks da marca.\"\n---\n\n# Marca\n\nO logo: `{{ds-dir}}/logo.png`. Entrada: `{{ds}}`.\n".to_vec()),
    ]
}

/// `--verify` faz o que quem recebe a skill faria, com o binário dela, numa pasta limpa; e o `{{ds-dir}}` vira a
/// pasta da entrada no `starter.tsx` e no SKILL.md do DS.
#[test]
fn skill_verify_runs_init_and_build_with_its_own_binary() {
    let files = skill_ds_files();
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    let p = Project::new("skill-verify", &refs);
    let (ok, _, all) = p.run(&["skill", "--ds", "ds", "--out", "sk", "--verify"]);
    assert!(ok, "{all}");
    assert!(all.contains("--verify: init e build") && all.contains("1 .pptx") && (all.contains("0 error") || all.contains("Nenhum diagnóstico")), "{all}");
    let md = fs::read_to_string(p.path("sk/SKILL.md")).expect("SKILL.md");
    assert!(md.contains("`<pasta-desta-skill>/ds/src/logo.png`") && md.contains("`<pasta-desta-skill>/ds/src/index.tsx`"), "{md}");
    // O init com o DS de dentro da skill: o starter com o caminho da pasta, e o logo achado.
    let (ok, _, all) = p.run(&["init", "deck", "--ds", "sk/ds/src/index.tsx"]);
    assert!(ok, "{all}");
    let deck_src = fs::read_to_string(p.path("deck/deck.tsx")).expect("deck");
    assert!(deck_src.contains("../sk/ds/src/logo.png") && !deck_src.contains("{{"), "{deck_src}");
    let (list, all) = p.check_json("deck/deck.tsx", &[]);
    assert!(with_code(&list, "image-missing").is_empty(), "{all}");
}

/// Gerar de novo deixava arquivos que não são mais gerados; `--force` recria do zero, mas só uma pasta de skill e
/// nunca uma que contenha o DS.
#[test]
fn skill_force_recreates_only_a_skill_folder() {
    let files = skill_ds_files();
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    let p = Project::new("skill-force", &refs);
    assert!(p.run(&["skill", "--ds", "ds", "--out", "sk", "--no-bin"]).0);
    fs::write(p.path("sk/references/velho.md"), "antigo").expect("arquivo velho");
    let (ok, _, all) = p.run(&["skill", "--ds", "ds", "--out", "sk", "--no-bin"]);
    assert!(ok && all.contains("--force recria do zero") && p.path("sk/references/velho.md").exists(), "sem --force, avisa e não apaga: {all}");
    let (ok, _, all) = p.run(&["skill", "--ds", "ds", "--out", "sk", "--no-bin", "--force"]);
    assert!(ok && !p.path("sk/references/velho.md").exists() && p.path("sk/SKILL.md").exists(), "{all}");
    fs::create_dir_all(p.path("outra")).expect("pasta");
    fs::write(p.path("outra/notas.txt"), "meu").expect("arquivo");
    let (ok, _, all) = p.run(&["skill", "--ds", "ds", "--out", "outra", "--no-bin", "--force"]);
    assert!(!ok && all.contains("só recria uma pasta de skill") && p.path("outra/notas.txt").exists(), "{all}");
    let (ok, _, all) = p.run(&["skill", "--ds", "ds/src/index.tsx", "--out", ".", "--no-bin", "--force"]);
    assert!(!ok && p.path("ds/src/index.tsx").exists(), "nunca apaga a pasta atual nem o DS: {all}");
}

/// `--bins` com as pastas da release extraídas: um binário por target em `bin/<target>/`, os lançadores que
/// escolhem o do sistema e a seção no SKILL.md.
#[test]
fn skill_bins_bundle_other_systems_with_launchers() {
    let p = Project::new("skill-bins", &[
        ("rel/pptsx-rs-x86_64-pc-windows-msvc/pptsx/bin/pptsx-rs.exe", b"MZ"),
        ("rel/pptsx-rs-x86_64-unknown-linux-gnu/pptsx/bin/pptsx-rs", b"\x7fELF"),
        ("rel/sem-target/pptsx-rs", b"?"),
    ]);
    let (ok, _, all) = p.run(&["skill", "--out", "sk", "--bins", "rel"]);
    assert!(ok, "{all}");
    assert_eq!(fs::read(p.path("sk/bin/x86_64-pc-windows-msvc/pptsx-rs.exe")).expect("exe"), b"MZ");
    assert_eq!(fs::read(p.path("sk/bin/x86_64-unknown-linux-gnu/pptsx-rs")).expect("linux"), b"\x7fELF");
    let sh = fs::read_to_string(p.path("sk/bin/pptsx")).expect("lançador");
    assert!(sh.starts_with("#!/bin/sh") && sh.contains("Linux-x86_64) t=x86_64-unknown-linux-gnu"), "{sh}");
    assert!(fs::read_to_string(p.path("sk/bin/pptsx.cmd")).expect("cmd").contains("x86_64-pc-windows-msvc\\pptsx-rs.exe"));
    let md = fs::read_to_string(p.path("sk/SKILL.md")).expect("SKILL.md");
    assert!(md.contains("## Binários por sistema") && md.contains("`x86_64-pc-windows-msvc`"), "{md}");
    #[cfg(unix)]
    {
        // Sem o binário deste sistema na pasta (num Linux x86_64 seria o de mentira daqui), o lançador cai no
        // bin/pptsx-rs de quem gerou.
        fs::remove_dir_all(p.path("sk/bin/x86_64-unknown-linux-gnu")).expect("tirar o binário de mentira");
        let out = Command::new(p.path("sk/bin/pptsx")).arg("--version").output().expect("lançador roda");
        assert!(String::from_utf8_lossy(&out.stdout).starts_with("pptsx-rs "), "{out:?}");
    }
    let (ok, _, all) = p.run(&["skill", "--out", "sk2", "--bins", "vazia"]);
    assert!(!ok && all.contains("nenhum binário"), "{all}");
}

// ───────────── F5: rodapé por slide e placeholder opcional ─────────────

const FOOTER_DECK: &str = r#"import { Deck, Slide, Text, defineDeck, defineLayout } from 'pptsx';
const Capa = defineLayout('Capa', { placeholders: ['title'], footer: false }, ({ title }: { title: string }) => (
  <Slide padding={40}><Text placeholder="title" fontSize={40}>{title}</Text></Slide>
));
const Conteudo = defineLayout('Conteúdo', { placeholders: ['title?', 'body'] }, ({ children }: { children?: any }) => (
  <Slide padding={40}><Text placeholder="body">{children}</Text></Slide>
));
export default defineDeck(() => (
  <Deck footer={<Text fontSize={10}>Rodapé da marca</Text>}>
    <Capa title="Abertura" />
    <Slide padding={40}><Text>Com o rodapé do Deck</Text></Slide>
    <Slide padding={40} footer={false}><Text>Sem rodapé</Text></Slide>
    <Slide padding={40} footer={<Text fontSize={10}>Outro rodapé</Text>}><Text>Rodapé trocado</Text></Slide>
    <Conteudo>Corpo sem título</Conteudo>
  </Deck>
));
"#;

/// O rodapé do Deck em todo slide, menos onde o slide (`footer={false}`) ou o layout (`{ footer: false }`) tira; um
/// slide pode trocá-lo. E um placeholder com `?` pode faltar no 1º slide do layout sem `placeholder-unused`.
#[test]
fn footer_per_slide_and_layout_and_optional_placeholders() {
    let p = Project::new("footer", &[("deck.tsx", FOOTER_DECK.as_bytes())]);
    let (list, all) = p.check_json("deck.tsx", &["--size", "16x9"]);
    assert!(list.is_empty(), "nem placeholder-unused do 'title?' nem erro de path:\n{all}");
    let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
    assert!(ok, "{all}");
    let pptx = p.path("dist/deck.16x9.pptx");
    let text_of = |n: usize| {
        let xml = part(&pptx, &format!("ppt/slides/slide{n}.xml"));
        xml.split("<a:t>").skip(1).filter_map(|s| s.split("</a:t>").next()).collect::<Vec<_>>().join("|")
    };
    assert!(!text_of(1).contains("Rodapé"), "a capa (layout com footer: false): {}", text_of(1));
    assert!(text_of(2).contains("Rodapé da marca"), "{}", text_of(2));
    assert!(!text_of(3).contains("Rodapé"), "footer={{false}}: {}", text_of(3));
    assert!(text_of(4).contains("Outro rodapé") && !text_of(4).contains("da marca"), "{}", text_of(4));
    assert!(text_of(5).contains("Rodapé da marca"), "{}", text_of(5));
    // O lint anda nos mesmos paths (o rodapé trocado é do autor).
    let (_, all) = p.lint_json("deck.tsx");
    assert!(!all.contains("erro"), "{all}");
    // Sem o `?`, o título que falta no 1º slide do layout continua avisando.
    let strict = FOOTER_DECK.replace("'title?'", "'title'");
    let q = Project::new("footer-strict", &[("deck.tsx", strict.as_bytes())]);
    let (list, all) = q.check_json("deck.tsx", &["--size", "16x9"]);
    let unused = with_code(&list, "placeholder-unused");
    assert_eq!(unused.len(), 1, "{all}");
    assert!(unused[0]["message"].as_str().is_some_and(|m| m.contains("\"title?\"")), "a mensagem ensina o opcional: {all}");
}

// ───────────── F7: leitura e espaço no lint ─────────────

/// Com `target`, o lint confere o corpo pelo destino (um achado por tamanho, com os slides); sem ele, não. Slide
/// quase vazio e gráfico apertado saem sempre (info), porque só o PNG mostrava.
#[test]
fn lint_flags_small_text_for_the_target_sparse_slides_and_cramped_charts() {
    let slides = r##"<Slide padding={40} gap={12}><Text fontSize={28}>Título do slide com corpo bom</Text><Text fontSize={12}>Uma nota de rodapé em 12 pt que no projetor some</Text><Box flexDirection="row" gap={12} flex={1}><Chart kind="bar" width={120} height={80} data={{ categories: ['a', 'b'], series: [{ name: 's', values: [1, 2] }] }} /><Box flex={1} backgroundColor="#EEEEEE" /></Box></Slide>
      <Slide padding={40}><Text fontSize={14}>Só isto</Text></Slide>"##;
    let config = |target: &str| format!("import {{ defineConfig }} from 'pptsx';\nexport default defineConfig({{ {target} }});\n");
    let p = Project::new("lint-target", &[("deck.tsx", deck(slides).as_bytes()), ("pptsx.config.ts", config("target: 'projetor'").as_bytes())]);
    let (list, all) = p.lint_json("deck.tsx");
    let small = with_code(&list, "text-small");
    assert_eq!(small.len(), 1, "um achado por tamanho: {all}");
    let m = small[0]["message"].as_str().expect("mensagem");
    assert!(m.contains("18 pt") && m.contains("projetor") && m.contains("nos slides 1, 2") && m.contains("o menor tem 12 pt"), "{m}");
    assert_eq!(small[0]["severity"], "info", "{all}");
    let sparse = with_code(&list, "slide-sparse");
    assert_eq!(sparse.iter().map(|d| d["slide"].as_u64().unwrap_or(0)).collect::<Vec<_>>(), [2], "só o slide de uma linha: {all}");
    let cramped = with_code(&list, "chart-cramped");
    assert_eq!(cramped.len(), 1, "{all}");
    assert!(cramped[0]["path"].as_str().is_some_and(|p| p.ends_with("Chart")), "{all}");
    // Sem target, o corpo não é conferido.
    let q = Project::new("lint-no-target", &[("deck.tsx", deck(slides).as_bytes())]);
    let (list, all) = q.lint_json("deck.tsx");
    assert!(with_code(&list, "text-small").is_empty() && with_code(&list, "slide-sparse").len() == 1, "{all}");
    // Destino desconhecido avisa.
    let r = Project::new("lint-bad-target", &[("deck.tsx", deck(slides).as_bytes()), ("pptsx.config.ts", config("target: 'tv'").as_bytes())]);
    let (_, _, all) = r.run(&["check", "deck.tsx"]);
    assert!(all.contains("target: \"tv\""), "{all}");
}

// ───────────── F10: letterSpacing próprio no Span ─────────────

/// O "mil" pequeno ao lado do "380" herdava o tracking aberto do Text e ficava espremido. Agora o Span tem o
/// dele: no XML (`spc` por trecho), na medida (a caixa do texto encolhe) e na prévia.
#[test]
fn span_letter_spacing_is_its_own_in_xml_and_measure() {
    let text = |span: &str| deck(&format!(r#"<Slide padding={{40}}><Box flexDirection="row"><Text letterSpacing={{4}} fontSize={{40}} nowrap>380<Span fontSize={{16}}{span}> mil</Span></Text></Box></Slide>"#));
    let own = Project::new("span-spacing", &[("deck.tsx", text(" letterSpacing={0}").as_bytes())]);
    let inherited = Project::new("span-inherited", &[("deck.tsx", text("").as_bytes())]);
    let xml_of = |p: &Project| {
        let (ok, _, all) = p.run(&["build", "deck.tsx", "--size", "16x9", "--preview", "none"]);
        assert!(ok, "{all}");
        part(&p.path("dist/deck.16x9.pptx"), "ppt/slides/slide1.xml")
    };
    let (a, b) = (xml_of(&own), xml_of(&inherited));
    // 380 com spc 400 nos dois; o " mil" sem spc só quando o Span zera.
    let runs = |xml: &str| xml.split("<a:r>").skip(1).map(|r| (r.contains("spc=\"400\""), r.split("<a:t>").nth(1).and_then(|t| t.split("</a:t>").next()).unwrap_or("").to_string())).collect::<Vec<_>>();
    assert_eq!(runs(&a), [(true, "380".to_string()), (false, " mil".to_string())], "{a}");
    assert_eq!(runs(&b), [(true, "380".to_string()), (true, " mil".to_string())], "{b}");
    // A caixa do texto (largura medida) é menor sem o tracking no " mil".
    let width = |xml: &str| xml.split("<p:sp>").find(|sp| sp.contains(">380<")).and_then(|sp| sp.split("<a:ext cx=\"").nth(1)).and_then(|s| s.split('"').next()).and_then(|n| n.parse::<i64>().ok()).expect("largura do texto");
    assert!(width(&a) < width(&b), "{} < {}", width(&a), width(&b));
}

// ───────────── F8: limites de um DS ─────────────

/// O autor do DS media à mão quantos caracteres cabem (e errava pelo `textSafety`). `limits` roda o `check` de
/// verdade numa escada de comprimentos e diz até onde cabe sem reduzir e reduzindo.
#[test]
fn limits_measure_how_much_text_fits_in_each_component() {
    let files = skill_ds_files();
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(n, b)| (*n, b.as_slice())).collect();
    let p = Project::new("limits", &refs);
    let (ok, stdout, all) = p.run(&["limits", "--ds", "ds/src/index.tsx", "--size", "16x9,4x3", "--json"]);
    assert!(ok, "{all}");
    let v: Value = serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("JSON ({e}): {all}"));
    let row = &v["limits"][0];
    assert_eq!((row["component"].as_str(), row["prop"].as_str()), (Some("Capa"), Some("title")), "{all}");
    for size in ["16x9", "4x3"] {
        let (plain, shrunk) = (row["sizes"][size]["plain"].as_u64().unwrap_or(0), row["sizes"][size]["shrunk"].as_u64().unwrap_or(0));
        // Título de 40 pt numa área de 640 × 325 pt: ~32 caracteres por linha e ~6 linhas sem reduzir (o 4:3,
        // mais alto, cabe mais); reduzindo, mais ainda.
        assert!((120..360).contains(&plain) && shrunk >= plain, "{size}: {plain}/{shrunk} {all}");
    }
    let (ok, stdout, all) = p.run(&["limits", "--ds", "ds/src/index.tsx", "--size", "16x9"]);
    assert!(ok && stdout.contains("| Capa | title |") && stdout.contains("guia do componente"), "{all}");
    let (ok, _, all) = p.run(&["limits"]);
    assert!(!ok && all.contains("uso: pptsx-rs limits"), "{all}");
}

// ───────────── DOC: as receitas novas do guia rodam ─────────────

/// Cada bloco ```tsx recipe do guia (§6.21 a §6.26) vira um deck e passa no `check` em 16:9 e 4:3 sem nenhum
/// diagnóstico: receita quebrada no guia quebra o CI.
#[test]
fn guide_recipes_check_clean_in_both_sizes() {
    // CRLF (checkout no Windows com autocrlf) vira LF antes de achar os blocos.
    let guide = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/agent-guide.md")).expect("guia").replace("\r\n", "\n");
    let blocks: Vec<&str> = guide.split("```tsx recipe\n").skip(1).filter_map(|b| b.split("```").next()).collect();
    assert_eq!(blocks.len(), 6, "as seis receitas marcadas");
    for (i, block) in blocks.iter().enumerate() {
        let src = format!("import {{ Box, Chart, Deck, Slide, Span, Table, Text, defineDeck }} from 'pptsx';\nexport default defineDeck(() => (<Deck>\n{block}</Deck>));\n");
        let p = Project::new(&format!("recipe-{i}"), &[("deck.tsx", src.as_bytes())]);
        let (list, all) = p.check_json("deck.tsx", &["--size", "16x9,4x3"]);
        assert!(list.is_empty(), "receita {} (§6.{}):\n{all}", i + 1, 21 + i);
    }
}

/// O exemplo de regra de DS do guia (§5, "O nó que a regra recebe") roda de verdade: `node.kind`, `fittedFontSize`
/// e o formato `[{ message }]` que ele usa são os do lint.
#[test]
fn guide_rule_example_fires_in_the_lint() {
    let guide = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/agent-guide.md")).expect("guia").replace("\r\n", "\n");
    let rule = guide.split("```ts\n").skip(1).filter_map(|b| b.split("```").next()).find(|b| b.contains("export const corpoMinimo")).expect("o exemplo de defineRule no guia");
    let ds = format!("import {{ Box, Text, defineComponent }} from 'pptsx';\nimport {{ createDs, defineRule }} from '@pptsx/ds-kit';\n{rule}\nexport const Nota = defineComponent({{ name: 'Nota', catalog: [{{ props: {{ text: 'x' }} }}] }}, ({{ text }}: {{ text: string }}) => (<Box><Text fontSize={{10}}>{{text}}</Text></Box>));\nexport const ds = createDs({{ name: 'regra-teste', version: '0.0.1', components: [Nota], rules: [corpoMinimo] }});\n");
    let deck_src = "import { Deck, Slide, Text, defineDeck } from 'pptsx';\nimport { Nota } from './ds.tsx';\nexport default defineDeck(() => (<Deck><Slide padding={40}><Text fontSize={10}>Nota do autor em 10 pt</Text><Nota text=\"do DS\" /></Slide></Deck>));\n";
    let config = "import { defineConfig } from 'pptsx';\nimport { ds } from './ds.tsx';\nexport default defineConfig({ ds: [ds] });\n";
    let p = Project::new("guide-rule", &[("ds.tsx", ds.as_bytes()), ("deck.tsx", deck_src.as_bytes()), ("pptsx.config.ts", config.as_bytes())]);
    let (list, all) = p.lint_json("deck.tsx");
    let found = with_code(&list, "corpo-minimo");
    assert!(!found.is_empty(), "a regra do guia não disparou: {all}");
    assert!(found.iter().any(|f| f["message"].as_str().is_some_and(|m| m.contains("Corpo de 10 pt"))), "{all}");
}

// ───────────── lote de 02/12: erros que custavam uma rodada ao agente ─────────────

#[test]
fn a_deck_that_does_not_evaluate_still_answers_json() {
    let broken = deck("<Slide><Card title=\"x\" /></Slide>");
    let p = Project::new("fatal-json", &[("deck.tsx", broken.as_bytes())]);
    let (ok, stdout, all) = p.run(&["check", "deck.tsx", "--json"]);
    assert!(!ok, "deck que não avalia sai com código 1:\n{all}");
    let list: Vec<Value> = serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("stdout não é a lista de diagnósticos ({e}):\n{all}"));
    assert_eq!(list.len(), 1, "{all}");
    let d = &list[0];
    assert_eq!((d["severity"].as_str(), d["code"].as_str(), d["slide"].as_u64()), (Some("error"), Some("deck-error"), Some(0)), "{d}");
    assert!(d["message"].as_str().is_some_and(|m| m.contains("`Card` não está definido") && !m.contains('\u{1b}')), "{d}");
    assert!(d["data"]["file"].as_str().is_some_and(|f| f.ends_with("deck.tsx")) && d["data"]["line"].as_u64() == Some(2), "{d}");
    // A mensagem para quem lê continua no stderr.
    assert!(all.contains("erro") && all.contains("Card"), "{all}");
    let (findings, all) = p.lint_json("deck.tsx");
    assert!(findings.len() == 1 && findings[0]["code"] == "deck-error" && findings[0]["severity"] == "error", "{all}");
}

#[test]
fn an_invalid_prop_value_is_an_error_in_the_json_with_the_path() {
    let p = Project::new("fatal-prop-json", &[("deck.tsx", deck("<Slide><Box><Text color=\"azul-bebê\">Oi</Text></Box></Slide>").as_bytes())]);
    let (list, all) = p.check_json("deck.tsx", &[]);
    assert_eq!(list.len(), 1, "{all}");
    assert_eq!((list[0]["code"].as_str(), list[0]["severity"].as_str(), list[0]["path"].as_str()), (Some("structure"), Some("error"), Some("Slide > Box > Text")), "{all}");
}

#[test]
fn a_misspelled_prop_names_the_one_that_exists() {
    let slides = "<Slide bg=\"#FFFFFF\" padding={40}><Text fontsize={30} colour=\"red\" filter=\"blur(2px)\">Título</Text></Slide>";
    let p = Project::new("prop-suggestion", &[("deck.tsx", deck(slides).as_bytes())]);
    let (list, all) = p.check_json("deck.tsx", &[]);
    let notes = with_code(&list, "css-not-emitted");
    let suggestion_of = |prop: &str| notes.iter().find(|d| d["message"].as_str().is_some_and(|m| m.contains(&format!("propriedade {prop}:")) || m.contains(&format!("CSS {prop}:")))).map(|d| d["data"]["suggestion"].clone());
    assert_eq!(suggestion_of("fontsize"), Some(Value::from("fontSize")), "{all}");
    assert_eq!(suggestion_of("colour"), Some(Value::from("color")), "{all}");
    assert_eq!(suggestion_of("bg"), Some(Value::from("backgroundColor")), "{all}");
    assert!(notes.iter().any(|d| d["message"].as_str().is_some_and(|m| m.contains("Você quis dizer `fontSize`?"))), "{all}");
    // Sem nome parecido, a mensagem de antes, sem palpite.
    assert_eq!(suggestion_of("filter"), Some(Value::Null), "{all}");
}

#[test]
fn a_chart_with_an_unknown_kind_or_no_data_is_an_error_that_lists_what_exists() {
    let cases = [
        ("<Chart kind=\"pizza\" data={{ categories: ['A'], series: [{ name: 'S', values: [1] }] }} flex={1} />", "Prop \"kind\" de <Chart>", "doughnut"),
        ("<Chart kind=\"bar\" data={[1, 2, 3]} flex={1} />", "Prop \"data\" de <Chart>", "series: [{ name"),
        ("<Chart kind=\"bar\" flex={1} />", "Prop \"data\" de <Chart>: obrigatória", "categories"),
        ("<Chart data={{ categories: ['A'], series: [{ name: 'S', values: [1] }] }} flex={1} />", "Prop \"kind\" de <Chart>: obrigatória", "stackedBar"),
    ];
    for (i, (chart, error, hint)) in cases.iter().enumerate() {
        let p = Project::new(&format!("chart-invalid-{i}"), &[("deck.tsx", deck(&format!("<Slide padding={{40}}>{chart}</Slide>")).as_bytes())]);
        let (list, all) = p.check_json("deck.tsx", &[]);
        assert_eq!(list.len(), 1, "{chart}:\n{all}");
        let message = list[0]["message"].as_str().unwrap_or_default();
        assert!(list[0]["severity"] == "error" && list[0]["path"] == "Slide > Chart" && message.contains(error) && message.contains(hint), "{chart}:\n{all}");
        assert!(!all.contains("MVP"), "{all}");
    }
}

#[test]
fn the_deck_of_init_has_no_diagnostics() {
    let p = Project::new("init-clean", &[]);
    fs::create_dir_all(&p.0).expect("pasta");
    let (ok, _, all) = p.run(&["init", "novo"]);
    assert!(ok, "{all}");
    let (list, all) = p.check_json("novo/deck.tsx", &["--size", "16x9,4x3"]);
    assert!(list.is_empty(), "o deck de exemplo do init tem de sair limpo:\n{all}");
}
