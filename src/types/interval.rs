pub trait Interval<T> {
    fn contains(&self, ip: &T) -> bool;
    fn contains_interval(&self, interval: &Self) -> bool;
    fn split_around(&self, other: &Self) -> Vec<Self> where Self: Sized;
    fn split(&self, ip: T) -> Vec<Self> where Self: Sized;
    fn union(&self, other: &Self) -> Option<Self> where Self: Sized;
    fn intersect(&self, other: &Self) -> Option<Self> where Self: Sized;
    fn intersect_all(&self, others: &Vec<Self>) -> Vec<Self> where Self: Sized;
    fn subtract(&self, other: &Self) -> Vec<Self> where Self: Sized;
    fn subtract_from_all(&self, others: &Vec<Self>) -> Vec<Self> where Self: Sized;
    fn inverse(&self) -> Vec<Self> where Self: Sized;
    fn get_start(self) -> T;
    fn get_end(self) -> T;
}


