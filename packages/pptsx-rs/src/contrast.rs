//! `contrast-low`: o texto e a cor pintada atrás dele abaixo do WCAG AA. Lê o slide posicionado na ordem de
//! pintura: o fundo de um texto é o que pintou antes dele e cobre o seu centro. Fundo de imagem ou degradê fica
//! de fora (não há uma cor só para medir), e o mesmo vale para um vetor (Icon, Path, forma que não é retângulo
//! nem elipse) que cobre o texto sem contê-lo: ele pinta só parte da caixa. Puro: posições entram, diagnósticos
//! saem.
//!
//! Dois degraus: abaixo de 3:1 (o mínimo do AA até para texto grande) é warning, porque custa ler; entre 3:1 e
//! 4,5:1 num texto comum é info, porque reprova no AA mas se lê (o tom da marca sobre branco, quase sempre).

use crate::css::Rgba;
use crate::diag::{Data, Diag, Level, fmt};
use crate::layout::Placed;
use crate::model::NodeKind;

/// WCAG 2.x AA: 4,5:1 no texto comum; 3:1 no grande (≥ 18 pt, ou ≥ 14 pt em negrito).
const AA_TEXT: f32 = 4.5;
const AA_LARGE: f32 = 3.0;
const LARGE_PT: f32 = 18.0;
const LARGE_BOLD_PT: f32 = 14.0;
const BOLD: u16 = 700;
/// Alfa a partir do qual a camada esconde o que está atrás.
const OPAQUE: f32 = 0.999;

/// O que pinta atrás do texto: uma cor medível, ou algo sem cor única (imagem, degradê).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Backdrop {
    Solid(Rgba),
    Unknown,
}

/// `fg` com alfa sobre `bg` opaco.
fn over(fg: Rgba, bg: Rgba) -> Rgba {
    let a = fg.a.clamp(0.0, 1.0);
    let mix = |f: u8, b: u8| (f32::from(f) * a + f32::from(b) * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
    Rgba { r: mix(fg.r, bg.r), g: mix(fg.g, bg.g), b: mix(fg.b, bg.b), a: 1.0 }
}

/// Quanto o nó cobre no ponto do texto.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Coverage {
    /// Pinta a área toda ali (caixa, retângulo, elipse no ponto, a forma que contém o texto).
    Full,
    /// Pinta parte (vetor que passa por trás): não há uma cor só para medir.
    Partial,
    None,
}

/// Parte da caixa do texto que um nó precisa cobrir para ser o fundo dela; menos que isso (um ponto, um selo sob
/// o centro), o fundo varia dentro da caixa.
const MIN_COVER: f32 = 0.5;

/// Fração da caixa `t` dentro de `f`.
fn overlap(f: crate::layout::Frame, t: crate::layout::Frame) -> f32 {
    let w = (f.x + f.w).min(t.x + t.w) - f.x.max(t.x);
    let h = (f.y + f.h).min(t.y + t.h) - f.y.max(t.y);
    if w <= 0.0 || h <= 0.0 || t.w <= 0.0 || t.h <= 0.0 { 0.0 } else { (w * h) / (t.w * t.h) }
}

/// O que o nó pinta no centro do texto. `text` é o texto: um nó que o contém (uma forma com o texto dentro) é o
/// fundo dele, qualquer que seja o desenho; um que só passa por baixo precisa cobrir a maior parte da caixa.
fn coverage(p: &Placed, x: f32, y: f32, text: &Placed) -> Coverage {
    let f = p.frame;
    if x < f.x || y < f.y || x > f.x + f.w || y > f.y + f.h {
        return Coverage::None;
    }
    let contains_text = text.node.label.starts_with(&format!("{} > ", p.node.label));
    if !contains_text && overlap(f, text.frame) < MIN_COVER {
        return Coverage::Partial;
    }
    match &p.node.kind {
        NodeKind::Shape(s) if s.line => Coverage::None,
        NodeKind::Shape(_) if contains_text => Coverage::Full,
        NodeKind::Shape(s) if s.prst == "ellipse" => {
            let (rx, ry) = (f.w / 2.0, f.h / 2.0);
            let (dx, dy) = ((x - f.x - rx) / rx.max(f32::EPSILON), (y - f.y - ry) / ry.max(f32::EPSILON));
            if dx * dx + dy * dy <= 1.0 { Coverage::Full } else { Coverage::None }
        }
        NodeKind::Shape(s) if matches!(s.prst, "rect" | "roundRect") => Coverage::Full,
        NodeKind::Shape(_) | NodeKind::Path(_) | NodeKind::Icon(_) => Coverage::Partial,
        NodeKind::Container | NodeKind::Text(_) | NodeKind::Image(_) => Coverage::Full,
        NodeKind::Table(_) | NodeKind::Chart(_) => Coverage::None,
    }
}

