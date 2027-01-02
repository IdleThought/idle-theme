//! Trusted-Types-safe `icons.ts` generator for the `idle-sync` TS bridge.

use core::fmt::Write as _;

use idle_theme_icons::{
    ALL_ICONS, STROKE_LINECAP, STROKE_LINEJOIN, STROKE_WIDTH, SvgPrimitive, VIEWBOX,
};

use crate::export_ts::TS_HEADER;

/// Renders `icons.ts` with all canonical `IconId`s and a zero-`innerHTML` `createElementNS` builder.
#[must_use]
pub(crate) fn render_icons_ts() -> String {
    let mut out = String::with_capacity(24 * 1024);
    out.push_str(TS_HEADER);
    out.push_str("export type IconSize = \"xs\" | \"sm\" | \"md\" | \"lg\";\n\n");
    out.push_str(
        "export const ICON_SIZE_PX: Record<IconSize, number> = { xs: 14, sm: 16, md: 20, lg: 24 };\n\
         const ICON_SIZE_STR: Record<IconSize, string> = { xs: \"14\", sm: \"16\", md: \"20\", lg: \"24\" };\n\n",
    );
    out.push_str("export type IconId =\n");
    for (idx, spec) in ALL_ICONS.iter().enumerate() {
        let term = if idx + 1 == ALL_ICONS.len() { ";" } else { "" };
        let _ = writeln!(out, "  | \"{}\"{term}", spec.slug);
    }
    out.push_str("\nexport type IconPrimitiveSpec =\n");
    out.push_str("  | { kind: \"path\"; d: string; filled: boolean }\n");
    out.push_str("  | { kind: \"circle\"; cx: number; cy: number; r: number; filled: boolean }\n");
    out.push_str("  | { kind: \"line\"; x1: number; y1: number; x2: number; y2: number }\n");
    out.push_str("  | { kind: \"rect\"; x: number; y: number; width: number; height: number; rx: number; filled: boolean }\n");
    out.push_str("  | { kind: \"polyline\"; points: string; filled: boolean }\n");
    out.push_str("  | { kind: \"polygon\"; points: string; filled: boolean };\n\n");
    out.push_str("export const ICON_SPECS: Record<IconId, readonly IconPrimitiveSpec[]> = {\n");
    for spec in ALL_ICONS {
        let _ = write!(out, "  \"{}\": [", spec.slug);
        for (idx, prim) in spec.primitives.iter().enumerate() {
            if idx > 0 {
                out.push_str(", ");
            }
            write_ts_primitive(&mut out, *prim);
        }
        out.push_str("],\n");
    }
    let _ = write!(
        out,
        "}};\n\n\
         const SVG_NS = \"http://www.w3.org/2000/svg\";\n\
         export const RTL_MIRROR_ICONS: ReadonlySet<IconId> = new Set<IconId>([\n\
         \x20 \"arrow-left\", \"arrow-right\", \"chevron-left\", \"chevron-right\", \"send\", \"external-link\",\n\
         ]);\n\
         const iconTemplateCache = new WeakMap<Document, Map<IconId, SVGSVGElement>>();\n\n\
         function buildIconTemplate(doc: Document, id: IconId): SVGSVGElement {{\n\
         \x20 const svg = doc.createElementNS(SVG_NS, \"svg\");\n\
         \x20 svg.setAttribute(\"class\", RTL_MIRROR_ICONS.has(id) ? \"it-icon it-icon-rtl-mirror\" : \"it-icon\");\n\
         \x20 svg.setAttribute(\"viewBox\", \"{VIEWBOX}\");\n\
         \x20 svg.setAttribute(\"fill\", \"none\");\n\
         \x20 svg.setAttribute(\"stroke\", \"currentColor\");\n\
         \x20 svg.setAttribute(\"stroke-width\", \"{STROKE_WIDTH}\");\n\
         \x20 svg.setAttribute(\"stroke-linecap\", \"{STROKE_LINECAP}\");\n\
         \x20 svg.setAttribute(\"stroke-linejoin\", \"{STROKE_LINEJOIN}\");\n\
         \x20 svg.setAttribute(\"focusable\", \"false\");\n\
         \x20 svg.setAttribute(\"data-it-icon\", id);\n\
         \x20 const spec = ICON_SPECS[id];\n\
         \x20 if (spec) {{\n\
         \x20   for (const prim of spec) {{\n\
         \x20     svg.appendChild(createPrimitiveNode(doc, prim));\n\
         \x20   }}\n\
         \x20 }}\n\
         \x20 return svg;\n\
         }}\n\n\
         export function createIconSvg(id: IconId, size: IconSize = \"sm\", ariaLabel?: string): SVGSVGElement {{\n\
         \x20 let cache = iconTemplateCache.get(document);\n\
         \x20 if (!cache) {{\n\
         \x20   cache = new Map<IconId, SVGSVGElement>();\n\
         \x20   iconTemplateCache.set(document, cache);\n\
         \x20 }}\n\
         \x20 let tpl = cache.get(id);\n\
         \x20 if (!tpl) {{\n\
         \x20   tpl = buildIconTemplate(document, id);\n\
         \x20   cache.set(id, tpl);\n\
         \x20 }}\n\
         \x20 const svg = typeof tpl.cloneNode === \"function\"\n\
         \x20   ? (tpl.cloneNode(true) as SVGSVGElement)\n\
         \x20   : buildIconTemplate(document, id);\n\
         \x20 const px = ICON_SIZE_STR[size];\n\
         \x20 svg.setAttribute(\"width\", px);\n\
         \x20 svg.setAttribute(\"height\", px);\n\
         \x20 const label = ariaLabel?.trim();\n\
         \x20 if (label) {{\n\
         \x20   svg.setAttribute(\"role\", \"img\");\n\
         \x20   svg.setAttribute(\"aria-label\", label);\n\
         \x20 }} else {{\n\
         \x20   svg.setAttribute(\"aria-hidden\", \"true\");\n\
         \x20 }}\n\
         \x20 return svg;\n\
         }}\n\n\
         export const createItIcon = createIconSvg;\n\n\
         function createPrimitiveNode(doc: Document, prim: IconPrimitiveSpec): SVGElement {{\n\
         \x20 const el = doc.createElementNS(SVG_NS, prim.kind);\n\
         \x20 switch (prim.kind) {{\n\
         \x20   case \"path\":\n\
         \x20     el.setAttribute(\"d\", prim.d);\n\
         \x20     if (prim.filled) el.setAttribute(\"fill\", \"currentColor\");\n\
         \x20     break;\n\
         \x20   case \"circle\":\n\
         \x20     el.setAttribute(\"cx\", String(prim.cx));\n\
         \x20     el.setAttribute(\"cy\", String(prim.cy));\n\
         \x20     el.setAttribute(\"r\", String(prim.r));\n\
         \x20     if (prim.filled) {{ el.setAttribute(\"fill\", \"currentColor\"); el.setAttribute(\"stroke\", \"none\"); }}\n\
         \x20     break;\n\
         \x20   case \"line\":\n\
         \x20     el.setAttribute(\"x1\", String(prim.x1));\n\
         \x20     el.setAttribute(\"y1\", String(prim.y1));\n\
         \x20     el.setAttribute(\"x2\", String(prim.x2));\n\
         \x20     el.setAttribute(\"y2\", String(prim.y2));\n\
         \x20     break;\n\
         \x20   case \"rect\":\n\
         \x20     el.setAttribute(\"x\", String(prim.x));\n\
         \x20     el.setAttribute(\"y\", String(prim.y));\n\
         \x20     el.setAttribute(\"width\", String(prim.width));\n\
         \x20     el.setAttribute(\"height\", String(prim.height));\n\
         \x20     if (prim.rx > 0) el.setAttribute(\"rx\", String(prim.rx));\n\
         \x20     if (prim.filled) el.setAttribute(\"fill\", \"currentColor\");\n\
         \x20     break;\n\
         \x20   case \"polyline\":\n\
         \x20   case \"polygon\":\n\
         \x20     el.setAttribute(\"points\", prim.points);\n\
         \x20     if (prim.filled) el.setAttribute(\"fill\", \"currentColor\");\n\
         \x20     break;\n\
         \x20 }}\n\
         \x20 return el;\n\
         }}\n"
    );
    out
}

