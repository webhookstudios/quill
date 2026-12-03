//! WordArt: Insert › WordArt, Home › Font › Text Effects, and Shape Format › WordArt Styles (our
//! own styles in theme colours, text fill, text outline, Transform).
//!
//! Text effects are run properties ([`quill_doc::wordart::TextEffects`]); a Transform is the
//! text warp of a shape ([`quill_doc::wordart::TextWarp`]). With a shape selected, or the
//! caret in a text box, the effects apply to the whole box's text, as WordArt is formatted.

use quill_doc::effects::{Glow, Shadow};
use quill_doc::para::{Anchor, Float, FloatAlign, InlineObject, OBJ, ShapeKind, Wrap};
use quill_doc::props::{CharProps, Rgb};
use quill_doc::wordart::{GradStop, Reflection, TextEffects, TextFill, TextOutline, TextWarp, art_style};
use quill_doc::{Paragraph, PartKind, Pos, StoryRef, para_block};
use serde_json::{Value, json};

use super::sel_result;
use crate::{CmdError, CmdResult, CommandSpec, Selection, Session, p};

const EFFECT_PARAMS: &str = r#"{"style"?: "solid"|"outlined"|"hollow"|"gradient"|"shadowed"|"glowing"|"reflected"|"sunset"|"sticker"|"pop"|"neon"|"chrome", "clear"?: bool, "fill"?: "RRGGBB"|"none" (hollow)|{"color": "RRGGBB", "transparency"?: %}|{"gradient": ["RRGGBB", …], "angle"?: deg}|null (the run's color), "outline"?: "RRGGBB"|"none"|{"color"?: "RRGGBB"|null, "width"?: pt, "transparency"?: %}|null, "shadow"?: preset|{"color"?, "transparency"?, "blur"?, "distance"?, "angle"?}|null, "glow"?: pt|{"color"?, "size"?, "transparency"?}|null, "reflection"?: bool|"none"|{"transparency"?: %, "size"?: %, "distance"?: pt}|null}  (an omitted key is left as it is; with a shape selected or the caret in a text box, the box's whole text)"#;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("insert.wordArt", "Decorative Text", "Insert › Text", insert).params(
            r#"{"text"?: string, "style"?: Decorative Text style id (see format.textEffects), "transform"?: "textArchUp"|"textArchDown"|"textCircle"|"textWave1"|… (a DrawingML preset text warp), "wrap"?: "topAndBottom"|"square"|"inFrontOfText"|… (default inFrontOfText)}"#,
        ),
        CommandSpec::new("format.textEffects", "Text Effects", "Home › Font", text_effects).params(EFFECT_PARAMS),
        CommandSpec::new("wordArt.style", "Decorative Text Styles", "Shape Format › Decorative Text Styles", |s, v| {
            let id = p::req_str(v, "style")?;
            text_effects(s, &json!({"style": id}))
        })
        .params(r#"{"style": "solid"|"outlined"|"hollow"|"gradient"|"shadowed"|"glowing"|"reflected"|"sunset"|"sticker"|"pop"|"neon"|"chrome"}"#),
        CommandSpec::new("wordArt.textFill", "Text Fill", "Shape Format › Decorative Text Styles", |s, v| {
            let fill = v.get("fill").or_else(|| v.get("color")).cloned().unwrap_or(Value::Null);
            if p::bool(v, "keep") == Some(true)
                && let Some(c) = fill.as_str().and_then(Rgb::parse)
            {
                return recolor(s, c);
            }
            text_effects(s, &json!({ "fill": fill }))
        })
        .params(r#"{"fill": "RRGGBB"|"none"|{"gradient": ["RRGGBB", …], "angle"?: deg}|null, "keep"?: bool (with a color: keep the letters' effect, a gradient shaded in the new color and hollow letters outlined in it)}"#),
        CommandSpec::new("wordArt.textOutline", "Text Outline", "Shape Format › Decorative Text Styles", |s, v| {
            text_effects(s, &json!({"outline": v.get("outline").cloned().unwrap_or_else(|| v.clone())}))
        })
        .params(r#"{"color"?: "RRGGBB"|null, "width"?: pt} or {"outline": "none"|null}"#),
        CommandSpec::new("wordArt.transform", "Transform", "Shape Format › Decorative Text Styles", transform)
            .params(r#"{"preset": "textArchUp"|"textArchDown"|"textCircle"|"textWave1"|"textSlantUp"|"textSlantDown"|"textInflate"|"textDeflate"|"textChevron"|"textChevronInverted"|"textTriangle"|"textTriangleInverted"|… (any DrawingML preset text warp)|"none", "adj"?: n (the preset's adjust value)}"#),
    ]
}

/// The theme's colours (dk1, lt1, dk2, lt2, accent1…6, …).
fn theme(s: &Session) -> Vec<Rgb> {
    s.doc.settings.theme_colors.clone()
}

/// The text box story the selection formats as a whole: the selected shape's, or the one the
/// caret is in. The ribbon reads the current effects from the same place.
pub fn box_story(s: &Session) -> Option<u32> {
    if let Some((_, InlineObject::Shape { story: Some(id), .. })) = super::objects::object_selection(s) {
        return Some(*id);
    }
    match s.sel.focus.story {
        StoryRef::Part(id) if s.sel.is_collapsed() && s.doc.parts.get(&id).is_some_and(|p| p.kind == PartKind::TextBox) => Some(id),
        _ => None,
    }
}

/// Apply `f` to the selection's characters (a text box's whole text: see [`box_story`]).
fn apply(s: &mut Session, f: &dyn Fn(&mut CharProps)) -> CmdResult {
    if let Some(id) = box_story(s) {
        let (a, b) = (s.doc.start_of(StoryRef::Part(id)), s.doc.end_of(StoryRef::Part(id)));
        s.doc.format_range(&a, &b, f)?;
        return sel_result(s);
    }
    super::format::apply(s, f)
}

fn color(v: &Value, k: &str) -> Option<Rgb> {
    p::str(v, k).and_then(Rgb::parse)
}

/// A change to one effect: `None` leaves it, `Some(None)` removes it.
type Change<T> = Option<Option<T>>;

fn parse_fill(v: Option<&Value>) -> Result<Change<TextFill>, CmdError> {
    let bad = || CmdError::Params("`fill`: a color, \"none\", an object or null".into());
    Ok(match v {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(x)) if x == "none" => Some(Some(TextFill::None)),
        Some(Value::String(x)) => Some(Some(TextFill::Solid { color: Rgb::parse(x).ok_or_else(bad)?, transparency: 0.0 })),
        Some(o @ Value::Object(_)) => match o.get("gradient").and_then(Value::as_array) {
            Some(cols) => {
                let cols: Vec<Rgb> = cols.iter().filter_map(Value::as_str).filter_map(Rgb::parse).take(quill_doc::wordart::MAX_STOPS).collect();
                let n = cols.len().max(2) as f32 - 1.0;
                let stops = cols.iter().enumerate().map(|(i, c)| GradStop { pos: 100.0 * i as f32 / n, color: *c, transparency: 0.0 }).collect();
                Some(TextFill::Gradient { stops, angle: p::f32(o, "angle").unwrap_or(90.0) }.sanitized())
            }
            None => Some(Some(TextFill::Solid { color: color(o, "color").ok_or_else(bad)?, transparency: p::f32(o, "transparency").unwrap_or(0.0) })),
        },
        Some(_) => return Err(bad()),
    })
}

fn parse_outline(v: Option<&Value>) -> Result<Change<TextOutline>, CmdError> {
    let d = TextOutline::default();
    Ok(match v {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(x)) if x.eq_ignore_ascii_case("none") => Some(Some(TextOutline { color: None, ..d })),
        Some(Value::String(x)) => {
            Some(Some(TextOutline { color: Some(Rgb::parse(x).ok_or_else(|| CmdError::Params("`outline`: a color".into()))?), ..d }))
        }
        Some(o @ Value::Object(_)) => Some(Some(TextOutline {
            color: match o.get("color") {
                Some(Value::Null) => None,
                Some(Value::String(s)) if s.eq_ignore_ascii_case("none") => None,
                Some(_) => color(o, "color").or(d.color),
                None => d.color,
            },
            width: p::f32(o, "width").unwrap_or(d.width),
            transparency: p::f32(o, "transparency").unwrap_or(0.0),
        })),
        Some(_) => return Err(CmdError::Params("`outline`: a color, \"none\", an object or null".into())),
    })
}

