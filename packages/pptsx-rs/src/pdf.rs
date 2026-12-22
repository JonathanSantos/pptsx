//! PDF do deck: uma página por slide, vetorial, a partir do mesmo SVG da prévia (o que o PNG mostra, o PDF
//! mostra). Lê a árvore que o `usvg` (o do resvg, já no binário) monta e escreve com o `pdf-writer`, sem um
//! segundo `usvg` nem rasterizar a página. O texto do preview já é contorno de glifo: sai nítido em qualquer zoom,
//! mas não é selecionável. Imagem JPEG vai como está (DCT); as outras viram RGB + alfa comprimidos.
//!
//! Cobre o que a prévia desenha: grupos (transformação, opacidade, recorte), caminhos com cor sólida ou degradê
//! (linear e radial) e traço, e imagens. Máscara e padrão não aparecem na prévia; se aparecerem, o conteúdo sai
//! sem eles.

use std::collections::HashMap;
use std::io::Write;

use pdf_writer::types::{FunctionShadingType, LineCapStyle, LineJoinStyle};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, TextStr};
use resvg::tiny_skia::{PathSegment, Transform};
use resvg::usvg::{self, Group, ImageKind, Node, Paint};

/// Alfa arredondado para casar estados gráficos iguais (1/1000 é invisível a olho).
fn alpha_key(a: f32) -> u16 {
    (a.clamp(0.0, 1.0) * 1000.0).round() as u16
}

fn matrix(t: Transform) -> [f32; 6] {
    [t.sx, t.ky, t.kx, t.sy, t.tx, t.ty]
}

fn is_identity(t: Transform) -> bool {
    t == Transform::identity()
}

fn rgb(c: usvg::Color) -> [f32; 3] {
    [f32::from(c.red) / 255.0, f32::from(c.green) / 255.0, f32::from(c.blue) / 255.0]
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = e.write_all(data);
    e.finish().unwrap_or_default()
}

/// Componentes de cor de um JPEG (1 cinza, 3 RGB/YCbCr, 4 CMYK), pelo marcador SOF; None se não achar.
fn jpeg_components(data: &[u8]) -> Option<u8> {
    let mut i = 2;
    while i + 9 < data.len() {
        if data[i] != 0xFF {
            return None;
        }
        let marker = data[i + 1];
        let len = usize::from(u16::from_be_bytes([data[i + 2], data[i + 3]]));
        // SOF0–SOF15, menos DHT (C4), JPG (C8) e DAC (CC).
        if (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            return data.get(i + 9).copied();
        }
        i += 2 + len;
    }
    None
}

/// Uma página em construção: o conteúdo e os recursos que ele usa (nome no conteúdo → objeto do arquivo).
struct Page {
    content: Content,
    states: Vec<(String, Ref)>,
    shadings: Vec<(String, Ref)>,
    images: Vec<(String, Ref)>,
}

/// O documento: os objetos escritos e os caches de estado gráfico por alfa.
struct Writer {
    pdf: Pdf,
    next: i32,
    alphas: HashMap<u16, Ref>,
    skipped: Vec<&'static str>,
}

impl Writer {
    fn alloc(&mut self) -> Ref {
        self.next += 1;
        Ref::new(self.next)
    }

    /// Estado gráfico com este alfa (preenchimento e traço), criado uma vez por documento.
    fn alpha(&mut self, page: &mut Page, a: f32) {
        let key = alpha_key(a);
        let id = match self.alphas.get(&key) {
            Some(id) => *id,
            None => {
                let id = self.alloc();
                let value = f32::from(key) / 1000.0;
                self.pdf.ext_graphics(id).non_stroking_alpha(value).stroking_alpha(value);
                self.alphas.insert(key, id);
                id
            }
        };
        let name = format!("A{key}");
        if !page.states.iter().any(|(n, _)| *n == name) {
            page.states.push((name.clone(), id));
        }
        page.content.set_parameters(Name(name.as_bytes()));
    }

