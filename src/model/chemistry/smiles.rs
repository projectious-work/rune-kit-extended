//! The reader of SMILES, by the rules of OpenSMILES.

use std::collections::BTreeMap;

use super::elements::{is_element, valences};
use super::structure::{Atom, Bond, Order, Sides, Structure, Turn};
use super::{ChemistryError, MAX_ATOMS, MAX_DEPTH, characters, kekule, rings};

/// The bond that a text gives before an atom or the number of a ring.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sign {
    /// None: single, or aromatic between aromatic atoms.
    Open,
    Order(Order),
    Aromatic,
    /// Single; the second atom lies above the first one (`/`), or below (`\`).
    Up(bool),
}

/// A ring that waits for its other end.
struct Ring {
    atom: usize,
    sign: Sign,
    index: usize,
    /// Its place among the neighbors of the atom.
    slot: usize,
}

#[derive(Default)]
struct Reader {
    letters: Vec<char>,
    next: usize,
    atoms: Vec<Atom>,
    /// Whether an atom was written without brackets, so that its hydrogen is understood.
    bare: Vec<bool>,
    soft: Vec<bool>,
    /// Whether an atom follows another one in the text. The other end of a ring is none.
    follows: Vec<bool>,
    bonds: Vec<Bond>,
    signs: Vec<Sign>,
    /// The neighbors in the order of the text; `usize::MAX` waits for the end of a ring.
    around: Vec<Vec<Option<usize>>>,
    rings: BTreeMap<u32, Ring>,
}

const WAITS: usize = usize::MAX;

pub(super) fn read(source: &str) -> Result<Structure, ChemistryError> {
    let mut reader = Reader {
        letters: characters(source)?,
        ..Reader::default()
    };
    reader.run()?;
    reader.finish()
}

impl Reader {
    fn peek(&self) -> Option<char> {
        self.letters.get(self.next).copied()
    }

    fn wrong(&self) -> ChemistryError {
        ChemistryError::Character { index: self.next }
    }

    fn run(&mut self) -> Result<(), ChemistryError> {
        // Blanks around the text are no part of it; what follows a blank is a name.
        while self.peek().is_some_and(char::is_whitespace) {
            self.next += 1;
        }
        let mut last: Option<usize> = None;
        let mut branches: Vec<(usize, usize)> = Vec::new();
        let mut sign = Sign::Open;
        let mut waiting = false;
        while let Some(c) = self.peek() {
            match c {
                '(' => {
                    let at = last.filter(|_| !waiting).ok_or_else(|| self.wrong())?;
                    if branches.len() >= MAX_DEPTH {
                        return Err(ChemistryError::TooLarge { limit: "levels" });
                    }
                    branches.push((at, self.next));
                    self.next += 1;
                }
                ')' => {
                    let index = self.next;
                    if waiting {
                        return Err(self.wrong());
                    }
                    let back = branches.pop().ok_or(ChemistryError::Bracket { index })?;
                    last = Some(back.0);
                    self.next += 1;
                }
                '.' => {
                    if waiting || last.is_none() {
                        return Err(self.wrong());
                    }
                    last = None;
                    self.next += 1;
                }
                '-' | '=' | '#' | '$' | ':' | '/' | '\\' => {
                    if waiting || last.is_none() {
                        return Err(self.wrong());
                    }
                    sign = sign_of(c);
                    waiting = true;
                    self.next += 1;
                }
                '%' | '0'..='9' => {
                    let at = last.ok_or_else(|| self.wrong())?;
                    self.ring(at, sign)?;
                    (sign, waiting) = (Sign::Open, false);
                }
                c if c.is_whitespace() => break,
                _ => {
                    let atom = self.atom()?;
                    if let Some(from) = last {
                        self.join(from, atom, sign);
                    }
                    (last, sign, waiting) = (Some(atom), Sign::Open, false);
                }
            }
        }
        if let Some((_, index)) = branches.pop() {
            return Err(ChemistryError::Bracket { index });
        }
        if waiting || last.is_none() {
            let index = self.next.saturating_sub(1);
            return Err(ChemistryError::Character { index });
        }
        match self.rings.values().next() {
            Some(ring) => Err(ChemistryError::OpenRing { index: ring.index }),
            None => Ok(()),
        }
    }

    fn join(&mut self, from: usize, to: usize, sign: Sign) {
        self.around[from].push(Some(to));
        self.around[to].insert(0, Some(from));
        self.follows[to] = true;
        self.bond(from, to, sign);
    }