fn parse_shadow(v: Option<&Value>) -> Result<Change<Shadow>, CmdError> {
    let preset = |id: &str| Shadow::preset(id).ok_or_else(|| CmdError::Params(format!("unknown shadow preset `{id}`")));
    Ok(match v {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::Bool(b)) => Some(b.then(Shadow::default)),
        Some(Value::String(id)) if id.eq_ignore_ascii_case("none") => Some(None),
        Some(Value::String(id)) => Some(Some(preset(id)?)),
        Some(o @ Value::Object(_)) => {
            let mut sh = match p::str(o, "preset") {
                Some(id) => preset(id)?,
                None => Shadow::default(),
            };
            sh.color = color(o, "color").unwrap_or(sh.color);
            sh.transparency = p::f32(o, "transparency").unwrap_or(sh.transparency);
            sh.blur = p::f32(o, "blur").unwrap_or(sh.blur);
            sh.distance = p::f32(o, "distance").unwrap_or(sh.distance);
            sh.angle = p::f32(o, "angle").unwrap_or(sh.angle);
            Some(Some(sh.sanitized()))
        }
        Some(_) => return Err(CmdError::Params("`shadow`: a preset name, an object or null".into())),
    })
}

fn parse_glow(v: Option<&Value>, accent: Rgb) -> Result<Change<Glow>, CmdError> {
    let d = Glow { color: accent, ..Glow::default() };
    Ok(match v {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::String(x)) if x.eq_ignore_ascii_case("none") => Some(None),
        Some(n @ Value::Number(_)) => Some(Some(Glow { size: n.as_f64().unwrap_or(0.0) as f32, ..d }.sanitized()).filter(|g| g.size > 0.0)),
        Some(o @ Value::Object(_)) => Some(
            Some(
                Glow {
                    color: color(o, "color").unwrap_or(d.color),
                    size: p::f32(o, "size").unwrap_or(d.size),
                    transparency: p::f32(o, "transparency").unwrap_or(d.transparency),
                }
                .sanitized(),
            )
            .filter(|g| g.size > 0.0),
        ),
        Some(_) => return Err(CmdError::Params("`glow`: a size in points, an object or null".into())),
    })
}

