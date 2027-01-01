//! The chemical elements and the bonds that they usually have.

pub(super) const NAMES: &str = " H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se \
Br Kr Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm Yb Lu Hf Ta \
W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U Np Pu Am Cm Bk Cf Es Fm Md No Lr Rf Db Sg Bh Hs Mt Ds Rg Cn \
Nh Fl Mc Lv Ts Og D T ";

/// Whether this is the symbol of an element, or of heavy hydrogen.
pub(super) fn is_element(symbol: &str) -> bool {
    NAMES.split_ascii_whitespace().any(|name| name == symbol)
}

/// The numbers of bonds that an element has without a charge, for atoms that SMILES writes
/// without brackets.
pub(super) fn valences(symbol: &str) -> &'static [u8] {
    match symbol {
        "B" => &[3],
        "C" => &[4],
        "N" | "P" => &[3, 5],
        "O" => &[2],
        "S" => &[2, 4, 6],
        "F" | "Cl" | "Br" | "I" => &[1],
        _ => &[],
    }
}
