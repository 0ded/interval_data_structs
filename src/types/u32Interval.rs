use std::any::Any;
use crate::types::interval::Interval;
use crate::types::interval_point::IntervalPoint;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct U32Interval {
    start: u32,
    end: u32,
}

impl U32Interval {
    pub fn new(start: u32, end: u32) -> Option<Self> {
        if start > end {
            return None;
        }
        Some(U32Interval { start, end })
    }
}

impl Interval<u32> for U32Interval {
    fn contains(&self, ip: &u32) -> bool {
        if let Some(ip_u32) = ip.as_any().downcast_ref::<u32>() {
            self.start <= *ip_u32 && self.end >= *ip_u32
        } else {
            false // or panic if you prefer
        }
    }

    fn contains_interval(&self, interval: &Self) -> bool {
        interval.start >= self.start && interval.end <= self.end
    }

    fn split_around(&self, other: &Self) -> Vec<Self> {
        let mut result = Vec::new();
        if !self.contains_interval(other) {
            return vec![*self];
        }
        if other.start > self.start {
            if let Some(interval) = U32Interval::new(self.start, other.start - 1) {
                result.push(interval);
            }
        }

        if other.end < self.end {
            if let Some(interval) = U32Interval::new(other.end + 1, self.end) {
                result.push(interval);
            }
        }

        result
    }

    fn split(&self, ip: u32) -> Vec<Self> {
        if self.type_id() != ip.type_id() {
            return vec![]
        }

        if self.contains(&ip) {
            if let Some(ip_u32) = ip.as_any().downcast_ref::<u32>() {
                let left = Self { start: self.start, end: ip_u32.clone() };
                let right = Self { start: ip_u32.clone(), end: self.end };

                return vec![left, right];
            }
        }
        vec![self.clone()]
    }

    fn union(&self, other: &Self) -> Option<Self> {
        match ((*other).contains(&self.start), (*other).contains(&self.end)) {
            (true, true) =>
                Some(U32Interval { start: other.start, end: other.end }),
            (true, false) =>
                Some(U32Interval { start: other.start, end: self.end }),
            (false, true) =>
                Some(U32Interval { start: self.start, end: other.end }),
            (false, false) if self.contains(&other.start) =>
                Some(U32Interval { start: self.start, end: self.end }),
            _ => None,
        }
    }

    fn intersect(&self, other: &Self) -> Option<Self> {
        match ((*other).contains(&self.start), (*other).contains(&self.end)) {
            (true, true) =>
                Some(U32Interval { start: self.start, end: self.end }),
            (true, false) =>
                Some(U32Interval { start: self.start, end: other.end }),
            (false, true) =>
                Some(U32Interval { start: other.start, end: self.end }),
            (false, false) if self.contains(&other.start) =>
                Some(U32Interval { start: other.start, end: other.end }),
            _ => None,
        }
    }

    fn intersect_all(&self, others: &Vec<Self>) -> Vec<Self> {
        others
            .iter()
            .filter_map(|other| self.intersect(other))
            .collect()
    }

    fn subtract(&self, other: &Self) -> Vec<Self> {
        let mut result = Vec::new();

        if other.start > self.start {
            if let Some(interval) = U32Interval::new(self.start, (other.start - 1).min(self.end)) {
                result.push(interval);
            }
        }

        if other.end < self.end {
            if let Some(interval) = U32Interval::new((other.end + 1).max(self.start), self.end) {
                result.push(interval);
            }
        }

        result
    }

    fn subtract_from_all(&self, others: &Vec<Self>) -> Vec<Self> {
        others
            .iter()
            .flat_map(|other| other.subtract(self))
            .collect()
    }

    fn inverse(&self) -> Vec<Self> {
        U32Interval::new(0, u32::MAX).unwrap().subtract(self)
    }

    fn get_start(self) -> u32 {
        self.start
    }

    fn get_end(self) -> u32 {
        self.end
    }
}