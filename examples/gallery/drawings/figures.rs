//! The texts of the figures and the diagrams of sets on the page `geometry`, with made-up data. The tests
//! of the view draw them too.

/// A right triangle with its angles and lengths.
pub const TRIANGLE: &str = r#"scale 68
unit "cm"

A at 0, 0
B at 4, 0
C at 0, 3

polygon A, B, C filled color 1
angle B, A, C
angle C, B, A filled color 2
angle A, C, B filled color 3
length A, B
length C, A
length B, C
"#;

/// The three medians of a triangle, which cross in one point, and one height.
pub const MEDIANS: &str = r#"scale 54

A at 0, 0
B at 6, 0
C at 2, 4
D between A, B 0.5
E between B, C 0.5
F between C, A 0.5
S crossing A, E and B, F dot
H foot C on A, B

polygon A, B, C
segment A, E color 1
segment B, F color 1
segment C, D color 1
segment C, H "h" help dashed
angle B, H, C
equal A, D
equal D, B
equal B, E strokes 2
equal E, C strokes 2
equal C, F strokes 3
equal F, A strokes 3
brace A, B "c = 6"
"#;

/// The first construction of Euclid: two circles give a triangle with three equal sides.
pub const EUCLID: &str = r#"A at 0, 0
B at 2.5, 0
C circles A, B and B, A

circle A, B help
circle B, A help
polygon A, B, C filled color 1
equal A, B
equal B, C
equal C, A
"#;

/// Sine and cosine in the unit circle.
pub const UNIT_CIRCLE: &str = r#"scale 140
axes -1.4 to 1.4, -1.2 to 1.2 grid

O at 0, 0 ""
I at 1, 0 ""
P turned I about O 35 dot
Q foot P on O, I ""

circle O, I
angle I, O, P "α" filled color 3
segment O, P "1"
segment O, Q "cos α" color 1 other-side
segment Q, P "sin α" color 2 other-side
"#;

/// Three functions on the axes of a school book.
pub const CURVES: &str = r#"axes -3 to 5, -2.5 to 4 grid

S at 1, -1 dot
N at 2.414214, 0 "" dot
M at -0.414214, 0 "" dot

curve 0.5(x - 1)^2 - 1 from -3 to 5 "f" color 1
curve 1/x from -3 to 5 "g" color 2
curve 0.5x + 1 from -3 to 5 "h" dashed color 3
"#;

/// The sum of two vectors.
pub const VECTORS: &str = r#"scale 68

O at 0, 0
A at 3, 1 ""
B at 1, 2.5 ""
C at 4, 3.5 ""

arrow O, A "a" color 1
arrow O, B "b" color 2
arrow O, C "a + b" color 3
segment A, C help dashed
segment B, C help dashed
angle A, O, B
"#;

/// Two sets with what is in them.
pub const ANIMALS: &str = r#"around "Animals"
M set "Mammals"
S set "Swimmers"

in M: Horse, Fox, Mouse
in S: Trout, Shark
in M, S: Dolphin, Whale
outside: Eagle
"#;

/// Three sets of ideas, counted.
pub const IDEAS: &str = r#"U set "Useful"
P set "Possible"
A set "Affordable"

in U value 12
in P value 9
in A value 7
in U, P value 5
in U, A value 3
in P, A value 4
in U, P, A value 2: Build these now
"#;

/// What four people can do, for each combination of them.
pub const SKILLS: &str = r#"Ada set
Ben set
Cleo set
Dan set

in Ada value 6
in Ben value 5
in Ada, Ben value 3
in Cleo value 4
in Ada, Cleo value 2
in Ben, Cleo value 4
in Ada, Ben, Cleo value 1
in Dan value 7
in Ada, Dan value 3
in Ben, Dan value 2
in Ada, Ben, Dan value 1
in Cleo, Dan value 5
in Ada, Cleo, Dan value 2
in Ben, Cleo, Dan value 1
in Ada, Ben, Cleo, Dan value 2
"#;

/// Two sets with areas as large as their numbers.
pub const READERS: &str = r#"in-proportion
N set "Newsletter"
C set "Customers"

in N value 1200
in C value 340
in N, C value 160
"#;

/// What is in the first set and in at least one of the others.
pub const RESULT: &str = r#"A set
B set
C set

in A, B marked
in A, C marked
in A, B, C marked
"#;
