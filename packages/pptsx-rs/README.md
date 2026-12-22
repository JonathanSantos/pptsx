<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../docs/readme/brand/logo-dark.svg">
    <img src="../../docs/readme/brand/logo-light.svg" height="64" alt="pptsx">
  </picture>
</p>

<h1 align="center">pptsx-rs</h1>

<p align="center">
  <b>O pptsx num binário só.</b> TSX entra, PPTX editável sai. Sem Node, sem <code>node_modules</code>, sem motor JS embutido.
</p>

<p align="center">
  <img alt="pptsx-rs 1.2.0" src="https://img.shields.io/badge/pptsx--rs-1.2.0-4F5BFF?style=flat-square&labelColor=0B1020">
  <img alt="sem Node nem npm" src="https://img.shields.io/badge/sem%20Node-sem%20npm-14B87F?style=flat-square&labelColor=0B1020">
  <img alt="binário de 8 MB" src="https://img.shields.io/badge/bin%C3%A1rio-8%20MB-C246D8?style=flat-square&labelColor=0B1020">
  <img alt="macOS, Linux e Windows" src="https://img.shields.io/badge/macOS%20%C2%B7%20Linux%20%C2%B7%20Windows-5%20alvos-FF6A3D?style=flat-square&labelColor=0B1020">
  <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-8A93B8?style=flat-square&labelColor=0B1020&logo=rust&logoColor=white">
  <img alt="Licença MIT" src="https://img.shields.io/badge/licen%C3%A7a-MIT-8A93B8?style=flat-square&labelColor=0B1020">
</p>

<p align="center">
  <a href="#instalar"><b>Instalar</b></a> ·
  <a href="#em-30-segundos"><b>Começar</b></a> ·
  <a href="#com-ia-no-projeto"><b>Com IA</b></a> ·
  <a href="#design-systems"><b>Design systems</b></a> ·
  <a href="#a-cli"><b>CLI</b></a> ·
  <a href="#regressão"><b>Regressão</b></a> ·
  <a href="#como-funciona"><b>Por dentro</b></a> ·
  <a href="#o-que-falta"><b>O que falta</b></a>
</p>

<br>

**Este é o motor do pptsx, e o único.** Um executável em Rust que interpreta o TSX do deck e do design system e grava o PowerPoint. Ser um arquivo só é o ponto: é rápido e basta copiá-lo para usar em outra máquina. `pptsx` e `@pptsx/ds-kit` são módulos de dentro dele, os tipos do editor saem de `pptsx-rs init`/`types` e a skill de um DS sai de `pptsx-rs skill`.

<table>
<tr>
<td width="33%" valign="top">
<img src="../../docs/readme/brand/icon-native.svg" width="44" alt=""><br>
<b>Um arquivo, zero runtime</b><br>
<sub>Baixe o binário do seu sistema e rode. O deck <code>.tsx</code> e o design system são interpretados por um avaliador próprio; os tipos para o editor e o <code>@pptsx/ds-kit</code> vêm de dentro do binário.</sub>
</td>
<td width="33%" valign="top">
<img src="../../docs/readme/brand/icon-diagnostics.svg" width="44" alt=""><br>
<b>Layout de verdade</b><br>
<sub>Port do Yoga 3.2.1, motor de grid próprio, emissor OOXML direto e diagnósticos com <code>path</code> e causa. Sete decks dourados em <code>cargo test</code> seguram a saída contra regressão.</sub>
</td>
<td width="33%" valign="top">
<img src="../../docs/readme/brand/icon-agents.svg" width="44" alt=""><br>
<b>Feito para agentes</b><br>
<sub>Servidor MCP com <code>build</code>, <code>diagnose</code>, <code>preview</code>, <code>lint</code>, <code>guide</code> e <code>schema</code>. O <code>mcp.json</code> do Copilot ou do Claude Code aponta direto para o executável.</sub>
</td>
</tr>
</table>

## Instalar