fn parse_reflection(v: Option<&Value>) -> Result<Change<Reflection>, CmdError> {
    let d = Reflection::default();
    Ok(match v {
        None => None,
        Some(Value::Null) => Some(None),
        Some(Value::Bool(b)) => Some(b.then_some(d)),
        Some(Value::String(x)) if x.eq_ignore_ascii_case("none") => Some(None),
        Some(o @ Value::Object(_)) => Some(Some(Reflection {
            transparency: p::f32(o, "transparency").unwrap_or(d.transparency),
            size: p::f32(o, "size").unwrap_or(d.size),
            distance: p::f32(o, "distance").unwrap_or(d.distance),
            blur: p::f32(o, "blur").unwrap_or(d.blur),
        })),
        Some(_) => return Err(CmdError::Params("`reflection`: true, \"none\", an object or null".into())),
    })
}

/// `format.textEffects`: set or clear the WordArt effects of the selection.
fn text_effects(s: &mut Session, v: &Value) -> CmdResult {
    let theme = theme(s);
    let accent = theme.get(4).copied().unwrap_or(Rgb(0x15, 0x60, 0x82));
    let style = match p::str(v, "style") {
        Some(id) => Some(art_style(id, &theme).ok_or_else(|| CmdError::Params(format!("unknown decorative text style `{id}`")))?),
        None => None,
    };
    let clear = p::bool(v, "clear").unwrap_or(false);
    let fill = parse_fill(v.get("fill"))?;
    let outline = parse_outline(v.get("outline"))?;
    let shadow = parse_shadow(v.get("shadow"))?;
    let glow = parse_glow(v.get("glow"), accent)?;
    let reflection = parse_reflection(v.get("reflection"))?;
    let f = |c: &mut CharProps| {
        let mut fx = if clear { TextEffects::default() } else { c.text_effects.take().map(|b| *b).unwrap_or_default() };
        if let Some(st) = &style {
            fx = st.clone();
        }
        if let Some(x) = &fill {
            fx.fill.clone_from(x);
        }
        if let Some(x) = outline {
            fx.outline = x;
        }
        if let Some(x) = shadow {
            fx.shadow = x;
        }
        if let Some(x) = glow {
            fx.glow = x;
        }
        if let Some(x) = reflection {
            fx.reflection = x;
        }
        let fx = fx.sanitized();
        c.text_effects = (!fx.is_empty()).then(|| Box::new(fx));
    };
    apply(s, &f)
}

