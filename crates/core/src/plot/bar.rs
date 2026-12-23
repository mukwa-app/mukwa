// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Transform};

#[derive(Clone, Debug)]
pub struct GroupedBarChart {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    groups: Vec<BarGroup>,
}

impl GroupedBarChart {
    /// Create a new `GroupedBarChart`.
    ///
    /// ## Panics
    /// Panics if `width < 0` or `height < 0`.
    pub const fn new(width: f32, height: f32, groups: Vec<BarGroup>) -> GroupedBarChart {
        assert!(width >= 0.0);
        assert!(height >= 0.0);

        GroupedBarChart {
            x: 0.0,
            y: 0.0,
            width,
            height,
            groups,
        }
    }

    /// Calculates the positions of all the bar chart segments. If `width` or `height`
    /// is zero, an empty list will be returned.
    pub fn segments(&self) -> Vec<BarChartSegmentGroup> {
        if self.groups.is_empty() {
            return Vec::new();
        }

        // Prevents zero division errors
        if self.width == 0.0 || self.height == 0.0 {
            return Vec::new();
        }

        // Split into n slots and give 80% to the bar and 20% to the spacing
        let slot_width = self.width / self.groups.len() as f32;
        let group_width = slot_width * 0.8;
        let padding = (slot_width - group_width) * 0.5;

        let mut x_offset = self.x + padding;

        let max_value = self
            .groups
            .iter()
            .flat_map(|a| a.series.iter().copied())
            .reduce(f32::max)
            .unwrap_or_default();

        let output_range = [0.0, self.height];
        let input_range = [0.0, max_value];

        let mut groups = vec![];
        for group in &self.groups {
            if group.series.is_empty() {
                continue;
            }

            let inner_slot_width = group_width / group.series.len() as f32;
            let bar_width = inner_slot_width * 0.8;
            // let inner_spacing = inner_slot_width * 0.2;
            let inner_padding = (inner_slot_width - bar_width) * 0.5;
            let mut segments = vec![];
            for item in &group.series {
                // Negative values are not supported
                debug_assert!(*item >= 0.0);

                let height = map_value(*item, input_range, output_range);
                let y = self.y + self.height - height;
                x_offset += inner_padding;
                let segment = BarChartSegment {
                    x: x_offset,
                    y,
                    width: bar_width,
                    height,
                    value: *item,
                };
                segments.push(segment);
                x_offset += bar_width + inner_padding;
            }

            x_offset += padding;
            let group = BarChartSegmentGroup { segments };
            groups.push(group);
        }

        dbg!(&groups);
        dbg!(&self);
        groups
    }

    /// Draw the bar chart onto the pixmap.
    pub fn draw(&self, pixmap: &mut Pixmap) {
        for group in self.segments() {
            for segment in group.segments {
                let mut pb = PathBuilder::new();
                pb.move_to(segment.x, segment.y);
                pb.line_to(segment.x + segment.width, segment.y);
                pb.line_to(segment.x + segment.width, segment.y + segment.height);
                pb.line_to(segment.x, segment.y + segment.height);
                pb.line_to(segment.x, segment.y);
                let path = pb.finish().unwrap();

                let mut paint = Paint::default();
                paint.set_color(Color::BLACK);
                pixmap.fill_path(
                    &path,
                    &paint,
                    FillRule::EvenOdd,
                    Transform::identity(),
                    None,
                );
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct BarChartSegmentGroup {
    pub segments: Vec<BarChartSegment>,
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct BarChartSegment {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub value: f32,
}

#[cfg_attr(test, derive(proptest_derive::Arbitrary))]
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
pub struct BarGroup {
    #[cfg_attr(
        test,
        proptest(strategy = "proptest::collection::vec(0.0f32..10000.0f32, 0..64)")
    )]
    series: Vec<f32>,
}

impl BarGroup {
    pub const fn new(series: Vec<f32>) -> BarGroup {
        BarGroup { series }
    }
}

impl<const N: usize> From<[f32; N]> for BarGroup {
    fn from(value: [f32; N]) -> Self {
        BarGroup {
            series: value.to_vec(),
        }
    }
}

fn map_value(mut value: f32, input_range: [f32; 2], output_range: [f32; 2]) -> f32 {
    if value > input_range[1] {
        value = input_range[1]
    } else if value < input_range[0] {
        value = input_range[0]
    }

    let input_span = input_range[1] - input_range[0];
    if input_span == 0.0 {
        return output_range[0];
    }

    let scale = (output_range[1] - output_range[0]) / input_span;
    output_range[0] + (value - input_range[0]) * scale
}

#[cfg(test)]
mod test {
    use super::*;
    use proptest::property_test;

    #[test]
    fn test_map_value() {
        assert_eq!(map_value(1.0, [0.0, 1.0], [0.0, 100.0]), 100.0);
        assert_eq!(map_value(0.25, [0.0, 1.0], [0.0, 100.0]), 25.0);
    }

    #[test]
    fn proportional_bar_height() {
        let size = 200.0;
        let groups = vec![BarGroup::from([0.5, 1.0])];
        let chart = GroupedBarChart::new(size, size, groups);
        let segment_groups = chart.segments();
        let segments = &segment_groups[0].segments;

        assert_eq!(segments[0].height, 100.0);
        assert_eq!(segments[1].height, 200.0);
    }

    #[test]
    #[should_panic]
    fn panics_on_negative_values() {
        let groups = vec![BarGroup::from([-20.0])];
        let chart = GroupedBarChart::new(200.0, 200.0, groups);
        chart.segments();
    }

    #[property_test]
    fn prop_bar_width_never_exceeds_chart_width(
        series: Vec<BarGroup>,
        #[strategy = 0f32..10000f32] x: f32,
        #[strategy = 0f32..10000f32] y: f32,
        #[strategy = 0f32..10000f32] width: f32,
        #[strategy = 0f32..10000f32] height: f32,
    ) {
        let mut chart = GroupedBarChart::new(width, height, series);
        chart.x = x;
        chart.y = y;

        let mut total_width = 0.0;
        for segment in chart.segments() {
            for segment in &segment.segments {
                total_width += segment.width;
            }
        }
        assert!(total_width <= chart.width)
    }

    #[property_test]
    fn prop_bar_x_with_chart_bounds(
        series: Vec<BarGroup>,
        #[strategy = 0f32..10000f32] x: f32,
        #[strategy = 0f32..10000f32] y: f32,
        #[strategy = 0f32..10000f32] width: f32,
        #[strategy = 0f32..10000f32] height: f32,
    ) {
        let mut chart = GroupedBarChart::new(width, height, series);
        chart.x = x;
        chart.y = y;

        for segment in chart.segments() {
            for segment in &segment.segments {
                assert!(segment.x >= chart.x);
                assert!(segment.x <= chart.x + chart.width);
                assert!(segment.x + segment.width <= chart.x + chart.width);
            }
        }
    }

    #[property_test]
    fn prop_bars_start_at_baseline(
        series: Vec<BarGroup>,
        #[strategy = 0f32..10000f32] x: f32,
        #[strategy = 0f32..10000f32] y: f32,
        #[strategy = 0f32..10000f32] width: f32,
        #[strategy = 0f32..10000f32] height: f32,
    ) {
        let mut chart = GroupedBarChart::new(width, height, series);
        chart.x = x;
        chart.y = y;

        for segment in chart.segments() {
            for segment in &segment.segments {
                let y = chart.y + chart.height - segment.height;
                assert_eq!(segment.y, y);
            }
        }
    }
}
