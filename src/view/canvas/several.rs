//! What acts on several elements at once and is not in the model yet.

use std::collections::BTreeMap;

use crate::model::base::Id;
use crate::model::canvas::{Canvas, Element, Form, fitted, turned};

pub(super) fn group(canvas: &mut Canvas, ids: &[Id]) {
    let id = canvas.free_id("group");
    canvas.change(ids, |element| element.groups.push(id.clone()));
}

pub(super) fn ungroup(canvas: &mut Canvas, ids: &[Id]) {
    canvas.change(ids, |element| {
        element.groups.pop();
    });
}

/// The elements with these identities, as a drawing of their own.
pub(super) fn copy_out(canvas: &Canvas, ids: &[Id]) -> Canvas {
    let mut out = Canvas::new();
    let chosen = canvas.elements().filter(|e| ids.contains(&e.id)).cloned();
    let _ = out.add_all(chosen);
    for element in out.clone().elements() {
        if let Form::Image(id) = &element.form
            && let Some(image) = canvas.image(id)
        {
            let _ = out.add_image(id.clone(), image.clone());
        }
    }
    out
}

/// Adds all of another drawing, moved, under new names, which it gives.
pub(super) fn paste_in(canvas: &mut Canvas, from: &Canvas, by: [f32; 2]) -> Vec<Id> {
    let mut names: BTreeMap<Id, Id> = BTreeMap::new();
    let taken = canvas.elements().len();
    let mut number = 0;
    let mut fresh = |id: &Id| {
        names
            .entry(id.clone())
            .or_insert_with(|| {
                number += 1;
                loop {
                    let id = Id::new(format!("copy-{}", taken + number));
                    let used = |e: &Element| e.id == id || e.groups.contains(&id);
                    if !canvas.elements().any(used) {
                        return id;
                    }
                    number += 1;
                }
            })
            .clone()
    };
    let mut all = Vec::new();
    for element in from.elements() {
        let mut element = element.clone();
        element.id = fresh(&element.id);
        element.area[0] += by[0];
        element.area[1] += by[1];
        for group in &mut element.groups {
            *group = fresh(group);
        }
        element.frame = element.frame.filter(|id| from.get(id).is_some());
        element.frame = element.frame.as_ref().map(&mut fresh);
        if let Form::Line(line) = &mut element.form {
            for end in &mut line.ends {
                if let Some(held) = end {
                    if from.get(&held.to).is_some() {
                        held.to = fresh(&held.to);
                    } else {
                        *end = None;
                    }
                }
            }
        }
        all.push(element);
    }
    for (id, image) in from.images() {
        let _ = canvas.add_image(id.clone(), image.clone());
    }
    let ids: Vec<Id> = all.iter().map(|e| e.id.clone()).collect();
    match canvas.add_all(all) {
        Ok(()) => ids,
        Err(_) => Vec::new(),
    }
}

/// Brings elements from the box around them into another one. Letters grow with a change of both
/// sides alike.
pub(super) fn resize(canvas: &mut Canvas, ids: &[Id], from: [f32; 4], to: [f32; 4]) {
    let share = [2, 3].map(|i| if from[i] > 0.0 { to[i] / from[i] } else { 1.0 });
    let even = (share[0] * share[1]).sqrt();
    let letters = share[1];
    canvas.change(ids, |element| {
        let [x, y, w, h] = element.area;
        // What is turned keeps its shape.
        let own = if element.angle == 0.0 {
            share
        } else {
            [even; 2]
        };
        let size = [w * own[0], h * own[1]];
        let middle = [
            to[0] + (x + w / 2.0 - from[0]) * share[0],
            to[1] + (y + h / 2.0 - from[1]) * share[1],
        ];
        let area = [
            middle[0] - size[0] / 2.0,
            middle[1] - size[1] / 2.0,
            size[0],
            size[1],
        ];
        *element = fitted(element, area);
        if let Form::Text(words) = &mut element.form {
            words.size = (words.size * letters).clamp(1.0, 1_000.0);
        }
    });
}

/// Turns elements together around a point.
pub(super) fn rotate(canvas: &mut Canvas, ids: &[Id], around: [f32; 2], by: f32) {
    canvas.change(ids, |element| {
        let [x, y, w, h] = element.area;
        let middle = turned([x + w / 2.0, y + h / 2.0], around, by);
        element.area = [middle[0] - w / 2.0, middle[1] - h / 2.0, w, h];
        element.angle = (element.angle + by).rem_euclid(std::f32::consts::TAU);
    });
}