/// The shape a Transform applies to: the selected one, or the one whose text box the caret is in.
fn warp_target(s: &Session) -> Option<Pos> {
    if let Some((pos, InlineObject::Shape { .. })) = super::objects::object_selection(s) {
        return Some(pos);
    }
    let StoryRef::Part(id) = s.sel.focus.story else { return None };
    let at = s.doc.text_box_anchor(id)?;
    Some(Pos { off: at.off.checked_sub(OBJ.len_utf8())?, ..at })
}

/// `wordArt.transform`: bend the shape's text along a preset warp, or straighten it.
fn transform(s: &mut Session, v: &Value) -> CmdResult {
    let preset = p::req_str(v, "preset")?;
    let warp = match preset {
        "none" => None,
        id => {
            let mut w = TextWarp::new(id).ok_or_else(|| CmdError::Params(format!("unknown text warp `{id}`")))?;
            if let Some(a) = v.get("adj").and_then(Value::as_f64).filter(|a| a.is_finite()) {
                w.set_adj("adj", a.clamp(-1e12, 1e12) as i64);
            }
            Some(w)
        }
    };
    let pos = warp_target(s).ok_or_else(|| CmdError::Disabled("select a shape or decorative text first".into()))?;
    let para = s.doc.para_mut(pos.story, &pos.path)?;
    match para.object_at_mut(pos.off) {
        Some(InlineObject::Shape { extra, .. }) => extra.warp = warp.clone(),
        _ => return Err(CmdError::Disabled("select a shape or decorative text first".into())),
    }
    para.touch();
    Ok(json!({"transform": warp.map(|w| w.preset)}))
}

/// How wide `text` is at `size` points in the document's body font, points.
fn text_width(s: &Session, text: &str, size: f32, bold: bool) -> f32 {
    let family = s.doc.styles.default_chr.font.clone().unwrap_or_else(|| s.doc.settings.minor_font.clone());
    let face = quill_fonts::word::resolve(&family, bold, false).face;
    let k = size / face.upem.max(1.0) as f32;
    quill_fonts::shape(&face, text, &[], |c| c).iter().map(|g| g.x_advance as f32 * k).sum::<f32>()
}

