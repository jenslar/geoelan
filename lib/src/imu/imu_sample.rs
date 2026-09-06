use time::Duration;

#[derive(Debug, Clone, Copy)]
pub struct ImuSample {
    /// Time offset, starting at 0,
    /// counting from start of IMU data,
    /// which is usually also video start.
    pub(crate) time: Duration, // simpler? milliseconds/duration from 0?
    /// X-axis value
    pub(crate) x: f64,
    /// Y-axis value
    pub(crate) y: f64,
    /// Z-axis value
    pub(crate) z: f64,
}

impl ImuSample {
    pub fn x(&self) -> f64 {
        self.x
    }

    pub fn y(&self) -> f64 {
        self.y
    }

    pub fn z(&self) -> f64 {
        self.z
    }

    /// Increasing timestamp.
    pub fn t(&self) -> Duration {
        self.time
    }

    /// Increasing timestamp as seconds.
    pub fn seconds(&self) -> f64 {
        self.time.as_seconds_f64()
    }

    /// Increasing timestamp as milliseconds.
    pub fn milliseconds(&self) -> i128 {
        self.time.whole_milliseconds()
    }

    pub fn xyz(&self) -> (f64, f64, f64) {
        (self.x, self.y, self.z)
    }

    pub fn xyz_t(&self) -> (f64, f64, f64, Duration) {
        (self.x, self.y, self.z, self.time)
    }

    pub fn time(&self) -> Duration {
        self.time
    }

    /// Returns the magnitude/vector length as a scalar value.
    pub fn magnitude(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt()
    }

    /// Returns the magnitude/vector length as a scalar value.
    pub fn as_magnitude(self) -> Self {
        Self {
            x: (self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt(),
            y: Default::default(),
            z: Default::default(),
            ..self
        }
    }

    /// Returns the magnitude/vector length as a scalar value with timestamp.
    /// `(MAGNITUDE, TIMESTAMP)`.
    pub fn magnitude_t(&self) -> (f64, Duration) {
        ((self.x.powi(2) + self.y.powi(2) + self.z.powi(2)).sqrt(), self.time)
    }
}
