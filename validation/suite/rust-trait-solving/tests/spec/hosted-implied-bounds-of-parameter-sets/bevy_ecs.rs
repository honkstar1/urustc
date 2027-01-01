//! Has the name of a published crate and, of its types, those that matter.

/// What a system can ask for. `State` is what it keeps between two runs.
pub trait SystemParam {
    type State;
    fn count(state: &Self::State) -> usize;
}

pub struct Query<D>(pub Vec<D>);

impl<D: 'static> SystemParam for Query<D> {
    type State = Vec<D>;
    fn count(state: &Vec<D>) -> usize {
        state.len()
    }
}

impl<P: SystemParam, Q: SystemParam> SystemParam for (P, Q) {
    type State = (P::State, Q::State);
    fn count(state: &Self::State) -> usize {
        P::count(&state.0) + Q::count(&state.1)
    }
}

pub struct ParamSet<'w, P: SystemParam>(pub &'w mut P::State);

/// The same with a name that no compiler knows.
pub struct OtherSet<'w, P: SystemParam>(pub &'w mut P::State);

impl<P: SystemParam> ParamSet<'_, P> {
    pub fn count(&self) -> usize {
        P::count(self.0)
    }
}

impl<P: SystemParam> OtherSet<'_, P> {
    pub fn count(&self) -> usize {
        P::count(self.0)
    }
}
