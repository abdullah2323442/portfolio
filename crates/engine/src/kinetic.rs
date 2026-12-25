//! Headlines whose letters stretch and squeeze: wider near the pointer,
//! narrower elsewhere, so the line keeps its length.

use crate::math::ramp;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement};

struct Letter {
    element: HtmlElement,
    width: f32,
    written: i32,
}

pub struct Headline {
    element: Element,
    letters: Vec<Letter>,
    /// The first headline is on screen from the start and doesn't unfold.
    unfolds: bool,
}

const NARROW: f32 = 50.0;
const NORMAL: f32 = 100.0;
const WIDE: f32 = 150.0;

pub fn find(document: &Document) -> Vec<Headline> {
    let list = |parent: &Element, query: &str| -> Vec<Element> {
        let Ok(found) = parent.query_selector_all(query) else { return Vec::new() };
        (0..found.length()).filter_map(|i| found.get(i)?.dyn_into().ok()).collect()
    };
    let Some(root) = document.document_element() else { return Vec::new() };
    list(&root, ".kinetic")
        .into_iter()
        .enumerate()
        .map(|(i, element)| Headline {
            letters: list(&element, "i")
                .into_iter()
                .filter_map(|e| e.dyn_into().ok())
                .map(|element| Letter { element, width: NORMAL, written: 1000 })
                .collect(),
            element,
            unfolds: i > 0,
        })
        .collect()
}

/// Letter widths for letters at the given distances from the pointer.
fn widths(near: &[f32], base: f32) -> Vec<f32> {
    let mean = near.iter().sum::<f32>() / near.len().max(1) as f32;
    near.iter().map(|n| (base + (n - mean) * 75.0).clamp(NARROW, WIDE)).collect()
}

impl Headline {
    /// `pointer` is in page pixels from the top left of the window.
    pub fn update(&mut self, pointer: Option<(f32, f32)>, window_height: f32, ease: f32) {
        let area = self.element.get_bounding_client_rect();
        let (top, bottom) = (area.top() as f32, area.bottom() as f32);
        if bottom < 0.0 || top > window_height || self.letters.is_empty() {
            return;
        }
        let near: Vec<f32> = match pointer {
            Some((x, y)) => {
                let spread = (area.width() as f32 * 0.16).max(60.0);
                let fade = |d: f32, over: f32| (-(d / over) * (d / over)).exp();
                let centers = self.letters.iter().map(|l| {
                    let r = l.element.get_bounding_client_rect();
                    ((r.left() + r.width() / 2.0) as f32, (r.top() + r.height() / 2.0) as f32, r.height() as f32)
                });
                centers.map(|(cx, cy, h)| fade(x - cx, spread) * fade(y - cy, h * 1.2)).collect()
            }
            None => vec![0.0; self.letters.len()],
        };
        let base = if self.unfolds {
            NARROW + (NORMAL - NARROW) * ramp(window_height * 1.45, window_height, bottom)
        } else {
            NORMAL
        };
        for (letter, goal) in self.letters.iter_mut().zip(widths(&near, base)) {
            letter.width += (goal - letter.width) * ease;
            let tenths = (letter.width * 10.0) as i32;
            if (tenths - letter.written).abs() >= 3 {
                letter.written = tenths;
                let value = format!("\"wdth\" {}.{}", tenths / 10, tenths % 10);
                let _ = letter.element.style().set_property("font-variation-settings", &value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_keeps_its_length() {
        let total: f32 = widths(&[0.0, 0.1, 0.6, 1.0, 0.6, 0.1, 0.0, 0.0, 0.0, 0.0], NORMAL).iter().sum();
        assert!((total - 1000.0).abs() < 40.0, "{total}");
        assert_eq!(widths(&[0.0; 4], NORMAL), [NORMAL; 4]);
    }
}
