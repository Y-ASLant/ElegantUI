//! Paint-only zoom for floating surfaces. GPUI keeps the final layout, hit
//! boxes, focus order and accessibility tree throughout the transition.
use gpui_kit::*;
use std::panic::Location;

type Face = Stateful<Div>;
type Rect = Bounds<ScaledPixels>;

pub(super) struct Surface {
    pub face: Face,
    pub scale: f32,
}

impl Element for Surface {
    type RequestLayoutState = <Face as Element>::RequestLayoutState;
    type PrepaintState = <Face as Element>::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        Element::id(&self.face)
    }
    fn source_location(&self) -> Option<&'static Location<'static>> {
        self.face.source_location()
    }
    fn a11y_role(&self) -> Option<Role> {
        self.face.a11y_role()
    }
    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.face.write_a11y_info(node)
    }
    fn a11y_synthetic_children(
        &mut self,
        state: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        Element::a11y_synthetic_children(&mut self.face, state, builder)
    }
    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.face.request_layout(id, inspector, w, cx)
    }
    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        w: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.face.prepaint(id, inspector, bounds, state, w, cx)
    }
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        w: &mut Window,
        cx: &mut App,
    ) {
        if self.scale < 1. {
            boundary(w, bounds, self.scale, true);
        }
        self.face
            .paint(id, inspector, bounds, layout, prepaint, w, cx);
        if self.scale < 1. {
            boundary(w, bounds, self.scale, false);
        }
    }
}

// The public Scene API has no user metadata. Bracket the subtree with two
// non-visible quads. The unused border of a zero-width stroke carries the
// scale. Clear the delimiters before submission. With an unwrapped host the
// sub-quantum fill rounds to zero on the display.
const TAG: f32 = 0.617_183_4;
fn boundary(w: &mut Window, bounds: Bounds<Pixels>, scale: f32, start: bool) {
    let mut mark = fill(bounds, black().opacity(f32::EPSILON));
    mark.border_color = hsla(TAG, scale, if start { 0.25 } else { 0.75 }, 1.);
    w.paint_quad(mark);
}

#[derive(Clone, Copy)]
struct Zoom {
    center: Point<ScaledPixels>,
    bounds: Rect,
    scale: f32,
    first: u32,
    last: u32,
}

impl Zoom {
    fn rect(self, r: Rect) -> Rect {
        Bounds {
            origin: self.center + (r.origin - self.center) * self.scale,
            size: size(r.size.width * self.scale, r.size.height * self.scale),
        }
    }

    fn includes(self, order: u32, bounds: Rect) -> bool {
        order >= self.first && order <= self.last && self.bounds.intersects(&bounds)
    }

    fn matrix(self) -> TransformationMatrix {
        TransformationMatrix::unit()
            .translate(self.center)
            .scale(size(self.scale, self.scale))
            .translate(-self.center)
    }
}

fn marked(quad: &Quad) -> bool {
    quad.border_color.h == TAG
        && quad.border_widths == Edges::default()
        && matches!(quad.border_color.l, 0.25 | 0.75)
        && quad.border_color.s >= 0.9
}

fn zooms(quads: &mut [Quad], mut apply: impl FnMut(Zoom)) {
    let mut start = None;
    for i in 0..quads.len() {
        if !marked(&quads[i]) {
            continue;
        }
        let mark = quads[i];
        quads[i].background = transparent_black().into();
        if mark.border_color.l == 0.25 {
            start = Some(i);
        } else if let Some(begin) = start.take() {
            let zoom = Zoom {
                center: mark.bounds.center(),
                bounds: mark.bounds,
                scale: mark.border_color.s,
                first: quads[begin].order,
                last: mark.order,
            };
            for q in &mut quads[begin + 1..i] {
                q.bounds = zoom.rect(q.bounds);
                q.content_mask.bounds = zoom.rect(q.content_mask.bounds);
                q.corner_radii = q.corner_radii.map(|v| *v * zoom.scale);
                q.border_widths = q.border_widths.map(|v| *v * zoom.scale);
            }
            apply(zoom);
        }
    }
}

/// Project GPUI's virtual test-window quads through the same compositor.
#[cfg(feature = "ui-tests")]
pub fn projected_quads(mut quads: Vec<Quad>) -> Vec<Quad> {
    zooms(&mut quads, |_| {});
    quads.retain(|q| !marked(q));
    quads
}

