//! Os `.d.ts` do pptsx embutidos no binário: `init` (e `pptsx-rs types`) gravam em
//! `.pptsx/types/pptsx/` como um pacote de tipos num `typeRoots` do `tsconfig.json`, e o editor
//! entende `import … from 'pptsx'` e o JSX sem `npm install`. Os `.d.ts` do `@pptsx/ds-kit` embutido
//! vão para `.pptsx/types/@pptsx/ds-kit/`, pelo mesmo `typeRoots`. Os originais ficam em
//! `assets/pptsx-types/` e `assets/ds-kit/`; o `build.rs` só gera as listas.
//!
//! `typeRoots` e não `paths`: só o TypeScript lê o `typeRoots`, e uma ferramenta que siga o `paths` carregaria
//! o `.d.ts` como se fosse o módulo. Como ele resolve só o nome do pacote, o `pptsx/jsx-runtime`
//! e o `pptsx/jsx-dev-runtime` saem como declarações ambientes (`jsx-shim.d.ts`) gerados dos próprios
//! `.d.ts`, referenciados pela entrada do pacote (`entry.d.ts`).

use std::path::Path;

include!(concat!(env!("OUT_DIR"), "/pptsx_types.rs"));

/// Onde os tipos ficam, relativo à pasta do projeto.
pub const TYPES_DIR: &str = ".pptsx/types/pptsx";

/// Onde o pacote de tipos fica (o `typeRoots`), relativo à pasta do projeto.
pub const TYPES_ROOT: &str = ".pptsx/types";

/// `compilerOptions.typeRoots` do scaffold: a cópia local e o padrão do TypeScript (que some quando a opção é definida).
pub const TYPE_ROOTS: [&str; 2] = ["./.pptsx/types", "./node_modules/@types"];

const ENTRY: &str = "/// <reference path=\"./jsx-shim.d.ts\" />\nexport * from './index.ts';\n";
const PACKAGE: &str = "{ \"name\": \"pptsx\", \"types\": \"./entry.d.ts\" }\n";

/// Os tipos do núcleo vistos de um `declare module` (que não aceita import relativo).
const CORE_TYPES_MODULE: &str = "'pptsx/core/types.ts'";

/// A pasta do escopo `@pptsx` dentro do `typeRoots`, relativa à pasta do projeto.
pub const DS_KIT_SCOPE_DIR: &str = ".pptsx/types/@pptsx";
const DS_KIT_PACKAGE: &str = "{ \"name\": \"@pptsx/ds-kit\", \"types\": \"./index.d.ts\" }\n";
/// O `@pptsx/ds` vai para o editor como o próprio fonte (`.ts`/`.tsx`): os tipos das props são os do
/// módulo que o binário executa, sem uma segunda cópia em `.d.ts` para sair de sincronia.
const DS_PACKAGE: &str = "{ \"name\": \"@pptsx/ds\", \"types\": \"./index.tsx\" }\n";
/// O deck inicial tem `{{ds}}` no import: não é fonte do pacote.
const DS_NOT_TYPES: &str = crate::dsinfo::STARTER_FILE;
const SCOPE_PACKAGE: &str = "{ \"typings\": null }\n";

fn indent(text: &str) -> String {
    text.trim().lines().map(|l| if l.trim().is_empty() { l.to_string() } else { format!("  {l}") }).collect::<Vec<_>>().join("\n")
}

fn embedded(rel: &str) -> &'static str {
    FILES.iter().find(|(r, _)| *r == rel).map(|(_, c)| *c).unwrap_or("")
}

