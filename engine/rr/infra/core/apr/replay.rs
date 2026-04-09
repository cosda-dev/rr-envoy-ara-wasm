use crate::apr::types::Apo;

pub trait ApoSource {
    fn next(&mut self) -> Option<Apo>;
}

pub trait StateReducer {
    fn apply(&mut self, apo: &Apo);
}

pub struct ApoReplayEngine<S, R>
where
    S: ApoSource,
    R: StateReducer,
{
    pub source: S,
    pub reducer: R,
}

impl<S, R> ApoReplayEngine<S, R>
where
    S: ApoSource,
    R: StateReducer,
{
    pub fn new(source: S, reducer: R) -> Self {
        Self { source, reducer }
    }

    pub fn replay(&mut self) {
        while let Some(apo) = self.source.next() {
            self.reducer.apply(&apo);
        }
    }
}