/// Only allocate a presentation scene when a transition is actually visible.
pub(super) fn submit<T>(source: &Scene, draw: impl FnOnce(&Scene) -> T) -> T {
    if !source.quads.iter().any(marked) {
        return draw(source);
    }
    let mut frame = Scene::default();
    frame.shadows.clone_from(&source.shadows);
    frame.quads.clone_from(&source.quads);
    frame.paths.clone_from(&source.paths);
    frame.underlines.clone_from(&source.underlines);
    frame
        .monochrome_sprites
        .clone_from(&source.monochrome_sprites);
    frame.subpixel_sprites.clone_from(&source.subpixel_sprites);
    frame
        .polychrome_sprites
        .clone_from(&source.polychrome_sprites);
    frame.surfaces.clone_from(&source.surfaces);
    frame.native_views.clone_from(&source.native_views);
    zooms(&mut frame.quads, |z| {
        for shadow in &mut frame.shadows {
            if z.includes(shadow.order, shadow.shape_bounds) {
                shadow.bounds = z.rect(shadow.bounds);
                shadow.shape_bounds = z.rect(shadow.shape_bounds);
                shadow.content_mask.bounds = z.rect(shadow.content_mask.bounds);
                shadow.blur_radius *= z.scale;
                shadow.corner_radii = shadow.corner_radii.map(|v| *v * z.scale);
                shadow.shape_corner_radii = shadow.shape_corner_radii.map(|v| *v * z.scale);
            }
        }
        let matrix = z.matrix();
        for glyph in &mut frame.monochrome_sprites {
            if z.includes(glyph.order, glyph.bounds) {
                glyph.transformation = matrix.compose(glyph.transformation);
                glyph.content_mask.bounds = z.rect(glyph.content_mask.bounds);
            }
        }
        for glyph in &mut frame.subpixel_sprites {
            if z.includes(glyph.order, glyph.bounds) {
                glyph.transformation = matrix.compose(glyph.transformation);
                glyph.content_mask.bounds = z.rect(glyph.content_mask.bounds);
            }
        }
        for image in &mut frame.polychrome_sprites {
            if z.includes(image.order, image.bounds) {
                image.bounds = z.rect(image.bounds);
                image.content_mask.bounds = z.rect(image.content_mask.bounds);
                image.corner_radii = image.corner_radii.map(|v| *v * z.scale);
            }
        }
        for line in &mut frame.underlines {
            if z.includes(line.order, line.bounds) {
                line.bounds = z.rect(line.bounds);
                line.content_mask.bounds = z.rect(line.content_mask.bounds);
                line.thickness *= z.scale;
            }
        }
        for video in &mut frame.surfaces {
            if z.includes(video.order, video.bounds) {
                video.bounds = z.rect(video.bounds);
                video.content_mask.bounds = z.rect(video.content_mask.bounds);
            }
        }
    });
    draw(&frame)
}

// Path data is immutable in GPUI's Scene. Transform the renderer-owned tile
// upload instead so both winding and coverage calculations retain their units.
#[cfg(windows)]
pub(super) fn project_paths(
    scene: &Scene,
    paints: &mut [PathPaint],
    curves: &mut [PathCurve],
    tiles: &mut [PathTile],
) {
    if paints.is_empty() || !scene.quads.iter().any(marked) {
        return;
    }
    let mut active = None;
    let mut tile = 0usize;
    let mut curve = 0usize;
    for batch in scene.batches() {
        match batch {
            PrimitiveBatch::Quads(range) => {
                for q in &scene.quads[range] {
                    if marked(q) {
                        active = (q.border_color.l == 0.25).then_some(Zoom {
                            center: q.bounds.center(),
                            bounds: q.bounds,
                            scale: q.border_color.s,
                            first: 0,
                            last: u32::MAX,
                        });
                    }
                }
            }
            PrimitiveBatch::Paths(range) => {
                for index in range {
                    let start = tile;
                    let from = curve;
                    tile += scene.paths[index].tile_count();
                    for t in &tiles[start..tile] {
                        curve = curve.max(t.curve_start as usize + t.curve_count as usize);
                    }
                    let Some(z) = active else { continue };
                    let paint = &mut paints[index];
                    if !paint.bounds.intersects(&z.bounds) {
                        continue;
                    }
                    paint.bounds = z.rect(paint.bounds);
                    paint.content_mask.bounds = z.rect(paint.content_mask.bounds);
                    let center = z.center.map(|p| p.as_f32());
                    let project = |p: Point<f32>| center + (p - center) * z.scale;
                    for c in &mut curves[from..curve] {
                        c.p0 = project(c.p0);
                        c.p1 = project(c.p1);
                        c.a *= z.scale;
                        c.b *= z.scale;
                    }
                    for t in &mut tiles[start..tile] {
                        t.top_left = project(t.top_left);
                        t.bottom_right = project(t.bottom_right);
                        t.reference = project(t.reference);
                        t.curves_top_left = project(t.curves_top_left);
                        t.curves_bottom_right = project(t.curves_bottom_right);
                    }
                }
            }
            _ => {}
        }
    }
}
