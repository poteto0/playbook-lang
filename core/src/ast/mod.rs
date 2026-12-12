use crate::lexer::Span;
use std::collections::HashMap;

#[derive(Debug, PartialEq, Clone, Default)]
pub struct Playbook {
    pub players: Vec<String>,
    pub defenders: Vec<String>,
    pub state: State,
    pub actions: Vec<Action>,
    pub comments: Vec<(Span, String)>,
    pub section_spans: SectionSpans,
    pub action_sections: Vec<ActionSection>,
}

/// Where each top-level section keyword first appears, so tools such as the
/// formatter can keep comments next to the section they precede. Action
/// sections are tracked individually by [`ActionSection`].
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct SectionSpans {
    pub players: Option<Span>,
    pub defenders: Option<Span>,
    pub state: Option<Span>,
}

/// One top-level `action = { ... }` (`list: false`) or `actions = [ ... ]`
/// (`list: true`) section, in source order, holding `Playbook::actions[range]`,
/// so the formatter can write each section back in its original form.
#[derive(Debug, PartialEq, Clone)]
pub struct ActionSection {
    pub span: Span,
    pub list: bool,
    pub range: std::ops::Range<usize>,
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct State {
    pub baller: Option<String>,
    pub positions: HashMap<String, ((f64, f64), Span)>,
    pub defense: HashMap<String, (DefenseTarget, Span)>,
    pub baller_span: Option<Span>,
    pub position_span: Option<Span>,
    pub defense_span: Option<Span>,
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct Action {
    pub moves: Vec<MoveAction>,
    pub screens: Vec<ScreenAction>,
    pub passes: Vec<PassAction>,
    pub defenses: Vec<DefenseAction>,
    /// Span of the `action` keyword that opens this action.
    pub span: Span,
}

/// Where a defender is assigned to: a fixed court coordinate, or marking
/// (tracking) a player, offset towards the center of the court by `offset`.
/// A marked player is tracked at the position given by `timing` within the
/// action phase (its start, end, or midpoint).
#[derive(Debug, PartialEq, Clone)]
pub enum DefenseTarget {
    Position(f64, f64),
    Mark {
        player: String,
        offset: f64,
        timing: Timing,
    },
}

#[derive(Debug, PartialEq, Clone)]
pub struct DefenseAction {
    pub defender: String,
    pub target: DefenseTarget,
    pub span: Span,
}

/// One leg of a move: travel along `path_type` to `target`.
#[derive(Debug, PartialEq, Clone)]
pub struct MoveSegment {
    pub target: (f64, f64),
    pub path_type: PathType,
}

/// `p1 -> (30, 30) ~> (30, 10)`: `first` starts at the player's position and
/// each leg in `rest` starts where the previous one ended, so a move always
/// has at least one leg.
#[derive(Debug, PartialEq, Clone)]
pub struct MoveAction {
    pub player: String,
    pub first: MoveSegment,
    pub rest: Vec<MoveSegment>,
    pub span: Span,
}

impl MoveAction {
    pub fn segments(&self) -> impl Iterator<Item = &MoveSegment> {
        std::iter::once(&self.first).chain(&self.rest)
    }

    /// Where the player ends up: the last leg's target.
    pub fn target(&self) -> (f64, f64) {
        self.rest.last().unwrap_or(&self.first).target
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum ScreenTarget {
    Player(String),
    Coordinate(f64, f64),
}

#[derive(Debug, PartialEq, Clone)]
pub struct ScreenAction {
    pub player: String,
    pub target: ScreenTarget,
    pub timing: Timing,
    pub path_type: PathType,
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone)]
pub struct PassAction {
    pub from: String,
    pub to: String,
    pub timing: Timing,
    pub span: Span,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Timing {
    Before,
    After,
    Middle,
    None, // Default if not specified
}

#[derive(Debug, PartialEq, Clone)]
pub enum PathType {
    Straight,
    Curve(CurveDirection),
}

#[derive(Debug, PartialEq, Clone)]
pub enum CurveDirection {
    Left(f64),
    Right(f64),
}
