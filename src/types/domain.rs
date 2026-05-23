use std::fmt::Debug;

pub trait Domain: PartialOrd + Copy + Clone + Debug + 'static {
    fn max(&self, other: &Self) -> Self;
    fn min(&self, other: &Self) -> Self;
}

impl<T> Domain for T where T: PartialOrd + Copy + Clone + Debug + 'static {
    fn max(&self, other: &Self) -> Self {
        if other > self {
            other.clone()
        } else {
            self.clone()
        }
    }

    fn min(&self, other: &Self) -> Self {
        if other < self {
            other.clone()
        } else {
            self.clone()
        }
    }
}
