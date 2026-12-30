//! The picture of this module for the catalogue of stories.

use rune::El;
use rune_kit::Kit;

use super::AlgorithmView;
use crate::model::algorithm::{Algorithm, Step, StepKind};

pub(in crate::view) fn story_algorithm(kit: &Kit) -> El {
    let steps = [
        Step::new(StepKind::Input, "whole numbers $a, b > 0$"),
        Step::new(StepKind::While, r"$b \neq 0$"),
        Step::new(StepKind::State, r"$(a, b) \gets (b, a \bmod b)$")
            .comment("the rest gets smaller"),
        Step::new(StepKind::EndWhile, ""),
        Step::new(StepKind::Return, "$a$"),
    ];
    match Algorithm::new("Greatest common divisor", &steps) {
        Ok(algorithm) => AlgorithmView::new(&algorithm)
            .current(Some(2))
            .build("story-algorithm", kit),
        Err(_) => rune::el(),
    }
}
