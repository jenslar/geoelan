#[repr(usize)]
#[derive(Debug, Clone, Copy)]
pub enum ImuAxis {
    X,
    Y,
    Z,
    Time
}

impl ImuAxis {
    pub fn index(&self) -> usize {
        match self {
            ImuAxis::X => 0,
            ImuAxis::Y => 1,
            ImuAxis::Z => 2,
            ImuAxis::Time => 3,
        }
    }

    pub fn to_str(&self) -> &str {
        match self {
            ImuAxis::X => "x",
            ImuAxis::Y => "y",
            ImuAxis::Z => "z",
            ImuAxis::Time => "t",
        }
    }
}