    fn group(&mut self, page: &mut Page, g: &Group, alpha: f32) {
        let alpha = alpha * g.opacity().get();
        page.content.save_state();
        if !is_identity(g.transform()) {
            page.content.transform(matrix(g.transform()));
        }
        if let Some(clip) = g.clip_path() {
            clip_with(&mut page.content, clip.root(), clip.transform());
        }
        if g.mask().is_some() {
            self.skipped.push("máscara");
        }
        for child in g.children() {
            match child {
                Node::Group(inner) => self.group(page, inner, alpha),
                Node::Path(p) => self.path(page, p, alpha),
                Node::Image(img) => self.image(page, img, alpha),
                Node::Text(t) => self.group(page, t.flattened(), alpha),
            }
        }
        page.content.restore_state();
    }

    fn path(&mut self, page: &mut Page, p: &usvg::Path, alpha: f32) {
        if !p.is_visible() {
            return;
        }
        if let Some(fill) = p.fill() {
            let even_odd = fill.rule() == usvg::FillRule::EvenOdd;
            let a = alpha * fill.opacity().get();
            match fill.paint() {
                Paint::Color(c) => {
                    page.content.save_state();
                    self.alpha(page, a);
                    let [r, g, b] = rgb(*c);
                    page.content.set_fill_rgb(r, g, b);
                    trace(&mut page.content, p.data());
                    if even_odd { page.content.fill_even_odd() } else { page.content.fill_nonzero() };
                    page.content.restore_state();
                }
                Paint::LinearGradient(_) | Paint::RadialGradient(_) => self.gradient(page, p, fill.paint(), even_odd, a),
                Paint::Pattern(_) => self.skipped.push("padrão"),
            }
        }
        if let Some(stroke) = p.stroke() {
            let a = alpha * stroke.opacity().get();
            // Traço em degradê não aparece na prévia; se vier, sai na cor do 1º ponto.
            let color = match stroke.paint() {
                Paint::Color(c) => Some(*c),
                Paint::LinearGradient(g) => g.stops().first().map(|s| s.color()),
                Paint::RadialGradient(g) => g.stops().first().map(|s| s.color()),
                Paint::Pattern(_) => None,
            };
            let Some(color) = color else { return };
            let c = &mut page.content;
            c.save_state();
            self.alpha(page, a);
            let c = &mut page.content;
            let [r, g, b] = rgb(color);
            c.set_stroke_rgb(r, g, b);
            c.set_line_width(stroke.width().get());
            c.set_line_cap(match stroke.linecap() {
                usvg::LineCap::Butt => LineCapStyle::ButtCap,
                usvg::LineCap::Round => LineCapStyle::RoundCap,
                usvg::LineCap::Square => LineCapStyle::ProjectingSquareCap,
            });
            c.set_line_join(match stroke.linejoin() {
                usvg::LineJoin::Round => LineJoinStyle::RoundJoin,
                usvg::LineJoin::Bevel => LineJoinStyle::BevelJoin,
                usvg::LineJoin::Miter | usvg::LineJoin::MiterClip => LineJoinStyle::MiterJoin,
            });
            c.set_miter_limit(stroke.miterlimit().get());
            if let Some(dash) = stroke.dasharray() {
                c.set_dash_pattern(dash.iter().copied(), stroke.dashoffset());
            }
            trace(c, p.data());
            c.stroke();
            c.restore_state();
        }
    }

