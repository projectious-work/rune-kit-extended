//! How a [`Rule`] is stored, in types of its own, so that a renamed field in the model cannot change
//! what hosts already have. What this release does not know is an error, never left out: a rule
//! without one of its conditions would do too much.

use std::collections::BTreeMap;

use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{Rule, RuleBranch, RuleCall, RuleDeed, RuleStep, Setting, TextPiece};
use crate::model::base::{Id, ModelError};
use crate::model::form::{StoredPart, StoredValue};

/// The version of the layout that this release writes.
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Piece {
    Words(String),
    Value(String),
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Entry {
    Fixed(StoredValue),
    From(String),
    Mixed(Vec<Piece>),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Call {
    kind: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    values: BTreeMap<String, Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Branch {
    conditions: StoredPart,
    #[serde(default)]
    then: Vec<Step>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    otherwise: Vec<Step>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Step {
    Action { number: u32, action: Call },
    Branch { number: u32, branch: Branch },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    schema_version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    trigger: Option<Call>,
    rule: Branch,
}

impl From<&RuleCall> for Call {
    fn from(call: &RuleCall) -> Call {
        let piece = |piece: &TextPiece| match piece {
            TextPiece::Words(words) => Piece::Words(words.clone()),
            TextPiece::Value(id) => Piece::Value(id.to_string()),
        };
        let values = call.values.iter().map(|(field, setting)| {
            let entry = match setting {
                Setting::Fixed(fact) => Entry::Fixed(fact.into()),
                Setting::From(id) => Entry::From(id.to_string()),
                Setting::Mixed(pieces) => Entry::Mixed(pieces.iter().map(piece).collect()),
            };
            (field.to_string(), entry)
        });
        Call {
            kind: call.kind.to_string(),
            values: values.collect(),
        }
    }
}

impl Call {
    fn read(self) -> Result<RuleCall, ModelError> {
        let piece = |piece| match piece {
            Piece::Words(words) => TextPiece::Words(words),
            Piece::Value(id) => TextPiece::Value(Id::new(id)),
        };
        let values = self.values.into_iter().map(|(field, entry)| {
            let setting = match entry {
                Entry::Fixed(value) => Setting::Fixed(value.read()?),
                Entry::From(id) => Setting::From(Id::new(id)),
                Entry::Mixed(pieces) => Setting::Mixed(pieces.into_iter().map(piece).collect()),
            };
            Ok((Id::new(field), setting))
        });
        Ok(RuleCall {
            kind: Id::new(self.kind),
            values: values.collect::<Result<_, ModelError>>()?,
        })
    }
}

impl From<&RuleBranch> for Branch {
    fn from(branch: &RuleBranch) -> Branch {
        let steps = |steps: &[RuleStep]| {
            let steps = steps.iter().map(|step| match &step.deed {
                RuleDeed::Act(call) => Step::Action {
                    number: step.number,
                    action: call.into(),
                },
                RuleDeed::Branch(branch) => Step::Branch {
                    number: step.number,
                    branch: branch.into(),
                },
            });
            steps.collect()
        };
        Branch {
            conditions: branch.conditions.root().into(),
            then: steps(&branch.then),
            otherwise: steps(&branch.otherwise),
        }
    }
}

impl Branch {
    fn read(self) -> Result<RuleBranch, ModelError> {
        fn steps(steps: Vec<Step>) -> Result<Vec<RuleStep>, ModelError> {
            let steps = steps.into_iter().map(|step| {
                Ok(match step {
                    Step::Action { number, action } => RuleStep {
                        number,
                        deed: RuleDeed::Act(action.read()?),
                    },
                    Step::Branch { number, branch } => RuleStep {
                        number,
                        deed: RuleDeed::Branch(branch.read()?),
                    },
                })
            });
            steps.collect()
        }
        Ok(RuleBranch {
            conditions: self.conditions.conditions()?,
            then: steps(self.then)?,
            otherwise: steps(self.otherwise)?,
        })
    }
}

impl Serialize for Rule {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let layout = Layout {
            schema_version: VERSION,
            trigger: self.trigger().map(Call::from),
            rule: self.body().into(),
        };
        layout.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Rule {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Rule, D::Error> {
        let layout = Layout::deserialize(deserializer)?;
        if layout.schema_version != VERSION {
            let version = layout.schema_version;
            return Err(D::Error::custom(ModelError::UnsupportedVersion { version }));
        }
        let read = || {
            let trigger = layout.trigger.map(Call::read).transpose()?;
            Rule::new(trigger, layout.rule.read()?)
        };
        read().map_err(D::Error::custom)
    }
}