/// Os dois módulos do JSX como `declare module`, importando do próprio `pptsx` o que importavam por caminho relativo.
pub fn jsx_shim() -> String {
    // Pelo subcaminho do pacote e não por `'pptsx'`: a entrada do pacote não exporta `Primitive` nem
    // `ElementType`, e com eles sem resolver o `JSX.ElementType` vira erro (escondido pelo
    // skipLibCheck) e todo componente que devolve `Child` deixa de ser aceito como tag.
    let runtime = embedded("jsx/jsx-runtime.d.ts").replace("'../core/types.ts'", CORE_TYPES_MODULE).replace("export {};", "");
    let dev = embedded("jsx/jsx-dev-runtime.d.ts").replace("'./jsx-runtime.ts'", "'pptsx/jsx-runtime'");
    format!(
        "// Gerado por `pptsx-rs types`: o typeRoots resolve só o nome do pacote; os módulos do JSX entram como declarações ambientes.\ndeclare module 'pptsx/jsx-runtime' {{\n{}\n}}\ndeclare module 'pptsx/jsx-dev-runtime' {{\n{}\n}}\n",
        indent(&runtime),
        indent(&dev)
    )
}

/// Os `.d.ts` do `@pptsx/ds-kit` embutido (assets/ds-kit), com o caminho relativo.
fn ds_kit_types() -> impl Iterator<Item = (&'static str, &'static str)> {
    crate::js::DS_KIT_FILES.iter().filter(|(rel, _)| rel.ends_with(".d.ts")).copied()
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))
}

/// Grava os `.d.ts` do kit em `<dir>/.pptsx/types/@pptsx/ds-kit/`: o editor resolve
/// `import … from '@pptsx/ds-kit'` pelo mesmo `typeRoots`, sem npm.
fn write_ds_kit(dir: &Path) -> Result<usize, String> {
    let scope = dir.join(DS_KIT_SCOPE_DIR);
    let root = scope.join("ds-kit");
    for (rel, content) in ds_kit_types() {
        write_file(&root.join(rel), content)?;
    }
    write_file(&root.join("package.json"), DS_KIT_PACKAGE)?;
    // O TypeScript trata cada pasta do typeRoots como um pacote de tipos e reclama (TS2688) de uma
    // sem entrada: `typings: null` diz que a pasta do escopo não é um pacote.
    write_file(&scope.join("package.json"), SCOPE_PACKAGE)?;
    let ds = scope.join("ds");
    let sources = || crate::js::DS_FILES.iter().filter(|(rel, _)| *rel != DS_NOT_TYPES);
    for (rel, content) in sources() {
        write_file(&ds.join(rel), content)?;
    }
    write_file(&ds.join("package.json"), DS_PACKAGE)?;
    Ok(ds_kit_types().count() + sources().count())
}