    fn bond(&mut self, from: usize, to: usize, sign: Sign) {
        let order = match sign {
            Sign::Order(order) => order,
            _ => Order::Single,
        };
        self.bonds.push(Bond::new(from, to, order));
        self.signs.push(sign);
    }

    /// Opens or closes a ring at an atom.
    fn ring(&mut self, atom: usize, sign: Sign) -> Result<(), ChemistryError> {
        let index = self.next;
        let digit = |c: Option<&char>| c.and_then(|c| c.to_digit(10));
        let number = if self.peek() == Some('%') {
            let two = [1, 2].map(|k| digit(self.letters.get(index + k)));
            let [Some(tens), Some(ones)] = two else {
                return Err(self.wrong());
            };
            self.next += 3;
            10 * tens + ones
        } else {
            self.next += 1;
            digit(self.letters.get(index)).ok_or(ChemistryError::Character { index })?
        };
        let Some(open) = self.rings.remove(&number) else {
            let slot = self.around[atom].len();
            self.around[atom].push(Some(WAITS));
            let ring = Ring {
                atom,
                sign,
                index,
                slot,
            };
            self.rings.insert(number, ring);
            return Ok(());
        };
        let twice = self
            .bonds
            .iter()
            .any(|b| b.ends == [open.atom, atom] || b.ends == [atom, open.atom]);
        if open.atom == atom || twice {
            return Err(ChemistryError::Character { index });
        }
        self.around[open.atom][open.slot] = Some(atom);
        self.around[atom].push(Some(open.atom));
        if sign == Sign::Open {
            self.bond(open.atom, atom, open.sign);
        } else {
            self.bond(atom, open.atom, sign);
        }
        Ok(())
    }

    fn atom(&mut self) -> Result<usize, ChemistryError> {
        if self.atoms.len() >= MAX_ATOMS {
            return Err(ChemistryError::TooLarge { limit: "atoms" });
        }
        let index = self.next;
        let Some(c) = self.peek() else {
            return Err(self.wrong());
        };
        if c == '[' {
            return self.bracket();
        }
        let two: String = self.letters[index..].iter().take(2).collect();
        let (symbol, soft) = match c {
            _ if two == "Cl" || two == "Br" => (two, false),
            'B' | 'C' | 'N' | 'O' | 'P' | 'S' | 'F' | 'I' | '*' => (c.to_string(), false),
            'b' | 'c' | 'n' | 'o' | 'p' | 's' => (c.to_ascii_uppercase().to_string(), true),
            c if c.is_ascii_alphabetic() => return Err(ChemistryError::Element { index }),
            _ => return Err(self.wrong()),
        };
        self.next += symbol.len();
        let bare = symbol != "*";
        let atom = Atom {
            symbol,
            ..Atom::default()
        };
        Ok(self.add(atom, bare, soft))
    }

    fn add(&mut self, atom: Atom, bare: bool, soft: bool) -> usize {
        self.atoms.push(atom);
        self.bare.push(bare);
        self.soft.push(soft);
        self.follows.push(false);
        self.around.push(Vec::new());
        self.atoms.len() - 1
    }

    /// A number of up to `most` digits.
    fn number(&mut self, most: usize) -> Option<u32> {
        let mut out = None;
        for _ in 0..most {
            let Some(digit) = self.peek().and_then(|c| c.to_digit(10)) else {
                break;
            };
            out = Some(out.unwrap_or(0) * 10 + digit);
            self.next += 1;
        }
        out
    }

    /// `[isotope symbol chirality hydrogen charge class]`.
    fn bracket(&mut self) -> Result<usize, ChemistryError> {
        let open = self.next;
        self.next += 1;
        let isotope = self.number(3).unwrap_or(0);
        let (symbol, soft) = self.symbol()?;
        let clockwise = self.chirality()?;
        let hydrogens = if self.peek() == Some('H') {
            self.next += 1;
            self.number(1).unwrap_or(1)
        } else {
            0
        };
        let charge = self.charge()?;
        if self.peek() == Some(':') {
            self.next += 1;
            // The number of the atom in a reaction, which a drawing does not need.
            if self.number(4).is_none() {
                return Err(self.wrong());
            }
        }
        match self.peek() {
            Some(']') => self.next += 1,
            None => return Err(ChemistryError::Bracket { index: open }),
            Some(_) => return Err(self.wrong()),
        }
        let turn = clockwise.map(|clockwise| Turn {
            around: Vec::new(),
            clockwise,
        });
        let atom = Atom {
            symbol,
            isotope: isotope as u16,
            charge,
            hydrogens: hydrogens as u8,
            turn,
            ..Atom::default()
        };
        Ok(self.add(atom, false, soft))
    }