/// A camada que o nó pinta atrás de um texto: cor (com a opacidade efetiva), sem cor única, ou nada.
fn layer_of(p: &Placed) -> Option<Backdrop> {
    if p.node.paint.background_image.is_some() || p.node.paint.gradient.is_some() || matches!(p.node.kind, NodeKind::Image(_)) {
        return Some(Backdrop::Unknown);
    }
    let fill = p.node.paint.fill?;
    let alpha = fill.a * p.effects.opacity;
    (alpha > 0.0).then_some(Backdrop::Solid(fill.with_alpha(alpha)))
}

/// O fundo atrás do texto `i` (índice na ordem de pintura), descendo pelas camadas até uma opaca; `base` é o
/// fundo do slide.
fn backdrop_of(placed: &[Placed], i: usize, base: Backdrop) -> Backdrop {
    let p = &placed[i];
    let (x, y) = (p.frame.x + p.frame.w / 2.0, p.frame.y + p.frame.h / 2.0);
    // Do mais alto ao mais baixo: a própria caixa do texto, depois quem pintou antes (a raiz é o slide: `base`).
    let own = std::iter::once(p).filter_map(layer_of);
    let below = placed[1..i].iter().rev().filter_map(|q| match coverage(q, x, y, p) {
        Coverage::Full => layer_of(q),
        // Um vetor (a cor do Icon nem passa pelo `fill`) ou um nó pequeno por trás do texto: o fundo varia dentro
        // da caixa. Sem pintura nenhuma (uma caixa só de layout), não muda nada.
        Coverage::Partial if matches!(q.node.kind, NodeKind::Icon(_) | NodeKind::Path(_)) => Some(Backdrop::Unknown),
        Coverage::Partial => layer_of(q).map(|_| Backdrop::Unknown),
        Coverage::None => None,
    });
    let mut translucent: Vec<Rgba> = Vec::new();
    let mut bottom = base;
    for layer in own.chain(below) {
        match layer {
            Backdrop::Unknown => return Backdrop::Unknown,
            Backdrop::Solid(c) if c.a >= OPAQUE => {
                bottom = Backdrop::Solid(c.with_alpha(1.0));
                break;
            }
            Backdrop::Solid(c) => translucent.push(c),
        }
    }
    match bottom {
        Backdrop::Unknown => Backdrop::Unknown,
        Backdrop::Solid(b) => Backdrop::Solid(translucent.iter().rev().fold(b, |acc, c| over(*c, acc))),
    }
}

/// Branco: o `bg1` do tema padrão, fundo de um slide sem cor própria.
const WHITE: Rgba = Rgba { r: 255, g: 255, b: 255, a: 1.0 };

/// O fundo do slide: o dele, senão o do layout (`defineLayout`), senão o `bg1` do tema (`light1`), branco
/// por padrão. Imagem ou degradê não têm uma cor só.
pub fn slide_base(slide: &crate::model::SlideSpec, theme: Option<&crate::config::Theme>) -> Backdrop {
    if slide.background_image.is_some() || slide.background_gradient.is_some() {
        return Backdrop::Unknown;
    }
    if let Some(c) = slide.background {
        return Backdrop::Solid(c.with_alpha(1.0));
    }
    match slide.layout.as_ref().and_then(|l| l.background.as_ref()) {
        Some(crate::model::LayoutBackground::Color(c)) => return Backdrop::Solid(c.with_alpha(1.0)),
        Some(crate::model::LayoutBackground::Image(_)) => return Backdrop::Unknown,
        None => {}
    }
    let light1 = theme.and_then(|t| t.colors.iter().find(|(slot, _)| slot == "light1")).and_then(|(_, hex)| crate::css::parse_color(&format!("#{hex}")));
    Backdrop::Solid(light1.unwrap_or(WHITE))
}