fn write_ts_primitive(out: &mut String, prim: SvgPrimitive) {
    match prim {
        SvgPrimitive::Path { d, filled } => {
            let _ = write!(out, "{{ kind: \"path\", d: \"{d}\", filled: {filled} }}");
        }
        SvgPrimitive::Circle { cx, cy, r, filled } => {
            let _ = write!(
                out,
                "{{ kind: \"circle\", cx: {cx}, cy: {cy}, r: {r}, filled: {filled} }}"
            );
        }
        SvgPrimitive::Line { x1, y1, x2, y2 } => {
            let _ = write!(
                out,
                "{{ kind: \"line\", x1: {x1}, y1: {y1}, x2: {x2}, y2: {y2} }}"
            );
        }
        SvgPrimitive::Rect {
            x,
            y,
            width,
            height,
            rx,
            filled,
        } => {
            let _ = write!(
                out,
                "{{ kind: \"rect\", x: {x}, y: {y}, width: {width}, height: {height}, rx: {rx}, filled: {filled} }}"
            );
        }
        SvgPrimitive::Polyline { points, filled } => {
            let _ = write!(
                out,
                "{{ kind: \"polyline\", points: \"{points}\", filled: {filled} }}"
            );
        }
        SvgPrimitive::Polygon { points, filled } => {
            let _ = write!(
                out,
                "{{ kind: \"polygon\", points: \"{points}\", filled: {filled} }}"
            );
        }
    }
}