    /// Degradê: recorta pelo caminho e pinta a sombra (shading) no espaço do degradê. A opacidade por parada não
    /// passa (a prévia só faz degradê de cores opacas).
    fn gradient(&mut self, page: &mut Page, p: &usvg::Path, paint: &Paint, even_odd: bool, alpha: f32) {
        let (stops, transform, kind, coords): (&[usvg::Stop], Transform, FunctionShadingType, Vec<f32>) = match paint {
            Paint::LinearGradient(g) => (g.stops(), g.transform(), FunctionShadingType::Axial, vec![g.x1(), g.y1(), g.x2(), g.y2()]),
            Paint::RadialGradient(g) => (g.stops(), g.transform(), FunctionShadingType::Radial, vec![g.fx(), g.fy(), 0.0, g.cx(), g.cy(), g.r().get()]),
            _ => return,
        };
        let Some(function) = self.stops_function(stops) else { return };
        let id = self.alloc();
        let mut shading = self.pdf.function_shading(id);
        shading.shading_type(kind);
        shading.color_space().device_rgb();
        shading.coords(coords);
        shading.function(function);
        shading.extend([true, true]);
        shading.finish();
        let name = format!("S{}", page.shadings.len());
        page.shadings.push((name.clone(), id));
        page.content.save_state();
        self.alpha(page, alpha);
        let c = &mut page.content;
        trace(c, p.data());
        if even_odd { c.clip_even_odd() } else { c.clip_nonzero() };
        c.end_path();
        if !is_identity(transform) {
            c.transform(matrix(transform));
        }
        c.shading(Name(name.as_bytes()));
        c.restore_state();
    }

    /// A função de cor das paradas: exponencial (2 paradas) ou costurada (mais).
    fn stops_function(&mut self, stops: &[usvg::Stop]) -> Option<Ref> {
        let colors: Vec<(f32, [f32; 3])> = stops.iter().map(|s| (s.offset().get(), rgb(s.color()))).collect();
        let first = *colors.first()?;
        if colors.len() == 1 {
            return Some(self.exponential(first.1, first.1));
        }
        let pieces: Vec<Ref> = colors.windows(2).map(|w| self.exponential(w[0].1, w[1].1)).collect();
        if pieces.len() == 1 {
            return pieces.first().copied();
        }
        let id = self.alloc();
        let bounds: Vec<f32> = colors[1..colors.len() - 1].iter().map(|(o, _)| *o).collect();
        let encode: Vec<f32> = pieces.iter().flat_map(|_| [0.0, 1.0]).collect();
        self.pdf.stitching_function(id).domain([0.0, 1.0]).functions(pieces).bounds(bounds).encode(encode);
        Some(id)
    }

    fn exponential(&mut self, from: [f32; 3], to: [f32; 3]) -> Ref {
        let id = self.alloc();
        self.pdf.exponential_function(id).domain([0.0, 1.0]).c0(from).c1(to).n(1.0);
        id
    }

    fn image(&mut self, page: &mut Page, img: &usvg::Image, alpha: f32) {
        if !img.is_visible() {
            return;
        }
        let Some(id) = self.image_object(img.kind()) else {
            self.skipped.push("imagem não lida");
            return;
        };
        let name = format!("I{}", page.images.len());
        page.images.push((name.clone(), id));
        let size = img.size();
        page.content.save_state();
        self.alpha(page, alpha);
        // A imagem do PDF ocupa o quadrado unitário com a 1ª linha em cima; aqui o y cresce para baixo.
        page.content.transform([size.width(), 0.0, 0.0, -size.height(), 0.0, size.height()]);
        page.content.x_object(Name(name.as_bytes()));
        page.content.restore_state();
    }