/// O mínimo do AA para um trecho deste corpo e peso.
fn required_ratio(size: f32, weight: u16) -> f32 {
    if size >= LARGE_PT || (size >= LARGE_BOLD_PT && weight >= BOLD) { AA_LARGE } else { AA_TEXT }
}

/// `contrast-low` de cada texto do slide (um por nó: o pior trecho). `placed` na ordem de pintura.
pub fn diagnostics(placed: &[Placed], base: Backdrop, slide: usize) -> Vec<Diag> {
    (1..placed.len()).filter_map(|i| text_contrast(placed, i, base, slide)).collect()
}

fn text_contrast(placed: &[Placed], i: usize, base: Backdrop, slide: usize) -> Option<Diag> {
    let p = &placed[i];
    let (NodeKind::Text(spec), Some(out)) = (&p.node.kind, &p.text) else { return None };
    let Backdrop::Solid(bg) = backdrop_of(placed, i, base) else { return None };
    let scale = if spec.size > 0.0 { out.size / spec.size } else { 1.0 };
    // O pior trecho visível: menor razão em relação ao mínimo que vale para ele.
    let worst = spec
        .runs
        .iter()
        .filter(|r| !r.text.trim().is_empty())
        .map(|r| {
            let color = over(r.color.with_alpha(r.color.a * p.effects.opacity), bg);
            let size = r.size.unwrap_or(spec.size) * scale;
            let ratio = crate::objects::contrast_ratio(color, bg);
            (ratio, required_ratio(size, r.weight), color, size)
        })
        .filter(|(ratio, required, ..)| ratio < required)
        .min_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1)))?;
    let (ratio, required, color, size) = worst;
    let kind = if required < AA_TEXT { "grande" } else { "comum" };
    // Abaixo de 3:1 custa ler em qualquer corpo; entre 3:1 e 4,5:1 (texto comum) reprova no AA mas se lê.
    let level = if ratio < AA_LARGE { Level::Warn } else { Level::Info };
    Some(
        Diag::new(level, "contrast-low", slide, p.node.label.clone(), format!(
            "Contraste de {}:1 entre o texto (#{}) e o fundo atrás dele (#{}), abaixo do mínimo de {}:1 do WCAG AA para texto {kind} ({} pt). Escureça o texto ou clareie o fundo (ou o contrário); texto grande (18 pt, ou 14 pt em negrito) pede 3:1.",
            fmt_ratio(ratio),
            color.hex(),
            bg.hex(),
            fmt_ratio(required),
            fmt(f64::from(size))
        ))
        .with("ratio", Data::Num(round2(ratio)))
        .with("required", Data::Num(f64::from(required)))
        .with("color", Data::Str(format!("#{}", color.hex())))
        .with("background", Data::Str(format!("#{}", bg.hex()))),
    )
}

fn round2(v: f32) -> f64 {
    (f64::from(v) * 100.0).round() / 100.0
}

/// "4,5" e não "4.50": a razão como se lê (uma ou duas casas, vírgula).
fn fmt_ratio(v: f32) -> String {
    let s = format!("{:.2}", round2(v));
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(r: u8, g: u8, b: u8, a: f32) -> Rgba {
        Rgba { r, g, b, a }
    }

    #[test]
    fn large_text_needs_three_and_body_text_four_and_a_half() {
        assert_eq!(required_ratio(16.0, 400), AA_TEXT);
        assert_eq!(required_ratio(18.0, 400), AA_LARGE);
        assert_eq!(required_ratio(14.0, 700), AA_LARGE);
        assert_eq!(required_ratio(14.0, 600), AA_TEXT);
    }

    #[test]
    fn translucent_color_is_mixed_over_the_background() {
        let mixed = over(c(0, 0, 0, 0.5), c(255, 255, 255, 1.0));
        assert_eq!((mixed.r, mixed.g, mixed.b), (128, 128, 128));
        assert_eq!(over(c(10, 20, 30, 1.0), c(255, 255, 255, 1.0)), c(10, 20, 30, 1.0));
    }

    #[test]
    fn ratio_reads_with_a_comma() {
        assert_eq!(fmt_ratio(4.5), "4,5");
        assert_eq!(fmt_ratio(21.0), "21");
        assert_eq!(fmt_ratio(1.07), "1,07");
    }
}
