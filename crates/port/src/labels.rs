//! Paints module names into one texture, one cell per container side.

use content::PROJECTS;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement};

pub const COLUMNS: usize = 4;
pub const ROWS: usize = 16;
pub const CELLS: usize = COLUMNS * ROWS;
const SIZE: u32 = 2048;
pub const FONT: &str = "800 72px 'Sofia Sans Extra Condensed'";

pub fn paint(document: &Document) -> Result<HtmlCanvasElement, JsValue> {
    let canvas: HtmlCanvasElement = document.create_element("canvas")?.dyn_into()?;
    canvas.set_width(SIZE);
    canvas.set_height(SIZE);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d")?.ok_or("no 2d context")?.dyn_into()?;
    ctx.set_fill_style_str("#000");
    ctx.fill_rect(0.0, 0.0, SIZE as f64, SIZE as f64);
    ctx.set_fill_style_str("#fff");
    ctx.set_text_baseline("alphabetic");

    let (w, h) = (SIZE as f64 / COLUMNS as f64, SIZE as f64 / ROWS as f64);
    for (i, module) in PROJECTS.iter().flat_map(|p| p.modules).take(CELLS).enumerate() {
        let (x, y) = ((i % COLUMNS) as f64 * w, (i / COLUMNS) as f64 * h);
        ctx.set_font(FONT);
        // The optional maximum width squeezes a long name rather than clipping it.
        ctx.fill_text_with_max_width(module.name, x + 34.0, y + 88.0, w - 68.0)?;
    }
    Ok(canvas)
}