    /// O objeto de imagem: JPEG RGB/cinza vai como está; o resto é decodificado (pelo próprio resvg) em RGB + alfa.
    fn image_object(&mut self, kind: &ImageKind) -> Option<Ref> {
        if let ImageKind::JPEG(data) = kind
            && let Some(components @ (1 | 3)) = jpeg_components(data)
        {
            let size = imagesize::blob_size(data).ok()?;
            let id = self.alloc();
            let mut x = self.pdf.image_xobject(id, data);
            x.filter(Filter::DctDecode);
            x.width(size.width as i32);
            x.height(size.height as i32);
            if components == 1 { x.color_space().device_gray() } else { x.color_space().device_rgb() };
            x.bits_per_component(8);
            x.finish();
            return Some(id);
        }
        let pixmap = decode(kind)?;
        let (w, h) = (pixmap.width(), pixmap.height());
        let mut color = Vec::with_capacity((w * h * 3) as usize);
        let mut alpha = Vec::with_capacity((w * h) as usize);
        for px in pixmap.pixels() {
            let c = px.demultiply();
            color.extend_from_slice(&[c.red(), c.green(), c.blue()]);
            alpha.push(c.alpha());
        }
        let opaque = alpha.iter().all(|a| *a == 255);
        let mask = (!opaque).then(|| {
            let id = self.alloc();
            let data = deflate(&alpha);
            let mut x = self.pdf.image_xobject(id, &data);
            x.filter(Filter::FlateDecode);
            x.width(w as i32);
            x.height(h as i32);
            x.bits_per_component(8);
            x.color_space().device_gray();
            x.finish();
            id
        });
        let id = self.alloc();
        let data = deflate(&color);
        let mut x = self.pdf.image_xobject(id, &data);
        x.filter(Filter::FlateDecode);
        x.width(w as i32);
        x.height(h as i32);
        x.bits_per_component(8);
        x.color_space().device_rgb();
        if let Some(m) = mask {
            x.s_mask(m);
        }
        x.finish();
        Some(id)
    }
}

/// Decodifica uma imagem raster pelo próprio resvg (PNG, JPEG, GIF, WebP): um SVG só com ela, no tamanho natural.
fn decode(kind: &ImageKind) -> Option<resvg::tiny_skia::Pixmap> {
    let (mime, data) = match kind {
        ImageKind::PNG(d) => ("image/png", d),
        ImageKind::JPEG(d) => ("image/jpeg", d),
        ImageKind::GIF(d) => ("image/gif", d),
        ImageKind::WEBP(d) => ("image/webp", d),
        ImageKind::SVG(_) => return None,
    };
    let size = imagesize::blob_size(data).ok()?;
    let (w, h) = (u32::try_from(size.width).ok()?, u32::try_from(size.height).ok()?);
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\"><image width=\"{w}\" height=\"{h}\" preserveAspectRatio=\"none\" href=\"data:{mime};base64,{}\"/></svg>", crate::preview::base64(data));
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
    Some(pixmap)
}

/// O caminho no conteúdo (quadráticas viram cúbicas).
fn trace(c: &mut Content, path: &resvg::tiny_skia::Path) {
    let mut last = (0.0, 0.0);
    for seg in path.segments() {
        match seg {
            PathSegment::MoveTo(p) => {
                c.move_to(p.x, p.y);
                last = (p.x, p.y);
            }
            PathSegment::LineTo(p) => {
                c.line_to(p.x, p.y);
                last = (p.x, p.y);
            }
            PathSegment::QuadTo(q, p) => {
                let (c1x, c1y) = (last.0 + 2.0 / 3.0 * (q.x - last.0), last.1 + 2.0 / 3.0 * (q.y - last.1));
                let (c2x, c2y) = (p.x + 2.0 / 3.0 * (q.x - p.x), p.y + 2.0 / 3.0 * (q.y - p.y));
                c.cubic_to(c1x, c1y, c2x, c2y, p.x, p.y);
                last = (p.x, p.y);
            }
            PathSegment::CubicTo(c1, c2, p) => {
                c.cubic_to(c1.x, c1.y, c2.x, c2.y, p.x, p.y);
                last = (p.x, p.y);
            }
            PathSegment::Close => {
                c.close_path();
            }
        }
    }
}

/// Recorte: a união dos caminhos do clipPath (com as transformações dele já aplicadas), como um caminho só.
fn clip_with(c: &mut Content, root: &Group, transform: Transform) {
    fn collect(g: &Group, t: Transform, c: &mut Content, any: &mut bool) {
        let t = t.pre_concat(g.transform());
        for child in g.children() {
            match child {
                Node::Path(p) => {
                    if let Some(path) = p.data().clone().transform(t) {
                        trace(c, &path);
                        *any = true;
                    }
                }
                Node::Group(inner) => collect(inner, t, c, any),
                _ => {}
            }
        }
    }
    let mut any = false;
    collect(root, transform, c, &mut any);
    if !any {
        // Recorte vazio esconde tudo, como no SVG.
        c.rect(0.0, 0.0, 0.0, 0.0);
    }
    c.clip_nonzero();
    c.end_path();
}

