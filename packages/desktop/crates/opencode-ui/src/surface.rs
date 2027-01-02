//! Floating surface edges: upstream elevation shadows, or the flat shell's 1 pt border.

use rune::{Color, El, Shadow};

use crate::palette::Pal;

/// Floating surface edges: upstream lifts a menu, dialog, toast or floating card with its
/// elevation shadows; the flat shell drops the shadows and draws a 1 pt border in
/// `border-border-base` over the same solid surface instead.
pub trait SurfaceEdge {
    fn surface_edge(self, p: &Pal, elevation: [Shadow; 4]) -> Self;
    /// A floating surface whose edge keeps an explicit colour (for example a danger outline).
    fn surface_edge_color(self, color: Color, elevation: [Shadow; 4]) -> Self;
}

impl SurfaceEdge for El {
    fn surface_edge(self, p: &Pal, elevation: [Shadow; 4]) -> El {
        self.surface_edge_color(p.border, elevation)
    }

    fn surface_edge_color(self, color: Color, elevation: [Shadow; 4]) -> El {
        if crate::style::flat() {
            return self.border(1.0, color);
        }
        let soft = crate::style::settled_software();
        elevation.into_iter().filter(|s| !soft || s.blur <= 0.0).fold(self, El::box_shadow)
    }
}
