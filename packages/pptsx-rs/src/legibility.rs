//! Leitura e uso do espaço no slide posicionado, para o lint (info): corpo pequeno para o destino do deck, slide
//! quase vazio e gráfico pequeno demais para ler. Nada disso é erro (um slide de seção é vazio de propósito), mas
//! só o PNG mostrava, e quem não olha a imagem não via. Puro: posições entram, conselhos saem.

use crate::layout::Placed;
use crate::model::NodeKind;

/// Onde o deck vai ser visto. O corpo mínimo é em pt de um slide de 720 pt de largura (o 16:9 de referência): num
/// `wide` (960 pt) o mesmo texto aparece menor, por isso a régua divide pela escala.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    /// Sala, projetor ou TV: de longe.
    Projector,
    /// Na tela de quem lê (notebook, PDF por e-mail): o padrão.
    Screen,
    /// No celular, o slide inteiro na largura da tela.
    Phone,
}

impl Target {
    pub fn parse(s: &str) -> Option<Target> {
        match s.trim() {
            "projetor" | "projector" => Some(Target::Projector),
            "tela" | "screen" => Some(Target::Screen),
            "celular" | "phone" => Some(Target::Phone),
            _ => None,
        }
    }

    /// Corpo mínimo (pt num slide de 720 pt): projetor 18 (a régua usual de sala); tela 10 (o slide costuma
    /// aparecer maior que 1:1 num notebook, e rótulo de 9–11 pt ali se lê); celular 22 (um slide de 720 pt em
    /// ~390 px de tela vira ~0,54 px por pt).
    fn min_pt(self) -> f32 {
        match self {
            Target::Projector => 18.0,
            Target::Screen => 10.0,
            Target::Phone => 22.0,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Target::Projector => "projetor",
            Target::Screen => "tela",
            Target::Phone => "celular",
        }
    }
}

/// Um achado: código, path do nó (o do slide, quando é do slide inteiro) e mensagem; `value` é o número que o
/// motivou (o menor corpo, em pt), para juntar os slides num achado só.
#[derive(Debug, PartialEq)]
pub struct Advice {
    pub code: &'static str,
    pub path: String,
    pub message: String,
    pub value: f32,
}

/// Menos que isto do slide com conteúdo é "quase vazio".
const SPARSE_COVER: f32 = 0.10;
/// Texto de exibição (pt num slide de 720 pt): um slide com ele (capa, seção, citação, encerramento) é vazio de
/// propósito; o "quase vazio" que vale avisar é o de texto miúdo perdido no slide.
const DISPLAY_PT: f32 = 28.0;
/// Gráfico menor que isto (pt num slide de 720 pt) não se lê: rótulos de 12 pt somem num plot de 60 pt.
const CHART_MIN_W: f32 = 200.0;
const CHART_MIN_H: f32 = 120.0;

