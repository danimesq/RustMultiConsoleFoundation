//! Backend-neutral touchscreen and stylus input primitives.
//!
//! Console adapters (DS/3DS) and network controllers (AirConsole) can translate
//! their device events into this small contract without coupling game logic to
//! device coordinates, transport details, or platform SDK types.

/// A point in normalized display space. Both axes are in the inclusive 0..=1 range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalizedPoint {
    pub x: f32,
    pub y: f32,
}

impl NormalizedPoint {
    /// Convert pixel coordinates to normalized space. Invalid dimensions are rejected;
    /// coordinates outside the display are clamped to its edge.
    pub fn from_pixels(x: f32, y: f32, width: u32, height: u32) -> Option<Self> {
        if width == 0 || height == 0 || !x.is_finite() || !y.is_finite() {
            return None;
        }
        Some(Self {
            x: (x / width as f32).clamp(0.0, 1.0),
            y: (y / height as f32).clamp(0.0, 1.0),
        })
    }

    /// Convert normalized coordinates to a target display's pixel space.
    pub fn to_pixels(self, width: u32, height: u32) -> Option<(u32, u32)> {
        if width == 0 || height == 0 || !self.x.is_finite() || !self.y.is_finite() {
            return None;
        }
        Some((
            (self.x.clamp(0.0, 1.0) * width.saturating_sub(1) as f32).round() as u32,
            (self.y.clamp(0.0, 1.0) * height.saturating_sub(1) as f32).round() as u32,
        ))
    }
}

/// Lifecycle of one pointer contact. DS and 3DS report single-touch; the contract
/// allows IDs so future hosts can preserve identity without implying multitouch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchPhase {
    Started,
    Moved,
    Ended,
    Cancelled,
}

/// One normalized touch/stylus event. A device adapter is responsible for emitting
/// Ended/Cancelled so consumers do not retain stuck contacts after focus loss.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchEvent {
    pub contact_id: u32,
    pub phase: TouchPhase,
    pub position: NormalizedPoint,
    /// Pressure is optional because DS/3DS APIs may not expose reliable pressure.
    pub pressure: Option<f32>,
}

/// Logical controller action. Platform adapters map their own touch coordinates and
/// gestures to these actions; gameplay does not need to know the originating device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControllerAction {
    pub action: String,
    pub pressed: bool,
}

/// A controller action's authored hit region in normalized display coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalizedRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl NormalizedRect {
    /// Returns whether a normalized point is inside this rectangle (left/top inclusive,
    /// right/bottom exclusive), rejecting non-finite or non-positive dimensions.
    pub fn contains(self, point: NormalizedPoint) -> bool {
        [self.x, self.y, self.width, self.height, point.x, point.y]
            .iter()
            .all(|v| v.is_finite())
            && self.width > 0.0
            && self.height > 0.0
            && point.x >= self.x
            && point.y >= self.y
            && point.x < self.x + self.width
            && point.y < self.y + self.height
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalized_coordinates_transfer_between_different_touchscreens() {
        let point = NormalizedPoint::from_pixels(128.0, 96.0, 256, 192).unwrap();
        assert!((point.x - 0.5).abs() < 0.01);
        assert!((point.y - 0.5).abs() < 0.01);
        assert_eq!(point.to_pixels(320, 240), Some((160, 120)));
    }

    #[test]
    fn pixel_conversion_clamps_edges_and_rejects_invalid_dimensions() {
        assert_eq!(
            NormalizedPoint::from_pixels(-3.0, 900.0, 320, 240),
            Some(NormalizedPoint { x: 0.0, y: 1.0 })
        );
        assert_eq!(NormalizedPoint::from_pixels(0.0, 0.0, 0, 240), None);
        assert_eq!(NormalizedPoint::from_pixels(f32::NAN, 0.0, 320, 240), None);
    }

    #[test]
    fn normalized_rect_uses_inclusive_left_top_and_exclusive_right_bottom() {
        let rect = NormalizedRect { x: 0.1, y: 0.2, width: 0.3, height: 0.4 };
        assert!(rect.contains(NormalizedPoint { x: 0.1, y: 0.2 }));
        assert!(!rect.contains(NormalizedPoint { x: 0.4, y: 0.2 }));
        assert!(!rect.contains(NormalizedPoint { x: 0.1, y: 0.6 }));
    }
}
