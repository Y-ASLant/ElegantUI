//! Fixed-size two-axis viewport math. No data or cell allocations are needed
//! for rows or columns outside the overscan band.
use std::ops::Range;
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct AxisWindow {
    pub count: usize,
    pub extent: f32,
    pub overscan: usize,
}

impl AxisWindow {
    /// Define an axis in logical pixels, with overscan measured in items.
    pub fn new(count: usize, extent: f32, overscan: usize) -> Self {
        Self {
            count,
            extent,
            overscan,
        }
    }
}
impl AxisWindow {
    pub fn visible(self, offset: f32, viewport: f32) -> Range<usize> {
        if self.count == 0
            || !self.extent.is_finite()
            || self.extent <= 0.
            || !viewport.is_finite()
            || viewport <= 0.
            || !offset.is_finite()
        {
            return 0..0;
        }
        let start = offset.max(0.);
        let first = ((start / self.extent).floor() as usize).min(self.count);
        let last = (((start + viewport) / self.extent).ceil() as usize).min(self.count);
        first.saturating_sub(self.overscan)..last.saturating_add(self.overscan).min(self.count)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CellWindow {
    pub rows: Range<usize>,
    pub columns: Range<usize>,
}

impl CellWindow {
    /// A visible rectangle of rows and columns.
    pub fn new(rows: Range<usize>, columns: Range<usize>) -> Self {
        Self { rows, columns }
    }
}
impl CellWindow {
    pub fn cells(&self) -> usize {
        self.rows.len().saturating_mul(self.columns.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn huge_viewports_have_bounded_work() {
        for count in [100_000, 1_000_000] {
            let rows = AxisWindow {
                count,
                extent: 24.,
                overscan: 2,
            };
            let cols = AxisWindow {
                count: 4_000,
                extent: 100.,
                overscan: 1,
            };
            for idx in (0..count).step_by(257) {
                let visible = CellWindow {
                    rows: rows.visible(idx as f32 * 24., 720.),
                    columns: cols.visible(2330., 1280.),
                };
                assert!(visible.rows.contains(&idx));
                assert!(visible.cells() <= 34 * 16);
            }
            assert!(rows.visible(f32::NAN, 1.).is_empty());
            assert!(rows.visible(0., 0.).is_empty());
        }
    }
}
