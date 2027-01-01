//! The page `tikz` (`tikz-reader@v1`): pictures from the code of TikZ, as papers and lecture notes have
//! it. Each is drawn from the code beside it.

use rune_kit_extended::model::drawing::Tikz;

use super::Shelf;
use super::written::Texts;

const FLOW: &str = r"\begin{tikzpicture}[
    node distance=12mm and 15mm,
    step/.style={draw=blue, fill=blue!15, rounded corners, minimum width=2.4cm, minimum height=8mm},
    choice/.style={draw=orange, fill=orange!15, diamond, inner sep=1pt},
    ->, >=stealth, thick]
  \node[step] (order) {Order};
  \node[choice, below=of order] (stock) {In stock?};
  \node[step, below=of stock] (ship) {Ship};
  \node[step, right=of stock] (make) {Make};

  \draw (order) -- (stock);
  \draw (stock) -- node[right] {yes} (ship);
  \draw (stock) -- node[above] {no} (make);
  \draw (make) |- (ship);
\end{tikzpicture}
";

/// A whole document, as it is copied from a file.
const AUTOMATON: &str = r"\documentclass{standalone}
\usepackage{tikz}
\usetikzlibrary{automata, positioning}
\begin{document}
\begin{tikzpicture}[->, auto, on grid, node distance=2.6cm]
  \node[state, initial]   (q0)                {$q_0$};
  \node[state]            (q1) [right=of q0]  {$q_1$};
  \node[state, accepting] (q2) [right=of q1]  {$q_2$};

  \path (q0) edge [loop above] node {$a$} (q0)
             edge [bend left]  node {$b$} (q1)
        (q1) edge [bend left]  node {$a$} (q0)
             edge              node {$b$} (q2)
        (q2) edge [loop above] node {$a, b$} (q2);
\end{tikzpicture}
\end{document}
";

const WAVE: &str = r"\begin{tikzpicture}[scale=0.9]
  \draw[help lines] (0,-1) grid (6,2);
  \draw[->] (-0.3,0) -- (6.5,0) node[right] {$x$};
  \draw[->] (0,-1.3) -- (0,2.4) node[above] {$y$};
  \foreach \x in {2,4,6}
    \draw (\x,0.1) -- (\x,-0.1) node[below] {$\x$};

  \draw[blue, very thick, domain=0:6, samples=60]
    plot (\x, {sin(\x*60)}) node[pos=0.25, above right] {$\sin$};
  \draw[red, thick, dashed, domain=0:6, samples=60]
    plot (\x, {2*exp(-\x/2)});
  \fill[red] (0,2) circle (2pt) node[above right] {$2e^{-x/2}$};
\end{tikzpicture}
";

const TRIANGLE: &str = r"\begin{tikzpicture}
  \coordinate (A) at (0,0);
  \coordinate (B) at (4,0);
  \coordinate (C) at (0,3);

  \fill[blue!12] (A) -- (B) -- (C) -- cycle;
  \draw[thick] (A) -- node[below] {$c$} (B)
               -- node[above right] {$a$} (C)
               -- node[left] {$b$} cycle;
  \draw (0.35,0) -- (0.35,0.35) -- (0,0.35);
  \draw[red, thick] (A) -- ($(B)!(A)!(C)$) node[midway, right] {$h$};

  \foreach \p/\side in {A/below left, B/below right, C/above}
    \fill (\p) circle (2pt) node[\side] {$\p$};
\end{tikzpicture}
";

const NETWORK: &str = r"\begin{tikzpicture}[
    cell/.style={circle, draw, minimum size=7mm},
    in/.style={cell, fill=teal!20}, mid/.style={cell, fill=blue!20}, out/.style={cell, fill=orange!20}]
  \foreach \i in {1,...,3} \node[in]  (i\i) at (0,-\i)       {$x_\i$};
  \foreach \i in {1,...,4} \node[mid] (h\i) at (2.5,0.5-\i)  {};
  \foreach \i in {1,2}     \node[out] (o\i) at (5,-0.5-\i)   {$y_\i$};

  \foreach \a in {1,...,3} \foreach \b in {1,...,4}
    \draw[gray] (i\a) -- (h\b);
  \foreach \a in {1,...,4} \foreach \b in {1,2}
    \draw[gray] (h\a) -- (o\b);
\end{tikzpicture}
";

/// The drawings of the page.
pub(super) fn shelf() -> Option<Box<dyn Shelf>> {
    let page = Texts::default()
        .with::<Tikz>("Flowchart", "tikz-flow", FLOW)?
        .with::<Tikz>("Automaton", "tikz-automaton", AUTOMATON)?
        .with::<Tikz>("Curves", "tikz-wave", WAVE)?
        .with::<Tikz>("Triangle", "tikz-triangle", TRIANGLE)?
        .with::<Tikz>("Network", "tikz-network", NETWORK)?;
    Some(Box::new(page))
}