/// Grava os `.d.ts` do pptsx em `<dir>/.pptsx/types/pptsx/` e os do kit em
/// `<dir>/.pptsx/types/@pptsx/ds-kit/`; devolve quantos arquivos.
pub fn write(dir: &Path) -> Result<usize, String> {
    let root = dir.join(TYPES_DIR);
    for (rel, content) in FILES {
        write_file(&root.join(rel), content)?;
    }
    let extra = [
        ("jsx-shim.d.ts", jsx_shim()),
        ("entry.d.ts", ENTRY.to_string()),
        ("package.json", PACKAGE.to_string()),
        ("README.md", format!("Tipos do pptsx {} para o editor (typeRoots do tsconfig.json), gravados por `pptsx-rs init`/`types`. Com o pptsx instalado em node_modules, o editor usa o pacote; esta cópia vale quando ele não está. Não edite: `pptsx-rs types` regrava.\n", env!("CARGO_PKG_VERSION"))),
    ];
    for (name, content) in extra {
        write_file(&root.join(name), &content)?;
    }
    Ok(FILES.len() + write_ds_kit(dir)?)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn jsx_shim_imports_the_core_types_by_package_subpath() {
        let shim = jsx_shim();
        assert!(shim.contains("import type { Child, ElementType, Primitive, SlideElement } from 'pptsx/core/types.ts';"), "{shim}");
        assert!(!shim.contains("'../core/types.ts'"));
        assert!(FILES.iter().any(|(rel, _)| *rel == "core/types.d.ts"));
    }

    /// O arquivo de um import: o próprio (o `@pptsx/ds` vai como fonte), o `.d.ts` dele ou o `index.d.ts` da pasta.
    fn declaration(import: &Path) -> Option<PathBuf> {
        let candidates = [import.to_path_buf(), import.with_extension("").with_extension("d.ts"), import.join("index.d.ts")];
        candidates.iter().filter(|p| p.is_file()).find_map(|p| std::fs::canonicalize(p).ok())
    }

    fn files_in(dir: &Path) -> Vec<PathBuf> {
        let entries = std::fs::read_dir(dir).expect("pasta").flatten().map(|e| e.path());
        entries.flat_map(|p| if p.is_dir() { files_in(&p) } else { vec![std::fs::canonicalize(p).expect("arquivo")] }).collect()
    }

    /// Um `.d.ts` que ninguém importa iria para todo projeto novo sem servir ao editor; um import sem arquivo
    /// viraria `any` calado (o `skipLibCheck` esconde).
    #[test]
    fn every_type_file_is_reached_from_the_package_entry() {
        let dir = std::env::temp_dir().join(format!("pptsx-rs-types-reach-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write(&dir).expect("tipos gravados");
        let core = std::fs::canonicalize(dir.join(TYPES_DIR)).expect("tipos do pptsx");
        let import = regex::Regex::new(r#"(?:from|import)\s*\(?\s*['"](\.{1,2}|pptsx)/([^'"]+)['"]"#).expect("regex fixa");
        // O kit e o DS do binário também podem importar um subcaminho do pptsx.
        let mut pending: Vec<PathBuf> = files_in(&dir.join(DS_KIT_SCOPE_DIR));
        pending.extend(["entry.d.ts", "jsx-shim.d.ts"].map(|name| core.join(name)));
        let mut reached: Vec<PathBuf> = Vec::new();
        while let Some(file) = pending.pop() {
            if reached.contains(&file) {
                continue;
            }
            let text = std::fs::read_to_string(&file).expect("texto");
            for found in import.captures_iter(&text) {
                let from = if &found[1] == "pptsx" { core.clone() } else { file.parent().expect("pasta").join(&found[1]) };
                let target = declaration(&from.join(&found[2]));
                // `pptsx/jsx-runtime` é um módulo declarado no jsx-shim, sem arquivo.
                assert!(target.is_some() || &found[1] == "pptsx", "{}: o import {} não tem arquivo", file.display(), &found[0]);
                pending.extend(target);
            }
            reached.push(file);
        }
        // Só fontes do jsx-shim, que os traz por dentro.
        let sources = ["jsx-runtime.d.ts", "jsx-dev-runtime.d.ts"].map(|name| core.join("jsx").join(name));
        let unused: Vec<PathBuf> = files_in(&core).into_iter().filter(|f| f.to_string_lossy().ends_with(".d.ts") && !reached.contains(f) && !sources.contains(f)).collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(unused.is_empty(), "tipos que ninguém importa: {unused:?}");
    }

    #[test]
    fn writes_the_kit_types_next_to_the_core_types() {
        let dir = std::env::temp_dir().join(format!("pptsx-rs-types-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let written = write(&dir).expect("tipos gravados");
        assert!(written > FILES.len());
        let kit = dir.join(DS_KIT_SCOPE_DIR).join("ds-kit");
        assert!(kit.join("index.d.ts").is_file());
        assert!(kit.join("package.json").is_file());
        let ds = dir.join(DS_KIT_SCOPE_DIR).join("ds");
        assert!(ds.join("index.tsx").is_file() && ds.join("tokens.ts").is_file());
        assert!(!ds.join(DS_NOT_TYPES).exists(), "o deck inicial não é fonte do pacote");
        assert!(std::fs::read_to_string(dir.join(DS_KIT_SCOPE_DIR).join("package.json")).is_ok_and(|s| s.contains("\"typings\": null")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