    fn symbol(&mut self) -> Result<(String, bool), ChemistryError> {
        let index = self.next;
        let rest: Vec<char> = self.letters[index..].iter().take(2).copied().collect();
        if rest.first() == Some(&'*') {
            self.next += 1;
            return Ok(("*".into(), false));
        }
        for count in [2, 1] {
            let Some(name) = rest.get(..count) else {
                continue;
            };
            let name: String = name.iter().collect();
            if is_element(&name) {
                self.next += count;
                return Ok((name, false));
            }
            if matches!(
                &*name,
                "se" | "as" | "te" | "b" | "c" | "n" | "o" | "p" | "s"
            ) {
                self.next += count;
                let mut whole = name[..1].to_ascii_uppercase();
                whole.push_str(&name[1..]);
                return Ok((whole, true));
            }
        }
        Err(ChemistryError::Element { index })
    }

    fn chirality(&mut self) -> Result<Option<bool>, ChemistryError> {
        if self.peek() != Some('@') {
            return Ok(None);
        }
        let index = self.next;
        self.next += 1;
        let clockwise = self.peek() == Some('@');
        if clockwise {
            self.next += 1;
        }
        // Forms such as @TB1 or @SP2 need other drawings than wedges.
        let next = self.letters.get(self.next..self.next + 2);
        let named = next.is_some_and(|n| n.iter().all(char::is_ascii_uppercase));
        if named {
            return Err(ChemistryError::Unsupported { index });
        }
        Ok(Some(clockwise))
    }

    fn charge(&mut self) -> Result<i8, ChemistryError> {
        let Some(sign @ ('+' | '-')) = self.peek() else {
            return Ok(0);
        };
        let index = self.next;
        self.next += 1;
        let mut size = 1;
        if let Some(number) = self.number(2) {
            size = number;
        } else {
            while self.peek() == Some(sign) {
                size += 1;
                self.next += 1;
            }
        }
        if size > 15 {
            return Err(ChemistryError::Character { index });
        }
        let size = size as i8;
        Ok(if sign == '+' { size } else { -size })
    }

    fn finish(mut self) -> Result<Structure, ChemistryError> {
        let all = rings::rings(self.atoms.len(), &self.bonds)?;
        let mut in_ring = vec![false; self.bonds.len()];
        for bond in all.iter().flat_map(|ring| ring_bonds(ring, &self.bonds)) {
            in_ring[bond] = true;
        }
        let soft_bond = |at: usize, reader: &Reader| {
            let both = reader.bonds[at].ends.iter().all(|e| reader.soft[*e]);
            let sign = reader.signs[at];
            sign == Sign::Aromatic || (sign == Sign::Open && both && in_ring[at])
        };
        let soft: Vec<bool> = (0..self.bonds.len()).map(|b| soft_bond(b, &self)).collect();
        self.double_bonds(&soft)?;
        self.hydrogens();
        let aromatic =
            |ring: &Vec<usize>| ring_bonds(ring, &self.bonds).iter().all(|bond| soft[*bond]);
        let aromatic = all.iter().filter(|ring| aromatic(ring)).cloned().collect();
        // Small rings leave their double bonds no choice.
        let small = |b: &Bond| {
            let mut rings = all.iter().filter(|r| r.len() < 8);
            rings.any(|r| b.ends.iter().all(|e| r.contains(e)))
        };
        let small: Vec<bool> = self.bonds.iter().map(small).collect();
        let sides = self.sides(&small);
        for (at, atom) in self.atoms.iter_mut().enumerate() {
            let Some(turn) = &mut atom.turn else {
                continue;
            };
            let mut around = std::mem::take(&mut self.around[at]);
            if atom.hydrogens == 1 || around.len() == 3 {
                // The hydrogen stands directly behind the atom. A pair of electrons, as in
                // sulfoxides, always takes the second place, as other programs read it.
                let first = self.follows[at];
                around.insert(
                    usize::from((first || atom.hydrogens == 0) && !around.is_empty()),
                    None,
                );
            }
            turn.around = around;
            if turn.around.len() != 4 || atom.hydrogens > 1 {
                atom.turn = None;
            }
        }
        Ok(Structure {
            atoms: self.atoms,
            bonds: self.bonds,
            aromatic,
            circles: Vec::new(),
            rings: all,
            sides,
            unshown: 0,
        })
    }

