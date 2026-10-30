use markhor_contract::usage::Usage;

use crate::ending::TurnEnd;
use crate::usage_segments::joined;

/* the turn's end, with every segment's usage */
#[derive(Debug, PartialEq)]
pub struct Ending {
    pub usage: Option<Usage>,
    pub end: TurnEnd,
}

/* maybe only a steer boundary */
#[derive(Debug, Default)]
pub struct HeldEnd {
    end: Option<TurnEnd>,
    /* usage of results that did not end it */
    segments: Option<Usage>,
}

impl HeldEnd {
    /* this result plus every earlier segment */
    pub fn ending(&mut self, end: TurnEnd, usage: Option<Usage>) -> Ending {
        let usage = match (self.segments.take(), usage) {
            (Some(earlier), Some(later)) => Some(joined(earlier, later)),
            (earlier, later) => later.or(earlier),
        };

        Ending { usage, end }
    }

    /* hold: it may still be the real end */
    pub fn keep(&mut self, ending: Ending, hold: bool) {
        self.segments = ending.usage;
        self.end = hold.then_some(ending.end);
    }

    /* a steer took over; its turn ends itself */
    pub fn superseded(&mut self) {
        self.end = None;
    }

    pub fn is_held(&self) -> bool {
        self.end.is_some()
    }

    pub fn release(&mut self) -> Option<Ending> {
        let end = self.end.take()?;

        Some(Ending {
            usage: self.segments.take(),
            end,
        })
    }
}