Cada [release](https://github.com/JonathanSantos/pptsx/releases/latest) traz um pacote por plataforma e o `SHA256SUMS`. O pacote **é a skill**: uma pasta `pptsx/` com o `SKILL.md`, as referências para o agente, os `mcp.json` prontos e o binário em `bin/`. Descompactou, moveu para a pasta de skills, acabou.

| Sistema | Arquivo |
|---|---|
| macOS Apple Silicon | `pptsx-rs-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `pptsx-rs-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 | `pptsx-rs-x86_64-unknown-linux-gnu.tar.gz` |
| Linux arm64 | `pptsx-rs-aarch64-unknown-linux-gnu.tar.gz` |
| Windows x86_64 | `pptsx-rs-x86_64-pc-windows-msvc.zip` |

macOS e Linux, na raiz do repositório em que o agente vai trabalhar:

```bash
alvo=aarch64-apple-darwin   # ou x86_64-apple-darwin, x86_64-unknown-linux-gnu, aarch64-unknown-linux-gnu
base=https://github.com/JonathanSantos/pptsx/releases/latest/download
curl -LO "$base/pptsx-rs-$alvo.tar.gz" && curl -LO "$base/SHA256SUMS"
shasum -a 256 -c SHA256SUMS --ignore-missing          # confere o pacote baixado
mkdir -p .github/skills && tar -xzf "pptsx-rs-$alvo.tar.gz" -C .github/skills    # Copilot; Claude Code: .claude/skills
cp .github/skills/pptsx/mcp/vscode.mcp.json .vscode/mcp.json                     # Claude Code: mcp/claude.mcp.json → .mcp.json
.github/skills/pptsx/bin/pptsx-rs --version
```

Pronto: o agente lê `.github/skills/pptsx/SKILL.md`, sabe onde está o binário e como iniciar, construir e corrigir um deck. No Windows, extraia o `.zip` em `.github\skills\` e o binário é `bin\pptsx-rs.exe`. No macOS, um pacote baixado pelo navegador pode chegar com a quarentena do Gatekeeper; `xattr -d com.apple.quarantine .github/skills/pptsx/bin/pptsx-rs` libera.

A pasta da skill também sai do próprio binário, para quem compilou do código: `pptsx-rs skill --out pptsx` (gera `SKILL.md`, `references/`, `mcp/` e copia o binário para `bin/`). Com um design system, `pptsx-rs skill --ds <pasta do DS> --name <nome>` gera a skill **da marca**, com o DS dentro ([Design systems](#design-systems)).

Para compilar do código (Rust 1.97 ou mais novo):

```bash
cargo build --release          # na raiz do monorepo (workspace) ou em packages/pptsx-rs
./target/release/pptsx-rs --version
```

## Em 30 segundos

```bash
bin=.github/skills/pptsx/bin/pptsx-rs
$bin init meu-deck                                 # deck.tsx (com o @pptsx/ds do binário), tsconfig.json, pptsx.config.ts, assets/ e os tipos
$bin init meu-deck --ds ../ds/src/index.ts         # o mesmo, com o deck usando outro design system
$bin init meu-deck --no-ds                         # o deck só com primitivas
$bin build meu-deck/deck.tsx --size 16x9,4x3       # .pptx + PNG por slide + overview + diagnósticos
```

```text
dist/
├── deck.16x9.pptx              editável no PowerPoint e no Keynote
├── deck.16x9.overview.png      todos os slides numa grade, com selo vermelho onde há error
├── deck.16x9/slide-01.png      um PNG por slide, desenhado com o mesmo layout do arquivo
├── deck.4x3.pptx …             o mesmo deck no outro formato, sem mudar código
└── deck.diagnostics.json       código, severidade, slide, path do nó, mensagem e dados
```

O `init` grava os `.d.ts` do pptsx em `.pptsx/types/pptsx/` e os do kit em `.pptsx/types/@pptsx/ds-kit/`, como pacotes de tipos, e põe `typeRoots` no `tsconfig.json`: o VS Code confere tipos e autocompleta as props do deck **e de um DS** sem `npm install`. Para o editor, um pacote instalado em `node_modules` vence a cópia; para o build, não (veja [Design systems](#design-systems)). Num projeto que já existe, `pptsx-rs types <pasta>` faz só isso. O build sai com código 1 quando há diagnóstico `error`.

Quando um nó estoura dentro de um componente, o diagnóstico diz **qual componente do autor e com que props** (`no componente <Risks items=[4 itens] status="warn" />`, e `data.component` no JSON): é ali que se mexe, não no path interno do DS. Um `console.warn` do deck ou do DS (um ícone com nome desconhecido, por exemplo) vira o diagnóstico `module-warning`, em vez de sumir.

## Com IA no projeto

O jeito principal de um agente usar o pptsx-rs é pelo **servidor MCP**: o agente lê o guia, escreve o deck, constrói, lê os diagnósticos e vê o PNG, tudo por ferramentas, sem shell. O binário é o servidor: nada de `npx`, nada de runtime.

### Ferramentas

| ferramenta | o que devolve | quando o agente usa |
|---|---|---|
| `guide` | o índice do guia de primitivas e receitas, ou uma seção (`"§6"`, `"grid"`); com um DS registrado, o guia do DS | antes de escrever o primeiro slide |
| `schema` | as props de cada primitiva (ou componente do DS) em JSON Schema, com o tipo TS; num DS, lidas das interfaces de props (tipo, obrigatória, descrição, padrão) | quando não sabe o nome ou o tipo de uma prop |
| `diagnose` | só os diagnósticos, sem gravar arquivo: o caminho rápido para iterar | a cada mudança no deck |
| `build` | grava `.pptx` e PNGs e devolve os diagnósticos e o **overview em PNG** de cada tamanho | quando o deck está sem `error` |
| `preview` | o PNG de um slide num tamanho | para conferir um slide que o diagnóstico apontou |
| `lint` | regras da engine e as do design system da config | antes de entregar |

`build`, `diagnose` e `lint` marcam `isError` quando o deck tem `error` (ou `warning`, no lint): a ferramenta funcionou, o deck é que precisa de correção. Cada diagnóstico diz o slide, o caminho do nó (`Slide > Box[1] > Text` é o `Text` do segundo `Box` do slide), o que aconteceu e o que fazer, e, num estouro, qual nó causou (`causedBy`).

### GitHub Copilot no VS Code

A skill em `.github/skills/pptsx/` já ensina o fluxo e as armadilhas ao agent mode. Para ele usar as ferramentas em vez do shell, `.vscode/mcp.json` na raiz do repositório (é o arquivo `mcp/vscode.mcp.json` da skill):

```json
{
  "servers": {
    "pptsx": {
      "type": "stdio",
      "command": "${workspaceFolder}/.github/skills/pptsx/bin/pptsx-rs",
      "args": ["mcp"]
    }
  }
}
```

Depois, no chat em agent mode: *"Crie um deck de 5 slides sobre o resultado do trimestre em `decks/q3.tsx` e gere o PPTX em 16:9 e 4:3"*. O agente lê o `SKILL.md`, chama `guide` se precisar, escreve o arquivo, chama `build`, lê os diagnósticos e corrige até sair limpo.

### Claude Code

A mesma pasta vai em `.claude/skills/pptsx/`; `.mcp.json` na raiz do repositório é o `mcp/claude.mcp.json` da skill:

```json
{
  "mcpServers": {
    "pptsx": {
      "command": ".claude/skills/pptsx/bin/pptsx-rs",
      "args": ["mcp"]
    }
  }
}
```

No Claude Desktop, a entrada é a mesma em `claude_desktop_config.json`, com o caminho absoluto do binário.

### Sem MCP: o agente na linha de comando

Um agente que só tem shell usa os mesmos comandos de uma pessoa, com `--json` para ler a saída por máquina:

```bash
$bin check deck.tsx --json          # diagnósticos em JSON, sem gravar nada
$bin build deck.tsx --size 16x9     # .pptx, PNGs e dist/deck.diagnostics.json
$bin lint deck.tsx --json           # regras da engine e do DS
```

O ciclo que funciona: `check --json` até zerar os `error`, `build`, abrir o `overview.png` e conferir. Em CI, `build` com código de saída 1 em `error` basta como gate.

### O que o agente recebe de volta

```json
{
  "size": "16x9",
  "slide": 2,
  "severity": "error",
  "code": "text-overflow",
  "path": "Slide > Box > Text",
  "message": "A área disponível para o texto é 0 pt: o contêiner não deu altura a ele (flexGrow={1} em coluna com altura pelo conteúdo…). Remova flexGrow do Text ou dê altura ao contêiner.",
  "data": { "overflowPt": 18.4, "causedBy": "Slide > Box" }
}
```

Mensagens em português, escritas para serem lidas por um modelo: dizem o que mudar. Irmãos com o mesmo problema viram um só item (`Box[0..3]`), com a lista em `data.paths`.

## Design systems

Um design system (DS) é um módulo TS que exporta os componentes e um manifesto `ds`. O deck o importa pelo caminho (`import { Content, Stat } from '../ds/src/index.ts'`) ou pelo nome de um pacote em `node_modules`, e o código do DS roda no mesmo avaliador do deck. O `pptsx.config.ts` registra o DS:

```ts
import { defineConfig } from 'pptsx';
import { ds } from '../ds/src/index.ts';

export default defineConfig({ ds: [ds], theme: ds.theme });   // tema no arquivo, regras no lint, guia e schema no MCP
```

Com isso o `lint` aplica as regras de marca do DS, o `guide` do MCP ganha a fonte do DS e o `schema` responde as props dos componentes dele. O servidor também aceita `pptsx-rs mcp --ds <caminho|pasta|pacote>` para um DS fora da config. Achados `off-theme-color` de nível info dentro de componentes do DS são do DS, não do deck: o `lint` os resume numa linha (o `--json` lista todos).

### `@pptsx/ds-kit` vem no binário

Quem **cria** um DS importa as ferramentas de `@pptsx/ds-kit`, e esse módulo é servido de dentro do binário: `defineTokens`, `colorsOf`, `themeOf`, `checkTheme`, `contrastOf`, `AA_TEXT`, `AA_LARGE`, `createVariants`, `slot`, `filledSlots`, `defineRule`, `colorsFromTokens`, `fontsFromTheme`, `maxChildren`, `onlyOnSlide`, `paintedColorsOf`, `createDs`, `componentGuides`, `guideOf`, `metaOfComponent`, `schemaFromMeta`, mais `defineComponent`, `defineDs` e `defineLayout` do núcleo. Um DS que importa de `'@pptsx/ds-kit'` compila numa pasta sem `node_modules`.

- **As fontes ficam em [`assets/ds-kit/`](assets/ds-kit)** (`.js` que o avaliador executa e `.d.ts` que o `init`/`types` gravam para o editor) e são **os originais do kit**: mudou a API, mude ali.
- **A cópia embutida sempre vence** um `node_modules/@pptsx/ds-kit`: um DS compila igual em qualquer máquina, com ou sem pacotes instalados.
- **O que é comando do binário, e não função do kit:** o deck de um DS novo (`init --ds`), a skill da marca (`skill --ds`) e o schema das props, lido dos tipos (abaixo).

### Regras de lint de um DS

Uma regra é um objeto `{ id, severity, check?, checkDeck? }` (tipos em `lint/rule.d.ts`), avaliado pelo interpretador do binário em cada tamanho.

`check(node, ctx)` roda para cada slide e cada nó. `node.props` traz cada valor com o nome que o autor escreve no TSX e com o alias da 0.x, sempre iguais: `fontSize`/`size`, `fontFamily`/`font`, `fontWeight`/`weight`, `fontStyle` (`'italic'`/`'normal'`)/`italic` (boolean), `textAlign`/`align` em Text e SlideNumber; `fontSize` e `fontFamily` também em Table e Chart; `backgroundColor`/`fill` em Shape e Path; `objectFit`/`fit` em Image. Text, SlideNumber e Table trazem ainda `fittedFontSize`, o corpo depois do fit (menor que `fontSize` quando o `fit="shrink"` atuou).

`checkDeck(deck, ctx)` roda uma vez por tamanho com `deck.slides`, todos os slides resolvidos (`component`, `path`, `children`, `css`, `props` e `sourceSlide`, o número no `<Deck>` do autor). É onde se cobra ritmo, proporção e o que falta no deck. O achado é `{ message, slide?, path?, severity? }`: com `slide`, aponta aquele slide; sem, sai como `[deck] … em Deck` (`"slide": 0` no JSON).

```ts
const rhythm = {
  id: 'meu-ds/rhythm',
  severity: 'warning',
  checkDeck: (deck) => {
    const name = (slide) => slide.component?.name;
    const tripled = deck.slides.filter((slide, i) => i >= 2 && name(slide) !== undefined && name(slide) === name(deck.slides[i - 1]) && name(slide) === name(deck.slides[i - 2]));
    const closing = name(deck.slides.at(-1)) === 'Closing' ? [] : [{ message: 'O deck não termina com um slide de encerramento (Closing).' }];
    return [...tripled.map((slide) => ({ slide: slide.sourceSlide, message: `Terceiro slide seguido com o layout ${name(slide)}; alterne.` })), ...closing];
  },
};
```

O `off-theme-color` separa o que é do deck do que é do DS. Um hex solto que o autor escreveu aparece como sempre, inclusive num filho que ele entregou a um componente do DS. A cor que o DS declara (`colors` ou `palette` no manifesto, `tokens.color`, `theme.colors`) e tudo o que um componente do DS pinta por dentro levam `"origin": "ds"`: ficam fora do resumo em texto e da contagem do cabeçalho, continuam no `--json` com o marcador e aparecem no texto com `--verbose`. O tema do arquivo só tem 10 slots de cor, então um DS com mais tokens sempre teria sobra; essa sobra não é assunto de quem escreve o deck.

### Schema das props, lido dos tipos

Para cada `defineComponent<XProps>(meta, fn)` dos módulos do DS, o binário acha a interface (ou o `type`) `XProps` e tira de cada prop o nome, o tipo (o texto do TS), se é opcional (`?`), a descrição (o JSDoc `/** … */` acima dela) e o padrão da desestruturação da função (`{ tone = 'default' }`). É o que o `schema` do MCP e o `references/ds.md` da skill mostram, **mesmo para componentes sem caso de catálogo**; os exemplos do catálogo entram como exemplos de cada prop.

- Segue `extends` e interseções (`A & { … }`) entre tipos do DS, inclusive de outro arquivo. O que só o compilador abriria (`Omit<BoxProps, 'x'>`, um tipo de outro pacote) aparece como "aceita também as props de …" (`x-extends` no schema).
- Acha o `defineComponent` numa `const`, no valor de uma chave de objeto e no retorno de uma fábrica; a função pode ser inline, declarada, ou devolvida por uma fábrica (`view(theme)`).
- Sem argumento de tipo, vale a anotação do 1º parâmetro da função. Um `schema` passado ao `createDs` pelo autor do DS vence o lido dos tipos.

### `@pptsx/ds`: o design system do binário

[`assets/ds/`](assets/ds) é um DS neutro escrito em TSX só com a API pública de `pptsx` e do `@pptsx/ds-kit`, embutido no binário como o kit: `import { Cover, Content, Stats } from '@pptsx/ds'` resolve em qualquer pasta, sem config. `brand({ accent, mode, org, font })` devolve os mesmos componentes com os tokens de uma marca, e o `Deck` dele leva o tema ao arquivo por `<Deck theme>`. O `init` parte do `starter.tsx` dele, a `skill` sem `--ds` o documenta em `references/ds.md`, e `init`/`types` gravam os fontes em `.pptsx/types/@pptsx/ds/` para o editor (os tipos são os do módulo que roda). Cada componente confere as próprias props (`guard.ts`): nome errado ou faltando é erro com o conserto. Os testes de ponta a ponta ficam em `tests/ds_builtin.rs`.

### `init --ds` e `skill --ds`

`pptsx-rs init <pasta> --ds <caminho|pasta|pacote>` cria o deck com um slide por componente do DS que tem caso de catálogo, a config que o registra e o tsconfig.

Um DS pode trazer o próprio deck inicial: um `starter.tsx` na raiz dele (ao lado do `package.json`, ou na pasta da entrada) vira o `deck.tsx` do projeto, com `{{ds}}` trocado pelo caminho de import. Sem ele, o `init` gera o catálogo.

`pptsx-rs skill --ds <caminho> --name <nome> [--description <texto>] --out <pasta>` gera a skill **autocontida** de um DS, sem Node:

```text
<pasta>/
├── SKILL.md                 o genérico, ou o do DS (abaixo), com name/description no frontmatter
├── bin/pptsx-rs             este binário
├── ds/…                     o código do DS (sem node_modules, dist, pastas ocultas e a pasta skill/)
├── references/
│   ├── essentials.md, guide.md, props.md      o guia do binário e as props das primitivas
│   ├── ds.md                                   cada componente: assinatura, exemplo, tabela de props, regras e o guia do DS
│   └── *.md                                    as referências próprias do DS
└── mcp/{vscode,claude}.mcp.json                servidor "<nome>", com --ds apontando para ds/ dentro da skill
```

- **O que é empacotado em `ds/`:** a pasta passada em `--ds`; para um arquivo, a pasta dele, ou a de cima quando ela tem `package.json` (`ds/src/index.ts` → `ds/`). Os textos gerados apontam para `<pasta-desta-skill>/ds/…`. Se o DS já mora em `<out>/ds`, nada é copiado. Um DS que é pacote (`--ds @marca/ds`) não é copiado: a skill ganha `references/pptsx.config.ts` e o MCP recebe `--ds @marca/ds`.
- **Conteúdo próprio do DS:** uma pasta `skill/` na raiz do DS. `skill/SKILL.md` substitui o `SKILL.md` genérico: o frontmatter dele dá o nome e a descrição padrão (as flags vencem) e o corpo aceita `{{bin}}` (`<pasta-desta-skill>/bin/pptsx-rs`), `{{ds}}` (a entrada do DS na skill), `{{name}}`, `{{version}}`, `{{ds_name}}` e `{{ds_version}}`. `skill/references/*.md` são copiados para `references/` (um arquivo com o nome de um gerado o substitui).
- `--name` é o nome da pasta, da skill e do servidor nos `mcp/*.json` (letras minúsculas, dígitos e hífens); sem ele, o do frontmatter do DS, senão `pptsx`.

## A CLI

```text
pptsx-rs build <deck.tsx> [--size 16x9,4x3] [--out dist/] [--lang pt-BR] [--line-breaks forced|auto]
               [--preview native|none] [--preview-width 1280] [--only 3,5-7] [--pdf] [--embed-fonts]
               [--param chave=valor]... [--each chave=a,b,c]... [--name <nome>] [--watch] [--serve [--port 4173]]
pptsx-rs check <deck.tsx> [--size 16x9] [--debug] [--json]       diagnósticos (e frames em pt, com --debug)
pptsx-rs lint  <deck.tsx> [--size 16x9,4x3] [--json] [--verbose] regras da engine e dos DS da config
pptsx-rs init  [pasta] [--ds <pacote|caminho> | --no-ds] [--force] [--json]
                                                                 deck.tsx, tsconfig.json (+ typeRoots dos tipos), pptsx.config.ts,
                                                                 assets/ e .pptsx/types; o deck usa o @pptsx/ds (--ds: outro DS; --no-ds: primitivas)
pptsx-rs types [pasta]                                           (re)grava os tipos do pptsx e do @pptsx/ds-kit e o typeRoots
pptsx-rs skill [--out <pasta>] [--name <nome>] [--description <texto>] [--ds <caminho|pacote>]
               [--bin <binário> | --no-bin] [--bins <pasta>] [--force] [--verify]
                                                                 a pasta da skill (SKILL.md, references/, mcp/, bin/);
                                                                 com --ds <caminho>, o DS vai junto em ds/
pptsx-rs limits --ds <caminho|pacote> [--size 16x9,4x3] [--json] quantos caracteres cabem em cada prop de texto do DS
pptsx-rs tree  <deck.tsx> [--size 16x9]                          a árvore avaliada
pptsx-rs mcp   [--ds <caminho|pacote>]...                        servidor MCP por stdio
```

| flag | o que faz |
|---|---|
| `--size` | `16x9`, `16x10`, `4x3`, `wide` ou `<L>x<A>in`; sem ela vale o `sizes` da config, senão `16x9` |
| `--line-breaks auto` | grava os parágrafos do autor e deixa o PowerPoint quebrar; o padrão `forced` grava uma quebra por linha calculada |
| `--preview none` | não rasteriza PNGs; `--preview-width` muda a largura (padrão 1280 px) |
| `--embed-fonts` | embute no arquivo as fontes do autor que o deck usa (EOT, como o PowerPoint exige); também `embedFonts: true` na config |
| `--only 3,5-7` | PNG só desses slides, sem overview; o `.pptx` e os diagnósticos saem inteiros |
| `--pdf` | `<deck>.<tamanho>.pdf` vetorial ao lado do `.pptx` (texto em contorno, não selecionável) |
| `--param chave=valor` | chega ao deck em `ctx.params.chave`; repetível |
| `--each chave=a,b` | um build por valor, em `<out>/<valor>/`; repetível (as combinações); `lang` troca o idioma |
| `--watch` | refaz o build quando muda o deck, a config, um módulo importado, um dado lido (`readCsv`, `readJson`) ou uma imagem; cada build num processo filho, memória de volta a zero |
| `--serve` | o preview ao vivo do pptsx no navegador (slides em SVG, diagnósticos, clique destaca o nó, atualização por SSE); implica `--watch` |
| `--json` | em `check` e `lint`, só o JSON no stdout, também quando o deck não avalia (um diagnóstico `error` no slide 0) |
| `--verbose` | em `lint`, mostra também os achados do design system (`"origin": "ds"`), que o resumo em texto omite |

O `build` sai com código 1 quando há diagnóstico `error` e quando algum arquivo não pôde ser gravado (a mensagem diz qual).

Os `.pptx` abrem e exportam no Keynote (`scripts/keynote-export.sh` do repositório): tabelas com mesclagem e ícones, gráficos de todos os tipos, `Path`, ícones, sombra, rotação, paginação, imagem de fundo, layouts com placeholders e conteúdo fixo. A validação no PowerPoint fica com o dono do projeto.

## Regressão

`cargo test` roda o binário em sete decks de exemplo (`hello`, `layout-test`, `overflow`, `demo`, `charts`, `showcase`, `long-list`, em 16x9 e 4x3) e compara com `fixtures/`, forma a forma (`tests/golden.rs`): frames, caminhos e `srcRect` com tolerância de 2 EMU; texto com as quebras, corpo, peso e cor de cada trecho; preenchimento e contorno; células de tabela com bordas; e os gráficos (valores, título, estilo de texto, linhas dos eixos). Os diagnósticos comparam código, severidade, tamanho, slide, path e mensagem. O `contrast-low` fica de fora da comparação, porque é mais novo que as fixtures.

As fixtures são **estáticas**: foram gravadas uma vez e o CI não as regenera. Se um teste dourado quebrar, é regressão até prova em contrário; uma mudança de saída intencional edita a fixture à mão no mesmo commit, com o porquê. Os decks ficam em `examples/` (o `deck.txt` de cada fixture dá o caminho).

<details>
<summary><b>Desempenho</b> (Mac arm64 de 8 núcleos, 16x9 e 4x3, processo inteiro, mediana)</summary>
<br>

| deck | `check` | `build` com PNGs | memória do `check` | memória do `build` |
|---|---:|---:|---:|---:|
| `hello` | 4 ms | 44 ms | 6 MB | 27 MB |
| `layout-test` | 6 ms | 89 ms | 7 MB | 53 MB |
| `calibration` | 18 ms | 174 ms | 8 MB | 127 MB |
| `ds-base/demo` | 12 ms | 89 ms | 10 MB | 114 MB |
| `ds-base/showcase` | 11 ms | 72 ms | 9 MB | 82 MB |

Um deck de 100 slides em 16x9 sai em cerca de 0,8 s com os PNGs, usando até 200 MB: as imagens são desenhadas em paralelo até o número de núcleos. Sem PNG (`check`, `--preview none`), o custo é o do layout. Um deck com muitos `Container` custa mais: a função de cada um roda depois da medida (uma vez por medida, em cache).

Binário: **7,7 MB**. 1,6 MB são as quatro Liberation Sans embutidas; o resto inclui o `regex` com tabelas Unicode, o `resvg`, o guia, o schema e os tipos do editor.
</details>

## Como funciona

```text
deck.tsx ─oxc_parser─► AST ─avaliador do subconjunto─► árvore de elementos
         ─validação (props, CSS sem de/para)─► resolve (CSS, herança, responsivo)
         ─Container: layout mede o espaço, a função roda, resolve de novo (M19)
         ─paginate ─► layout (port do Yoga; grid próprio) + fit (shrink por escopo)─► frames
         ─diagnósticos (estouro, causa, agrupamento)
         ─emissor OOXML─► slides, tabelas, gráficos, notas, fontes ─zip─► .pptx
```

<details>
<summary><b>Os módulos</b></summary>
<br>

| etapa | arquivo | o quê |
|---|---|---|
| frontend | `src/js/` | `oxc` faz só o parse; um avaliador de AST executa o subconjunto (abaixo). `pptsx` é módulo nativo e `@pptsx/ds-kit` é servido das fontes embutidas (`assets/ds-kit/`, `module.rs`) |
| config | `src/config.rs` | `pptsx.config.ts` (fontes, sizes, lang, theme, document, embedFonts), avaliado pelo mesmo avaliador |
| validação | `src/validate.rs` | as props de cada primitiva: prop da 0.x e valor inválido derrubam o build com a mensagem; o que não tem de/para no PPTX vira `css-not-emitted` |
| resolve | `src/model/` (`mod`, `style`, `shape`, `resolve`, `data`, `connector`), `src/css.rs` | props → estilo + pintura; responsivo; herança de texto; paths dos nós (`Slide > Box[1] > Text`); footer do Deck; ids de conector com escopo de componente |
| Container | `src/containers.rs` | passadas de resolve + layout sem fit até nada pendente (no máximo 3 níveis); resultado de cada função em cache por (slide, path, medida) |
| texto | `src/text.rs` | quebra gulosa, `textSafety` 0,97, métricas hhea, shaping com kerning (rustybuzz), pesos numéricos, corpo por trecho |
| layout | `src/yoga.rs`, `src/yoga_layout.rs`, `src/grid.rs`, `src/layout.rs` | port do Yoga 3.2.1; grid próprio (placement §8.5 e track sizing §11 do CSS Grid, com as contribuições min/max-content), cada item numa árvore Yoga do tamanho da área; fit; paginate; conectores; ordem de pintura CSS |
| diagnósticos | `src/report.rs`, `src/diag.rs` | detecção de estouro, causa (inclusive `flex-basis-0`), agrupamento de irmãos, mensagens e dados |
| contraste | `src/contrast.rs` | `contrast-low`: o texto contra o que pinta antes dele e cobre a caixa, na ordem de pintura; fundo de imagem, degradê ou vetor não é medido |
| leitura e espaço | `src/legibility.rs` | achados do `lint` no slide posicionado: `text-small` (com `target`), `slide-sparse`, `chart-cramped` |
| vetor | `src/vector.rs` | `d` do SVG → M/L/C/Q/Z (arcos viram cúbicas); ícones SVG → custGeom, ou PNG pelo resvg |
| objetos | `src/objects.rs` | tabela (merges, rich text, ícones, colunas pelo conteúdo) e gráficos (planilha embutida; rótulos com posição e cor por contraste com a série) |
| gradiente | `src/gradient.rs` | `linear-gradient(…)` e `radial-gradient(circle, …)` do CSS → `<a:gradFill>` no arquivo e `<linearGradient>`/`<radialGradient>` no preview |
| formato numérico | `src/numfmt.rs` | códigos de formato do Excel mais comuns (`0.0`, `0%`, `#,##0`, literais entre aspas) com os separadores do `lang`, para o preview mostrar rótulos e eixos como o arquivo |
| emissão | `src/emit.rs`, `src/package.rs` | OOXML escrito direto; tema, seções, notas, hyperlinks, layouts |
| embed | `src/embed.rs` | faces do autor usadas no deck viram `ppt/fonts/fontN.fntdata` em EOT, `<p:embeddedFontLst>` e `embedTrueTypeFonts`; `font-not-embeddable` para .otf/.ttc e fsType restrito |
| preview | `src/preview.rs`, `src/parallel.rs` | SVG por slide (texto em contorno, gráficos, imagens) → PNG pelo `resvg`, em paralelo até o número de núcleos |
| PDF | `src/pdf.rs` | `build --pdf`: a árvore do `usvg` (o do resvg) do mesmo SVG → `pdf-writer`, uma página vetorial por slide visível (caminhos, degradês, recorte, opacidade, JPEG direto, PNG com SMask) |
| preview ao vivo | `src/serve.rs` | `--serve`: HTTP + SSE em `std::net`, a página em `assets/preview.html`, estado gravado pelo build filho |
| init | `src/init.rs`, `src/types.rs` | arquivos do projeto novo, mesclas de tsconfig/package/.gitignore; os `.d.ts` do pptsx e do kit em `.pptsx/types/` |
| DS | `src/dsinfo.rs`, `src/dsprops.rs` | o manifesto de um DS lido pelo avaliador (`init --ds`, `skill --ds`, `mcp --ds`) e o schema das props lido das interfaces TS com o `oxc` |
| skill | `src/skill.rs` | a pasta da skill: `SKILL.md`, referências geradas do guia e do schema, `mcp/*.json`, o binário e, com `--ds`, o DS empacotado e o conteúdo próprio dele; `--verify`, `--force`, `--bins` (binários de outros sistemas e lançadores) |
| limites | `src/limits.rs` | `limits --ds`: escada de comprimentos em cada prop de texto dos componentes, medida pelo `check` do próprio binário |
| lint | `src/lint.rs` | regras da engine e as dos DS (funções JS da config, chamadas pelo avaliador) |
| MCP | `src/mcp.rs` | JSON-RPC por stdio; guia e schema embutidos no binário |

O que o binário embute fica em `assets/`, e **esses arquivos são os originais**: `agent-guide.md` (o guia do `guide` do MCP e das referências da skill), `schema.generated.ts` (as props das primitivas), `pptsx-types/` (os `.d.ts` do editor), `ds-kit/` (o kit) e `fonts/`. O `build.rs` só gera as listas com `include_str!`; não copia nada de fora do crate.
</details>

<details>
<summary><b>O subconjunto de TS/JSX</b> que o avaliador executa</summary>
<br>

Avaliado sem motor JS: `const`/`let`, funções e arrows (closures), desestruturação com padrão e rest, spread, template strings, `?.`/`??`, ternário, `if`/`for…of`/`for`/`while`/`switch`/`try`, JSX com componentes, imports ESM (relativos, `pptsx` e `@pptsx/ds-kit` de dentro do binário, pacotes em `node_modules`, JSON), **regex** (`test`, `exec`, `match`, `split`, `replace` com `$1`/`$<nome>`/função, grupos com nome), arrays mutáveis (`push`, `sort`…), métodos de string e número (`localeCompare` ordena acentos como o português espera e aceita `numeric` e `sensitivity`; `normalize`), `Math`, `Object`, `Array`, `JSON`. Tipos do TS são ignorados (a checagem continua com o `tsc` no editor).

Fora do subconjunto, com erro em `arquivo:linha:coluna`: classes e `async` (definir pode, chamar é erro), `this` dentro de função, atribuição em propriedade de objeto, `Date`, `Math.random`. Um orçamento de passos garante que todo deck termina. Funções passadas em props (`<Table cell={fn}>`) rodam ainda no avaliador; a função filha de um `<Container>` roda depois do layout que mede o espaço, no mesmo avaliador.

Componentes são expandidos quando o JSX é avaliado, mas o elemento guarda o componente e as props de origem: um DS lê `child.type` e `child.props` e pode recriar o filho com outra prop (`jsx(child.type, { ...child.props, size })`).

Concessão pragmática: `node:fs`, `node:path` e `node:url` existem **só para leitura**, porque os design systems leem guias `.md` e listam ícones ao carregar. Escrita, processos e rede não existem. A leitura (`readFileSync`, `readdirSync`) fica restrita à pasta do pacote de cada módulo carregado (o deck, a config, os DS importados: o ancestral mais próximo com `package.json`) e a qualquer `node_modules` acima deles; fora disso é erro com posição. `existsSync` é livre (não lê conteúdo; um DS sonda fontes do sistema com ele).
</details>

<details>
<summary><b>Tudo o que é suportado</b></summary>
<br>

- **Primitivas**: `Deck`, `Slide`, `Box`, `Text` (com `Span`/`B`/`I`/`Sup`/`Sub`, inclusive `fontSize`/`fontFamily` por trecho), `Shape` (as 24 formas), `Image` (`contain`/`cover`), `Path`, `Icon` (vetor ou PNG), `Connector` (reto/cotovelo, setas, rótulo), `Table`, `Chart` (`bar`, `barH`, `stackedBar`, `stackedBarH`, `stackedBar100`, `line`, `area`, `stackedArea`, `pie`, `doughnut`, `scatter`, `combo`), `SlideNumber` (campo `slidenum`), `Container` (o filho é uma função do espaço medido, com `width`/`height`/`aspect`, `narrow`/`short`, `box.pick({ base, narrow, short, small })` e `box.slide`; contenção de tamanho; aninhado até 3 níveis)
- **Layout**: flexbox e CSS Grid (`repeat`, `minmax`, `fr`, `gridColumn`/`gridRow`, `placeItems`), `position: absolute` relativo ao pai, `%`, `margin: auto`, `alignItems: baseline`, ordem de pintura CSS (camadas por `zIndex`, posição, opacidade e transform)
- **CSS do autor**: padding/margin/gap/inset em shorthand, `border` e bordas por lado, `borderRadius`, `opacity` (herdada), `boxShadow`, `rotate`/`transform` (rotate, translate), herança de texto, valores responsivos e `ctx.pick`
- **Fit**: `shrink` por escopo de componente (Text e Table), disparado só por texto/tabela que não cabe ou por palavra partida, em passos de 1 pt; `truncate`; `maxLines`; `nowrap`; fonte não registrada medida por estimativa; `fitGroup`: os `Text` do mesmo slide com o mesmo nome (ou dentro de um `Box`/`Container` com `fitGroup`) encolhem pela mesma escala, a do que menos coube
- **paginate**: `Box` (itens), `Text` (linhas, com corte em parágrafo/órfãs) e `Table` (linhas, com `repeatHeader`)
- **Tabela**: `colSpan`/`rowSpan`, cabeçalho de vários níveis, rich text, ícone na célula, `valign`, `cell={fn}`, listras, bordas, colunas pelo conteúdo
- **Deck**: `theme` (cores e fontes do tema do arquivo), `sections`, `footer`, notas com estilo, slides ocultos, hyperlinks, vários tamanhos num build, `backgroundImage`, `document` da config, `textSafety`, `lineBreaks`, `embedFonts`
- **Diagnósticos**: `text-overflow`, `text-shrunk`, `text-illegible`, `text-truncated`, `text-word-broken`, `box-overflow` inclusive de célula de grid, `out-of-slide`, `table-overflow`, `font-missing`, `font-weight-fallback`, `font-not-embeddable`, `image-upscaled`, `icon-rasterized`, `slide-continued`, `placeholder-unused`, `css-not-emitted`, `container-unsized`, `container-depth`, `contrast-low`; a causa de cada estouro e o agrupamento de irmãos
- **Validação**: prop da 0.x, cor/id/href/placeholder inválidos e erros de estrutura derrubam o build com a mensagem do que fazer
- **Layouts** (`defineLayout`): cada layout vira um slideLayout do arquivo; nós com `placeholder` saem ligados ao `<p:ph>`, e o conteúdo `fixed` vai para o layout
- **Tema no arquivo**: cores declaradas viram `<a:schemeClr>` e as famílias `+mj-lt`/`+mn-lt`: trocar o tema no PowerPoint repinta o deck
- **lint**: `legacy-prop`, `keynote-line-height`, `grid-fr`, `off-theme-color`, `structure`, `font-not-embedded`, `text-small`, `slide-sparse`, `chart-cramped` e as regras dos DS da config, com path, agrupamento e junção entre tamanhos
- **Fontes**: Liberation Sans embutida (Arial); fontes do autor pela config, inclusive `.ttc` pelo nome PostScript e busca no sistema; pesos numéricos; embed em EOT
</details>

## O que falta

- Trocar as props da 0.x sozinho (`lint --fix`): a troca é à mão, pela tabela do guia.
- No MCP, `init` e o parâmetro `ds` do `lint` (os DS vêm da config ou do `--ds` do servidor).
- Texto alternativo em imagem, gráfico e tabela, e título semântico em todo slide.
- PDF com texto selecionável.
- Conferir o visual de um DS contra uma referência gravada (`catalog --check`); `init --ds` gera um deck com um slide por caso de catálogo, que serve de vitrine.
- O schema das props de um DS é lido do texto dos tipos, sem checagem: tipos mapeados ou utilitários (`Omit<…>`, `Partial<…>`) e tipos de outro pacote ficam como referência (`x-extends`), não são abertos.
- O taffy ficou só como o tipo `Style` do modelo; trocá-lo por um `Style` próprio é limpeza, não comportamento.
