use std::fmt::Debug;

pub trait Ranked: Debug + Clone + Copy + PartialOrd{
    fn get_rank(self) -> usize;

    fn is_between(&self, lower: Self, upper: Self) -> bool;

    fn is_below(&self, other: Self) -> bool;
}