    /// Shares out the double bonds of aromatic rings.
    fn double_bonds(&mut self, soft: &[bool]) -> Result<(), ChemistryError> {
        let mut used = vec![0_u8; self.atoms.len()];
        for bond in &self.bonds {
            for end in bond.ends {
                used[end] = used[end].saturating_add(bond.order.count());
            }
        }
        let needs: Vec<bool> = (0..self.atoms.len())
            .map(|at| self.soft[at] && needs_double(&self.atoms[at], used[at]))
            .collect();
        let mut around = vec![Vec::new(); self.atoms.len()];
        for (at, bond) in self.bonds.iter().enumerate() {
            let [a, b] = bond.ends;
            if soft[at] && needs[a] && needs[b] {
                around[a].push(b);
                around[b].push(a);
            }
        }
        let partner = kekule::pairs(&around);
        if (0..needs.len()).any(|at| needs[at] && partner[at].is_none()) {
            return Err(ChemistryError::Aromatic);
        }
        for bond in &mut self.bonds {
            if partner[bond.ends[0]] == Some(bond.ends[1]) {
                bond.order = Order::Double;
            }
        }
        Ok(())
    }

    /// Adds the hydrogen that atoms without brackets do not name.
    fn hydrogens(&mut self) {
        let mut used = vec![0_u8; self.atoms.len()];
        for bond in &self.bonds {
            for end in bond.ends {
                used[end] = used[end].saturating_add(bond.order.count());
            }
        }
        for (at, atom) in self.atoms.iter_mut().enumerate() {
            // Aromatic nitrogen names its hydrogen: [nH].
            if self.bare[at] && (!self.soft[at] || atom.symbol == "C") {
                let usual = valences(&atom.symbol).iter().find(|v| **v >= used[at]);
                atom.hydrogens = usual.map_or(0, |v| v - used[at]);
            }
        }
    }

    /// The double bonds of which the text says how their neighbors stand.
    fn sides(&self, small: &[bool]) -> Vec<Sides> {
        // Whether `outer` lies above `inner`, by the sign of the bond between them.
        let above = |inner: usize, bond: usize| {
            let Sign::Up(up) = self.signs[bond] else {
                return None;
            };
            let [first, _] = self.bonds[bond].ends;
            Some((
                self.bonds[bond].other(inner),
                if first == inner { up } else { !up },
            ))
        };
        let mut around = vec![Vec::new(); self.atoms.len()];
        for (at, bond) in self.bonds.iter().enumerate() {
            around[bond.ends[0]].push(at);
            around[bond.ends[1]].push(at);
        }
        let doubles = self.bonds.iter().enumerate();
        let doubles = doubles.filter(|(at, b)| b.order == Order::Double && !small[*at]);
        doubles
            .filter_map(|(at, bond)| {
                let outer = bond
                    .ends
                    .map(|end| around[end].iter().find_map(|b| above(end, *b)));
                let [Some((a, high)), Some((b, low))] = outer else {
                    return None;
                };
                Some(Sides {
                    bond: at,
                    outer: [a, b],
                    same: high == low,
                })
            })
            .collect()
    }
}

fn sign_of(c: char) -> Sign {
    match c {
        '=' => Sign::Order(Order::Double),
        '#' => Sign::Order(Order::Triple),
        '$' => Sign::Order(Order::Quadruple),
        ':' => Sign::Aromatic,
        '/' => Sign::Up(true),
        '\\' => Sign::Up(false),
        _ => Sign::Order(Order::Single),
    }
}

/// Whether an aromatic atom with `used` single bonds takes part in a double bond, or gives a pair
/// of its electrons to the ring instead.
fn needs_double(atom: &Atom, used: u8) -> bool {
    let all = used.saturating_add(atom.hydrogens);
    match (&*atom.symbol, atom.charge) {
        ("C", 0) => all <= 3,
        ("N" | "P" | "As", 0) | ("O" | "S" | "Se" | "Te", 1) => all == 2,
        ("N" | "P" | "As", 1) => all == 3,
        _ => false,
    }
}

/// The bonds between the neighbors of a ring.
pub(super) fn ring_bonds(ring: &[usize], bonds: &[Bond]) -> Vec<usize> {
    let next = |at: usize| ring[(at + 1) % ring.len()];
    let pairs: Vec<[usize; 2]> = (0..ring.len()).map(|at| [ring[at], next(at)]).collect();
    let is = |b: &Bond| {
        pairs
            .iter()
            .any(|[p, q]| b.ends == [*p, *q] || b.ends == [*q, *p])
    };
    let found = bonds.iter().enumerate().filter(|(_, b)| is(b));
    found.map(|(at, _)| at).collect()
}
