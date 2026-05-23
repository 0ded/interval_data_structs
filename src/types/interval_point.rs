use std::any::Any;
use crate::types::domain::Domain;

pub trait IntervalPoint<T>: Any + PartialOrd + Copy + Domain {
    fn is_between(&self, first: &T, last: &T) -> bool;
    fn prev(&self) -> T;
    fn next(&self) -> T;
    fn equals(&self, other: &T) -> bool;

    fn as_any(&self) -> &dyn Any;
}


impl IntervalPoint<u32> for u32 {
    fn is_between(&self, first: &Self, last: &Self) -> bool {
        self >= first && self <= last
    }

    fn prev(&self) -> Self {
        self.saturating_sub(1)
    }

    fn next(&self) -> Self {
        self.saturating_add(1)
    }

    fn equals(&self, other: &Self) -> bool {
        self == other
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl IntervalPoint<u128> for u128 {
    fn is_between(&self, first: &Self, last: &Self) -> bool {
        self >= first && self <= last
    }

    fn prev(&self) -> Self {
        self.saturating_sub(1)
    }

    fn next(&self) -> Self {
        self.saturating_add(1)
    }

    fn equals(&self, other: &Self) -> bool {
        self == other
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}


