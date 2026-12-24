//! Takes the fields of an object one by one and refuses what is left.

use super::json::{Json, Node};
use super::{BlockError, BlockFault};

/// The fields of one object that the schema has not taken yet, with the path to it.
pub(super) struct Object<'a> {
    pub(super) path: String,
    at: usize,
    fields: Vec<(&'a str, &'a Node)>,
}

/// A value at a path of schema names.
pub(super) struct Field<'a> {
    pub(super) path: String,
    node: &'a Node,
}

impl<'a> Field<'a> {
    pub(super) fn root(node: &'a Node) -> Field<'a> {
        Field {
            path: String::new(),
            node,
        }
    }

    pub(super) fn fail(&self, fault: BlockFault) -> BlockError {
        BlockError::new(fault, self.path.clone(), self.node.at)
    }

    pub(super) fn object(self) -> Result<Object<'a>, BlockError> {
        let Json::Object(fields) = &self.node.value else {
            return Err(self.fail(BlockFault::WrongKind));
        };
        Ok(Object {
            fields: fields.iter().map(|(n, v)| (n.as_str(), v)).collect(),
            at: self.node.at,
            path: self.path,
        })
    }

    pub(super) fn list(&self) -> Result<Vec<Field<'a>>, BlockError> {
        let Json::List(values) = &self.node.value else {
            return Err(self.fail(BlockFault::WrongKind));
        };
        let item = |(i, node)| Field {
            path: format!("{}[{i}]", self.path),
            node,
        };
        Ok(values.iter().enumerate().map(item).collect())
    }

    pub(super) fn text(&self) -> Result<&'a str, BlockError> {
        match &self.node.value {
            Json::Text(text) => Ok(text),
            _ => Err(self.fail(BlockFault::WrongKind)),
        }
    }

    pub(super) fn number(&self) -> Result<f64, BlockError> {
        match self.node.value {
            Json::Number(number) => Ok(number),
            _ => Err(self.fail(BlockFault::WrongKind)),
        }
    }

    /// A number, or `None` for `null`.
    pub(super) fn value(&self) -> Result<Option<f64>, BlockError> {
        match self.node.value {
            Json::Null => Ok(None),
            _ => self.number().map(Some),
        }
    }

    pub(super) fn flag(&self) -> Result<bool, BlockError> {
        match self.node.value {
            Json::Bool(flag) => Ok(flag),
            _ => Err(self.fail(BlockFault::WrongKind)),
        }
    }

    /// One of the named choices.
    pub(super) fn choice<T: Copy>(&self, choices: &[(&str, T)]) -> Result<T, BlockError> {
        let text = self.text()?;
        let found = choices.iter().find(|(name, _)| *name == text);
        found
            .map(|(_, choice)| *choice)
            .ok_or_else(|| self.fail(BlockFault::BadValue))
    }
}

impl<'a> Object<'a> {
    pub(super) fn optional(&mut self, name: &str) -> Option<Field<'a>> {
        let at = self.fields.iter().position(|(n, _)| *n == name)?;
        let (_, node) = self.fields.swap_remove(at);
        let path = if self.path.is_empty() {
            name.to_owned()
        } else {
            format!("{}.{name}", self.path)
        };
        Some(Field { path, node })
    }

    pub(super) fn take(&mut self, name: &str) -> Result<Field<'a>, BlockError> {
        let missing = |o: &Object| {
            let path = format!("{}.{name}", o.path);
            let path = path.trim_start_matches('.');
            BlockError::new(BlockFault::MissingField, path, o.at)
        };
        self.optional(name).ok_or_else(|| missing(self))
    }

    pub(super) fn text(&mut self, name: &str) -> Result<String, BlockError> {
        Ok(self.take(name)?.text()?.to_owned())
    }

    pub(super) fn fail(&self, fault: BlockFault) -> BlockError {
        BlockError::new(fault, self.path.clone(), self.at)
    }

    /// Refuses a field outside `names` before any other fault of the object is looked for: a
    /// misspelled or forbidden name says more than the field that is then missing.
    pub(super) fn known(&self, names: &[&str]) -> Result<(), BlockError> {
        let strange = self.fields.iter().filter(|(n, _)| !names.contains(n));
        match strange.map(|(_, node)| node.at).min() {
            Some(at) => Err(BlockError::new(
                BlockFault::UnknownField,
                self.path.clone(),
                at,
            )),
            None => Ok(()),
        }
    }

    /// Refuses the first field that nothing took. Its name is not part of the error.
    pub(super) fn done(self) -> Result<(), BlockError> {
        let first = self.fields.iter().map(|(_, node)| node.at).min();
        match first {
            Some(at) => Err(BlockError::new(BlockFault::UnknownField, self.path, at)),
            None => Ok(()),
        }
    }
}

/// Reads the whole block as an object of `schema`, version 1.
pub(super) fn head<'a>(root: &'a Node, schema: &str) -> Result<Object<'a>, BlockError> {
    let mut object = Field::root(root).object()?;
    let name = object.take("schema")?;
    if name.text()? != schema {
        return Err(name.fail(BlockFault::OtherSchema));
    }
    let version = object.take("version")?;
    if version.number()? != 1.0 {
        return Err(version.fail(BlockFault::UnsupportedVersion));
    }
    Ok(object)
}
