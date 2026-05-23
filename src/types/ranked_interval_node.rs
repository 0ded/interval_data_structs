use crate::types::interval::Interval;
// use crate::types::interval_point::IntervalPoint;
use crate::types::ranked::Ranked;
use crate::types::domain::Domain;
use std::marker::PhantomData;


/* ------- xplain ---------
    D: Interval domain
    I: Interval
    R: Rank
    P: Payload - the attached data
*/
pub struct RankedIntervalNode<D: Domain, I: Interval<D>, R: Ranked, P> {
    interval: I,
    rank: R,
    payload: P,
    _marker: PhantomData<D>,
}

impl<D: Domain, I: Interval<D>, R: Ranked, P> RankedIntervalNode<D, I, R, P> {
    pub fn new(interval: I, rank: R, payload: P) -> Self {
        RankedIntervalNode {
            interval, rank, payload, _marker: PhantomData,
        }
    }
    
    pub fn interval(&self) -> &I {
        &self.interval
    }
    
    pub fn rank(&self) -> R {
        self.rank.clone()
    }
    
    pub fn payload(&self) -> &P {
        &self.payload
    }

    pub fn set_rank(&mut self, rank: R) {
        self.rank = rank;
    }

    pub fn set_payload(&mut self, payload: P) {
        self.payload = payload;
    }

    pub fn set_interval(&mut self, interval: I) {
        self.interval = interval;
    }
}
