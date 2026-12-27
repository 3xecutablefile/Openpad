use crate::geometry::PadPoint;

/// One finger contact on the trackpad, in normalized 0...1 coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackpadTouch {
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub size: f64,
    pub is_touching: bool,
}

impl TrackpadTouch {
    pub fn new(id: i32, x: f64, y: f64) -> Self {
        Self {
            id,
            x,
            y,
            size: 0.4,
            is_touching: true,
        }
    }

    pub fn point(self) -> PadPoint {
        PadPoint::new(self.x, self.y)
    }
}

/// A single multitouch frame from any trackpad source.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackpadFrame {
    pub timestamp: f64,
    pub touches: Vec<TrackpadTouch>,
}

impl TrackpadFrame {
    pub fn new(touches: Vec<TrackpadTouch>) -> Self {
        Self {
            timestamp: 0.0,
            touches,
        }
    }

    pub fn touching_count(&self) -> usize {
        self.touches
            .iter()
            .filter(|touch| touch.is_touching)
            .count()
    }
}

/// In-memory provider used by tests and the Settings live-test pad.
#[derive(Default)]
pub struct MockTrackpadInputProvider {
    pub on_frame: Option<Box<dyn FnMut(TrackpadFrame)>>,
    pub is_running: bool,
    pub emitted_frames: Vec<TrackpadFrame>,
}

impl MockTrackpadInputProvider {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self) {
        self.is_running = true;
    }

    pub fn stop(&mut self) {
        self.is_running = false;
    }

    pub fn emit(&mut self, frame: TrackpadFrame) {
        self.emitted_frames.push(frame.clone());
        if let Some(callback) = self.on_frame.as_mut() {
            callback(frame);
        }
    }

    pub fn emit_touches(&mut self, touches: Vec<TrackpadTouch>) {
        self.emit(TrackpadFrame::new(touches));
    }
}