fn fmt1(v: f32) -> String {
    let s = format!("{:.1}", v);
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// Os achados de um slide. `placed` é o slide posicionado (a raiz em 0); `scale` é a do tamanho (`ctx.scale`).
/// Sem `target`, o corpo não é conferido (o destino é do autor; um padrão acusaria quase todo rótulo).
pub fn slide_advice(placed: &[Placed], scale: f32, target: Option<Target>, slide_path: &str) -> Vec<Advice> {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let mut out = Vec::new();
    out.extend(target.and_then(|t| small_text(placed, scale, t)));
    out.extend(sparse(placed, scale, slide_path));
    out.extend(placed.iter().filter_map(|p| cramped_chart(p, scale)));
    out
}

fn small_text(placed: &[Placed], scale: f32, target: Target) -> Option<Advice> {
    let min = target.min_pt();
    let mut small: Vec<(f32, &str)> = placed
        .iter()
        .filter_map(|p| {
            let (NodeKind::Text(spec), Some(out)) = (&p.node.kind, &p.text) else { return None };
            let ratio = if spec.size > 0.0 { out.size / spec.size } else { 1.0 };
            let size = spec.runs.iter().filter(|r| !r.text.trim().is_empty()).map(|r| r.size.unwrap_or(spec.size) * ratio).fold(f32::INFINITY, f32::min);
            (size.is_finite() && size / scale < min - 0.05).then_some((size, p.node.label.as_str()))
        })
        .collect();
    if small.is_empty() {
        return None;
    }
    small.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (size, path) = small[0];
    let scaled = if (scale - 1.0).abs() > 0.01 { format!(" (equivale a {} pt num slide de 720 pt)", fmt1(size / scale)) } else { String::new() };
    let count = small.len();
    Some(Advice {
        code: "text-small",
        path: path.to_string(),
        message: format!(
            "{count} {} abaixo de {} pt, o mínimo para {}; o menor tem {} pt{scaled}. Aumente o corpo ou corte o texto. O destino vem de `target` na config (projetor, tela ou celular).",
            if count == 1 { "texto" } else { "textos" },
            fmt1(min),
            target.label(),
            fmt1(size)
        ),
        value: size,
    })
}

/// O `text-small` de vários slides num achado só (um por tamanho): os slides, o menor corpo e onde ele está.
pub fn merge_small(found: &[(usize, Advice)], target: Target, scale: f32) -> Option<(usize, Advice)> {
    let (slide, smallest) = found.iter().filter(|(_, a)| a.code == "text-small").min_by(|a, b| a.1.value.total_cmp(&b.1.value))?;
    let slides: Vec<String> = found.iter().filter(|(_, a)| a.code == "text-small").map(|(s, _)| s.to_string()).collect();
    let scaled = if (scale - 1.0).abs() > 0.01 { format!(" (equivale a {} pt num slide de 720 pt)", fmt1(smallest.value / scale)) } else { String::new() };
    Some((*slide, Advice {
        code: "text-small",
        path: smallest.path.clone(),
        message: format!(
            "Texto abaixo de {} pt, o mínimo para {}, {} {}; o menor tem {} pt{scaled}, no slide {slide}. Aumente o corpo ou corte o texto (a régua vem de `target`: projetor 18, tela 10, celular 22).",
            fmt1(target.min_pt()),
            target.label(),
            if slides.len() == 1 { "no slide" } else { "nos slides" },
            slides.join(", "),
            fmt1(smallest.value)
        ),
        value: smallest.value,
    }))
}

/// Área que o nó ocupa com conteúdo visível: o texto pela caixa das linhas, imagem/gráfico/tabela/ícone pela caixa,
/// caixa e forma só quando pintam (um cartão).
fn content_area(p: &Placed) -> f32 {
    match &p.node.kind {
        NodeKind::Text(_) => p.text.as_ref().map_or(0.0, |t| t.laid.width.min(p.frame.w) * t.laid.height.min(p.frame.h)),
        NodeKind::Image(_) | NodeKind::Chart(_) | NodeKind::Table(_) | NodeKind::Icon(_) | NodeKind::Path(_) => p.frame.w * p.frame.h,
        NodeKind::Container | NodeKind::Shape(_) => {
            let painted = p.node.paint.fill.is_some_and(|c| c.a > 0.0) || p.node.paint.background_image.is_some() || p.node.paint.gradient.is_some();
            if painted { p.frame.w * p.frame.h } else { 0.0 }
        }
    }
}

fn sparse(placed: &[Placed], scale: f32, slide_path: &str) -> Option<Advice> {
    let root = placed.first()?;
    let display = placed.iter().any(|p| p.text.as_ref().is_some_and(|t| t.size / scale >= DISPLAY_PT));
    if display {
        return None;
    }
    let total = root.frame.w * root.frame.h;
    // Fundo de imagem ou degradê no slide: a imagem é o conteúdo.
    if total <= 0.0 || root.node.paint.background_image.is_some() || root.node.paint.gradient.is_some() {
        return None;
    }
    // Soma das áreas (sobreposição conta duas vezes: erra para o lado de não avisar).
    let covered: f32 = placed[1..].iter().map(content_area).sum::<f32>().min(total);
    let share = covered / total;
    (share < SPARSE_COVER).then(|| Advice {
        code: "slide-sparse",
        path: slide_path.to_string(),
        value: share,
        message: format!(
            "O conteúdo ocupa {}% do slide. Se não é um slide de respiro de propósito (seção, citação, encerramento), aumente o corpo, junte com o slide vizinho ou use o espaço (um número grande, uma imagem).",
            (share * 100.0).round()
        ),
    })
}

fn cramped_chart(p: &Placed, scale: f32) -> Option<Advice> {
    let NodeKind::Chart(_) = &p.node.kind else { return None };
    let (w, h) = (p.frame.w / scale, p.frame.h / scale);
    (w < CHART_MIN_W || h < CHART_MIN_H).then(|| Advice {
        code: "chart-cramped",
        path: p.node.label.clone(),
        value: w.min(h),
        message: format!(
            "Gráfico de {} × {} pt (num slide de 720 pt): pequeno para os rótulos e o eixo se lerem (mínimo ~{} × {}). Dê mais espaço a ele (flex={{1}}, menos colunas) ou troque por um número grande.",
            fmt1(w),
            fmt1(h),
            CHART_MIN_W,
            CHART_MIN_H
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_parse_in_portuguese_and_english() {
        assert_eq!(Target::parse("projetor"), Some(Target::Projector));
        assert_eq!(Target::parse("phone"), Some(Target::Phone));
        assert_eq!(Target::parse("tv"), None);
        assert!(Target::Phone.min_pt() > Target::Projector.min_pt() && Target::Projector.min_pt() > Target::Screen.min_pt());
    }

    #[test]
    fn numbers_read_with_a_comma() {
        assert_eq!(fmt1(12.0), "12");
        assert_eq!(fmt1(10.54), "10,5");
    }
}
