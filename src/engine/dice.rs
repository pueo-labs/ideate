//! Versioned dice semantics and one authored, deterministic full concept.
//! No model, network, device capability or fun claim.
use serde::Serialize;

pub(super) const VERSION: &str = "dice-concept-v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Modifier {
    ResourceBudget { units: u8 },
    SignalRange { units: u8 },
    ActionCadence { every: u8 },
    VerifyFirst,
}
impl Modifier {
    pub(super) fn from_face(face: usize) -> Option<Self> {
        match face {
            1..=5 => Some(Self::ResourceBudget { units: 5 }),
            6..=10 => Some(Self::SignalRange { units: 2 }),
            11..=15 => Some(Self::ActionCadence { every: 2 }),
            16..=20 => Some(Self::VerifyFirst),
            _ => None,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Self::ResourceBudget { .. } => "dice-v1:budget-5",
            Self::SignalRange { .. } => "dice-v1:range-2",
            Self::ActionCadence { .. } => "dice-v1:cadence-2",
            Self::VerifyFirst => "dice-v1:verify-first",
        }
    }
    pub(super) fn from_id(id: &str) -> Option<Self> {
        match id {
            "dice-v1:budget-5" => Self::from_face(1),
            "dice-v1:range-2" => Self::from_face(6),
            "dice-v1:cadence-2" => Self::from_face(11),
            "dice-v1:verify-first" => Self::from_face(16),
            _ => None,
        }
    }
    pub fn constraint(self) -> &'static str {
        match self {
            Self::ResourceBudget { .. } => "Five resource units: a failed attempt spends one.",
            Self::SignalRange { .. } => {
                "A signal reaches two units at a time; a relay can extend it."
            }
            Self::ActionCadence { .. } => {
                "Delivery succeeds only on every second decision; a mistimed attempt still spends one resource unit."
            }
            Self::VerifyFirst => {
                "Delivery requires an Inspect action after the latest configuration change; a premature attempt still spends one resource unit."
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    Fold,
    PlaceRelay,
    Inspect,
    Illuminate,
    Wait,
}
impl Action {
    fn label(self) -> &'static str {
        match self {
            Self::Fold => "Fold",
            Self::PlaceRelay => "Place relay",
            Self::Inspect => "Inspect",
            Self::Illuminate => "Illuminate",
            Self::Wait => "Wait",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Sailing,
    Won,
    Lost,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct State {
    pub voyage: u8,
    pub turn: u8,
    pub lamp: u8,
    pub folded: bool,
    pub relay: bool,
    pub inspected: bool,
    pub outcome: Outcome,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Stage {
    pub distance: u8,
    pub folded: bool,
    pub relay_required: bool,
    pub gate_every: u8,
}
const STAGES: [Stage; 3] = [
    Stage {
        distance: 2,
        folded: false,
        relay_required: false,
        gate_every: 1,
    },
    Stage {
        distance: 4,
        folded: true,
        relay_required: false,
        gate_every: 1,
    },
    Stage {
        distance: 4,
        folded: false,
        relay_required: true,
        gate_every: 2,
    },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    pub action: Action,
    pub before: State,
    pub after: State,
}

#[derive(Clone, Debug, Serialize)]
pub struct FullConcept {
    pub version: &'static str,
    pub title: &'static str,
    pub audience: &'static str,
    pub objective: &'static str,
    pub controls: &'static str,
    pub end: &'static str,
    pub reward: &'static str,
    pub route: String,
    pub route_test: String,
    pub modifier: Option<Modifier>,
    pub stages: [Stage; 3],
    pub initial: State,
    pub witness: Vec<Step>,
    pub failing_example: Vec<Step>,
}
impl FullConcept {
    fn range(&self) -> u8 {
        match self.modifier {
            Some(Modifier::SignalRange { units }) => units,
            _ => 4,
        }
    }
    fn cadence(&self, stage: Stage) -> u8 {
        (match self.modifier {
            Some(Modifier::ActionCadence { every }) => stage.gate_every.max(every),
            _ => stage.gate_every,
        })
        .max(1)
    }
    fn verify_first(&self) -> bool {
        self.modifier == Some(Modifier::VerifyFirst)
    }
    pub fn transition(&self, mut s: State, action: Action) -> State {
        if s.outcome != Outcome::Sailing {
            return s;
        }
        if s.turn >= 64 || s.voyage >= 3 || s.lamp == 0 {
            s.outcome = Outcome::Lost;
            return s;
        }
        s.turn += 1;
        let stage = self.stages[usize::from(s.voyage)];
        match action {
            Action::Fold => {
                s.folded = !s.folded;
                s.inspected = false;
            }
            Action::PlaceRelay => {
                s.relay = true;
                s.inspected = false;
            }
            Action::Inspect => s.inspected = true,
            Action::Wait => {}
            Action::Illuminate => {
                // Every attempt spends a lamp, including wrong timing or missing inspection.
                // Those conditions gate delivery, not whether an attempt can be made.
                s.lamp -= 1;
                let range = self.range();
                let reaches = stage.distance <= range
                    || (s.relay && stage.distance <= range.saturating_mul(2));
                if s.folded == stage.folded
                    && reaches
                    && (!stage.relay_required || s.relay)
                    && s.turn.is_multiple_of(self.cadence(stage))
                    && (!self.verify_first() || s.inspected)
                {
                    s.voyage += 1;
                    s.folded = false;
                    s.relay = false;
                    s.inspected = false;
                    if s.voyage == 3 {
                        s.outcome = Outcome::Won;
                    }
                }
                if s.lamp == 0 && s.outcome != Outcome::Won {
                    s.outcome = Outcome::Lost;
                }
            }
        }
        if s.turn == 64 && s.outcome == Outcome::Sailing {
            s.outcome = Outcome::Lost;
        }
        s
    }
    fn next_action(&self, s: State) -> Action {
        let stage = self.stages[usize::from(s.voyage)];
        if s.folded != stage.folded {
            Action::Fold
        } else if !s.relay && (stage.relay_required || stage.distance > self.range()) {
            Action::PlaceRelay
        } else if self.verify_first() && !s.inspected {
            Action::Inspect
        } else if !(s.turn + 1).is_multiple_of(self.cadence(stage)) {
            Action::Wait
        } else {
            Action::Illuminate
        }
    }
    fn append(&self, trace: &mut Vec<Step>, action: Action) {
        let before = trace.last().map_or(self.initial, |s| s.after);
        trace.push(Step {
            action,
            before,
            after: self.transition(before, action),
        });
    }
    pub fn description(&self) -> String {
        format!(
            "{} For {}. {} Controls: {} Start with {} lamp units, beam range {}, and a turn counter in the abstract model. Voyage one teaches a short direct signal; voyage two requires a fold and a longer path; voyage three requires a relay and a timed gate. {} Reward: {}",
            self.title,
            self.audience,
            self.objective,
            self.controls,
            self.initial.lamp,
            self.range(),
            self.end,
            self.reward
        )
    }
    pub fn witness_text(&self) -> String {
        self.witness
            .iter()
            .map(|s| s.action.label())
            .collect::<Vec<_>>()
            .join(" → ")
    }
}

pub(super) fn fold_light(modifier: Option<Modifier>, route: &str, route_test: &str) -> FullConcept {
    let lamp = match modifier {
        Some(Modifier::ResourceBudget { units }) => units,
        _ => 6,
    };
    let mut value = FullConcept {
        version: "fold-light-1",
        title: "Fold the Light",
        audience: "players who enjoy turn-based planning and signal puzzles",
        objective: "Guide three arriving vessels to harbor using folded paper mirrors and lighthouse signals.",
        controls: "Choose Fold, Place relay, Inspect, Illuminate or Wait. The model uses a binary fold orientation, a relay flag, and an inspection flag; no spatial grid or real-time input is implemented.",
        end: "Win when all three vessels arrive. Lose when lamp units or the 64-decision voyage limit run out; a fresh initial state allows another trial.",
        reward: "Proposed reward: compare remaining lamps and decisions across completed voyages. Action traces are included as model witnesses; saved replays and stage restart are not implemented.",
        route: route.into(),
        route_test: route_test.into(),
        modifier,
        stages: STAGES,
        initial: State {
            voyage: 0,
            turn: 0,
            lamp,
            folded: false,
            relay: false,
            inspected: false,
            outcome: Outcome::Sailing,
        },
        witness: vec![],
        failing_example: vec![],
    };
    let mut witness: Vec<Step> = vec![];
    loop {
        let state = witness.last().map_or(value.initial, |s| s.after);
        if state.outcome != Outcome::Sailing {
            break;
        }
        value.append(&mut witness, value.next_action(state));
    }
    let mut failing = vec![];
    value.append(&mut failing, Action::Fold);
    value.append(&mut failing, Action::Illuminate);
    value.witness = witness;
    value.failing_example = failing;
    value
}

#[derive(Serialize)]
pub struct DiceReport {
    pub version: &'static str,
    pub die: String,
    pub face: usize,
    pub modifier: Option<Modifier>,
    pub complete: Option<FullConcept>,
    pub coverage: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_d20_modifiers_are_total_and_round_trip() {
        for face in 1..=20 {
            let m = Modifier::from_face(face).unwrap();
            assert_eq!(Modifier::from_id(m.id()), Some(m));
        }
        assert!(Modifier::from_face(0).is_none());
        assert!(Modifier::from_face(21).is_none());
        assert!(Modifier::from_id("third-concept").is_none());
    }
    #[test]
    fn delivery_gate_rejects_success_but_spends_attempt() {
        let cadence = fold_light(
            Modifier::from_face(11),
            "fixture-grid",
            "route qualification pending",
        );
        let early = cadence.transition(cadence.initial, Action::Illuminate);
        assert_eq!(
            (early.turn, early.voyage, early.lamp),
            (1, 0, cadence.initial.lamp - 1)
        );
        let admitted = cadence.transition(early, Action::Illuminate);
        assert_eq!((admitted.turn, admitted.voyage), (2, 1));
        let verify = fold_light(
            Modifier::from_face(16),
            "fixture-grid",
            "route qualification pending",
        );
        let unchecked = verify.transition(verify.initial, Action::Illuminate);
        assert_eq!(
            (unchecked.turn, unchecked.voyage, unchecked.lamp),
            (1, 0, verify.initial.lamp - 1)
        );
        let inspected = verify.transition(verify.initial, Action::Inspect);
        assert!(inspected.inspected);
        for changed in [Action::Fold, Action::PlaceRelay] {
            let changed = verify.transition(inspected, changed);
            assert!(!changed.inspected);
            let rejected = verify.transition(changed, Action::Illuminate);
            assert_eq!((rejected.voyage, rejected.lamp), (0, changed.lamp - 1));
        }
        assert_eq!(verify.transition(inspected, Action::Illuminate).voyage, 1);
        let expiry = State {
            turn: 63,
            ..verify.initial
        };
        assert_eq!(
            verify.transition(expiry, Action::Wait).outcome,
            Outcome::Lost
        );
        let last_lamp = State {
            lamp: 1,
            ..verify.initial
        };
        assert_eq!(
            verify.transition(last_lamp, Action::Illuminate).outcome,
            Outcome::Lost
        );
    }
    #[test]
    fn full_voyage_has_witness_failure_and_indispensable_actions() {
        for m in std::iter::once(None).chain((1..=20).map(Modifier::from_face)) {
            let c = fold_light(m, "fixture-grid", "route qualification pending");
            assert_eq!(c.witness.last().unwrap().after.outcome, Outcome::Won);
            assert_eq!(c.witness.last().unwrap().after.voyage, 3);
            let wrong = c.failing_example.last().unwrap().after;
            assert_eq!(wrong.voyage, 0);
            assert_eq!(wrong.lamp, c.initial.lamp - 1);
            for removed in [Action::Fold, Action::Illuminate] {
                let state = c
                    .witness
                    .iter()
                    .filter(|s| s.action != removed)
                    .fold(c.initial, |state, step| c.transition(state, step.action));
                assert_ne!(state.outcome, Outcome::Won);
            }
            let end = c.witness.last().unwrap().after;
            assert_eq!(c.transition(end, Action::Illuminate), end);
        }
    }
}