/// `insert.wordArt`: a floating text box without fill or line, its text in a WordArt style (and
/// optionally bent), centred on the column at the caret's paragraph; its text is selected so
/// typing replaces it.
fn insert(s: &mut Session, v: &Value) -> CmdResult {
    let text: String = p::str(v, "text").unwrap_or("Your text here").chars().filter(|c| !c.is_control()).take(1000).collect();
    let text = if text.trim().is_empty() { "Your text here".to_string() } else { text };
    let style = p::str(v, "style").unwrap_or("solid");
    // In front of the text unless asked otherwise: `topAndBottom` keeps it on its own lines.
    let wrap: Wrap = match v.get("wrap") {
        Some(w) => serde_json::from_value(w.clone()).map_err(|e| CmdError::Params(format!("`wrap`: {e}")))?,
        None => Wrap::InFrontOfText,
    };
    let fx = art_style(style, &theme(s)).ok_or_else(|| CmdError::Params(format!("unknown decorative text style `{style}`")))?;
    let warp = match p::str(v, "transform") {
        None | Some("none") => None,
        Some(id) => Some(TextWarp::new(id).ok_or_else(|| CmdError::Params(format!("unknown text warp `{id}`")))?),
    };
    let size = 36.0;
    let props = CharProps { size: Some(size), bold: Some(true), text_effects: Some(Box::new(fx)), ..Default::default() };
    // A box the text fits on one line in (with the box's margins); a bent one is taller.
    let col = s.doc.sections().first().map(|(_, sp)| sp.text_width()).unwrap_or(468.0);
    let w = (text_width(s, &text, size, true) + 24.0).clamp(72.0, col.max(72.0));
    let mut h = size * 1.35 + 7.2;
    if let Some(wp) = &warp {
        h = match wp.preset.as_str() {
            "textCircle" => w,
            "textArchUp" | "textArchDown" => w * 0.5,
            _ => h * 1.6,
        };
    }
    let id = s.doc.try_add_part(PartKind::TextBox, vec![para_block(Paragraph::with_text(&text, props))])?;
    if let Some(p) = s.doc.parts.get_mut(&id)
        && let Some(b) = p.blocks.first_mut()
        && let quill_doc::Block::Para(para) = std::sync::Arc::make_mut(b)
    {
        para.props.align = Some(quill_doc::props::Align::Center);
    }
    let obj = InlineObject::Shape {
        kind: ShapeKind::TextBox,
        w,
        h: h.clamp(18.0, 2000.0),
        fill: None,
        stroke: None,
        stroke_width: 0.0,
        float: Float { wrap, h_rel: Anchor::Margin, h_align: Some(FloatAlign::Center), v_rel: Anchor::Paragraph, ..Default::default() },
        story: Some(id),
        freeform: None,
        effects: Default::default(),
        extra: quill_doc::connector::ShapeExtra { warp, ..Default::default() },
    };
    let typing = s.typing_props();
    let at = super::delete_selection(s)?;
    s.doc.insert_object(&at, obj, &typing)?;
    s.sel = Selection { anchor: s.doc.start_of(StoryRef::Part(id)), focus: s.doc.end_of(StoryRef::Part(id)) };
    Ok(json!({"story": id}))
}

/// The text effects where the selection starts: the box's first letter for a whole text box.
fn current_effects(s: &Session) -> Option<TextEffects> {
    let at = match box_story(s) {
        Some(id) => s.doc.start_of(StoryRef::Part(id)),
        None => s.sel.anchor.clone().min(s.sel.focus.clone()),
    };
    let para = s.doc.para_at(&at)?;
    let off = if para.is_empty() { 0 } else { at.off.min(para.len() - 1) };
    para.props_at(off).text_effects.as_deref().cloned()
}

/// `c` mixed toward white (`t` > 0) or black (`t` < 0).
fn shade(c: Rgb, t: f32) -> Rgb {
    let mix = |v: u8| {
        let v = f32::from(v);
        let to = if t >= 0.0 { 255.0 } else { 0.0 };
        (v + (to - v) * t.abs()).round().clamp(0.0, 255.0) as u8
    };
    Rgb(mix(c.0), mix(c.1), mix(c.2))
}

/// The letters in colour `c`, keeping their effect: a gradient keeps its stops and angle, shaded from a light to a
/// dark tone of `c`; hollow letters stay hollow, their outline in `c`; solid letters become `c`. Shadows, glows and
/// reflections stay as they are.
fn recolor(s: &mut Session, c: Rgb) -> CmdResult {
    let hex = |c: Rgb| format!("{:02X}{:02X}{:02X}", c.0, c.1, c.2);
    match current_effects(s).and_then(|fx| fx.fill) {
        Some(TextFill::Gradient { stops, angle }) => {
            let n = stops.len().max(2);
            let colors: Vec<String> = (0..n).map(|k| hex(shade(c, 0.45 - 0.7 * k as f32 / (n - 1) as f32))).collect();
            text_effects(s, &json!({"fill": {"gradient": colors, "angle": angle}}))
        }
        Some(TextFill::None) => text_effects(s, &json!({"outline": {"color": hex(c)}})),
        _ => text_effects(s, &json!({"fill": hex(c)})),
    }
}
