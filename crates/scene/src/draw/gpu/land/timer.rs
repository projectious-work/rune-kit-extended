//! How long the graphics card works on each step of a landscape, while somebody wants to know.
//!
//! Nothing waits: the times of a frame arrive some frames later. Each slot goes one state further
//! with every frame, because some graphics cards only know the times once they are done.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

use rune::compose::PaintFrame;
use rune::wgpu;

use crate::draw::land::{STEPS, Step, Timing};

/// The most passes of one frame that are measured.
const PASSES: u32 = 32;
const BYTES: u64 = PASSES as u64 * 16;
/// How many frames may be on their way.
const SLOTS: usize = 8;

const WAITS: u8 = 0;
const DONE: u8 = 1;
const FAILED: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Free,
    /// Its passes are in the frame before.
    Written,
    /// The card has not finished them.
    Working,
    /// The times are in the buffer once the frame before is done.
    Copied,
    /// The buffer is on its way.
    Mapping,
}

struct Slot {
    state: State,
    queries: wgpu::QuerySet,
    ticks: wgpu::Buffer,
    read: wgpu::Buffer,
    steps: RefCell<Vec<Step>>,
    ready: Arc<AtomicU8>,
    round: u32,
}

/// Measures the passes of landscapes.
pub(super) struct Timer {
    timing: Rc<RefCell<Timing>>,
    slots: Vec<Slot>,
    /// The slot of the current frame.
    now: Option<usize>,
}

impl Slot {
    fn new(device: &wgpu::Device) -> Slot {
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("land times"),
                size: BYTES,
                usage,
                mapped_at_creation: false,
            })
        };
        Slot {
            state: State::Free,
            queries: device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("land times"),
                ty: wgpu::QueryType::Timestamp,
                count: PASSES * 2,
            }),
            ticks: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            read: buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST),
            steps: RefCell::default(),
            ready: Arc::default(),
            round: 0,
        }
    }

    /// Goes on from the state after the frame before.
    fn advance(&mut self, f: &mut PaintFrame<'_>, timing: &RefCell<Timing>) {
        let ready = self.ready.load(Ordering::Acquire);
        let tell = || {
            self.ready.store(WAITS, Ordering::Release);
            Arc::clone(&self.ready)
        };
        let count = self.steps.borrow().len() as u32 * 2;
        self.state = match self.state {
            State::Written => {
                let ready = tell();
                f.queue
                    .on_submitted_work_done(move || ready.store(DONE, Ordering::Release));
                State::Working
            }
            State::Working if ready == DONE => {
                f.encoder
                    .resolve_query_set(&self.queries, 0..count, &self.ticks, 0);
                let size = u64::from(count) * 8;
                f.encoder
                    .copy_buffer_to_buffer(&self.ticks, 0, &self.read, 0, size);
                State::Copied
            }
            State::Copied => {
                let ready = tell();
                self.read
                    .slice(..)
                    .map_async(wgpu::MapMode::Read, move |own| {
                        let own = if own.is_ok() { DONE } else { FAILED };
                        ready.store(own, Ordering::Release);
                    });
                State::Mapping
            }
            State::Mapping if ready == DONE => {
                if let Ok(bytes) = self.read.slice(..).get_mapped_range() {
                    let ticks: Vec<u64> = bytes
                        .as_chunks::<8>()
                        .0
                        .iter()
                        .take(count as usize)
                        .map(|own| u64::from_le_bytes(*own))
                        .collect();
                    let period = f64::from(f.queue.get_timestamp_period());
                    let mut timing = timing.borrow_mut();
                    if timing.round == self.round {
                        timing.add(&self.steps.borrow(), &ticks, period);
                    }
                }
                self.read.unmap();
                State::Free
            }
            State::Mapping if ready == FAILED => State::Free,
            state => state,
        };
    }
}

impl Timer {
    pub(super) fn new(timing: Rc<RefCell<Timing>>) -> Timer {
        Timer {
            timing,
            slots: Vec::new(),
            now: None,
        }
    }

    /// Starts a frame.
    pub(super) fn begin(&mut self, f: &mut PaintFrame<'_>) {
        self.now = None;
        let (on, round) = {
            let timing = self.timing.borrow();
            (timing.on, timing.round)
        };
        if !on {
            self.slots.clear();
            return;
        }
        if !f
            .device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
        {
            return;
        }
        for slot in &mut self.slots {
            slot.advance(f, &self.timing);
        }
        let free = |slot: &Slot| slot.state == State::Free;
        self.now = self.slots.iter().position(free).or_else(|| {
            (self.slots.len() < SLOTS).then(|| {
                self.slots.push(Slot::new(f.device));
                self.slots.len() - 1
            })
        });
        if let Some(slot) = self.now.and_then(|at| self.slots.get_mut(at)) {
            slot.state = State::Written;
            slot.round = round;
            slot.steps.borrow_mut().clear();
        }
    }

    /// Whether this frame is measured.
    pub(super) fn runs(&self) -> bool {
        self.now.is_some()
    }

    /// Where the next pass puts its times.
    pub(super) fn of(&self, step: Step) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let slot = self.now.and_then(|at| self.slots.get(at))?;
        let mut steps = slot.steps.borrow_mut();
        let at = steps.len() as u32;
        if at >= PASSES {
            return None;
        }
        steps.push(step);
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &slot.queries,
            beginning_of_pass_write_index: Some(at * 2),
            end_of_pass_write_index: Some(at * 2 + 1),
        })
    }
}

const _: () = assert!(STEPS <= PASSES as usize);