/// O PDF do deck: uma página por SVG de slide (largura e altura em pt). Devolve os bytes e o que ficou de fora
/// (máscara, padrão, imagem não lida), para avisar.
pub fn write(slides: &[String], title: &str) -> Result<(Vec<u8>, Vec<&'static str>), String> {
    let mut w = Writer { pdf: Pdf::new(), next: 0, alphas: HashMap::new(), skipped: Vec::new() };
    let catalog = w.alloc();
    let tree_id = w.alloc();
    let info = w.alloc();
    let mut page_ids: Vec<Ref> = Vec::new();
    for svg in slides {
        let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).map_err(|e| format!("SVG do slide {}: {e}", page_ids.len() + 1))?;
        let (width, height) = (tree.size().width(), tree.size().height());
        let mut page = Page { content: Content::new(), states: Vec::new(), shadings: Vec::new(), images: Vec::new() };
        // O SVG tem o y para baixo; o PDF, para cima.
        page.content.transform([1.0, 0.0, 0.0, -1.0, 0.0, height]);
        w.group(&mut page, tree.root(), 1.0);
        let page_id = w.alloc();
        let content_id = w.alloc();
        let data = deflate(&page.content.finish().into_vec());
        w.pdf.stream(content_id, &data).filter(Filter::FlateDecode);
        let mut p = w.pdf.page(page_id);
        p.media_box(Rect::new(0.0, 0.0, width, height));
        p.parent(tree_id);
        p.contents(content_id);
        let mut resources = p.resources();
        resources.ext_g_states().pairs(page.states.iter().map(|(n, id)| (Name(n.as_bytes()), *id)));
        resources.shadings().pairs(page.shadings.iter().map(|(n, id)| (Name(n.as_bytes()), *id)));
        resources.x_objects().pairs(page.images.iter().map(|(n, id)| (Name(n.as_bytes()), *id)));
        resources.finish();
        p.finish();
        page_ids.push(page_id);
    }
    w.pdf.catalog(catalog).pages(tree_id);
    let count = page_ids.len() as i32;
    w.pdf.pages(tree_id).kids(page_ids).count(count);
    w.pdf.document_info(info).title(TextStr(title)).producer(TextStr(concat!("pptsx-rs ", env!("CARGO_PKG_VERSION"))));
    let mut skipped = w.skipped;
    skipped.sort_unstable();
    skipped.dedup();
    Ok((w.pdf.finish(), skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jpeg_components_come_from_the_frame_header() {
        // SOI, APP0 de 16 bytes, SOF0 com 3 componentes.
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
        jpeg.extend_from_slice(&[0; 14]);
        jpeg.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08, 0x00, 0x10, 0x00, 0x10, 0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(jpeg_components(&jpeg), Some(3));
        assert_eq!(jpeg_components(&[0xFF, 0xD8, 0x00]), None);
    }

    #[test]
    fn one_page_per_slide_with_the_slide_size() {
        let svg = |fill: &str| format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"405\"><rect width=\"720\" height=\"405\" fill=\"{fill}\"/><rect x=\"10\" y=\"10\" width=\"100\" height=\"50\" fill=\"#FF0000\" opacity=\"0.5\"/></svg>");
        let (bytes, skipped) = write(&[svg("#FFFFFF"), svg("#000000")], "Deck").expect("pdf");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-"), "cabeçalho");
        assert_eq!(text.matches("/Type /Page\n").count() + text.matches("/Type /Page ").count() + text.matches("/Type /Page/").count(), 2, "duas páginas");
        assert!(text.contains("/MediaBox [0 0 720 405]"), "tamanho do slide em pt");
        assert!(text.contains("/ca 0.5"), "opacidade vira estado gráfico");
        assert!(skipped.is_empty());
    }
}
