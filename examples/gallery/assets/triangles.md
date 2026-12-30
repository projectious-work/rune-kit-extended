# Right triangles

Numbers come from the document itself: put a theorem before the first one, and every reference follows. See @sec:sides for the sides and @sec:circle for the unit circle.

## Sides {#sec:sides}

> [!definition] Right triangle {#def:right}
> A triangle is *right* if one of its angles measures $90^\circ$. The side opposite this angle is the *hypotenuse* $c$, the others are the *legs* $a$ and $b$, as in @fig:triangle.

![A right triangle with its square corner at the left](triangle.png){#fig:triangle}

> [!theorem] Pythagoras {#thm:pythagoras}
> In a right triangle with the legs $a$ and $b$ and the hypotenuse $c$
>
> $$
> a^2 + b^2 = c^2 \label{eq:sides}
> $$

> [!proof] @thm:pythagoras
> Four copies of the triangle fill a square with the side $a + b$ up to a square with the side $c$. Comparing the areas gives $(a + b)^2 = c^2 + 4 \cdot \frac{ab}{2}$, and so @eq:sides.

> [!corollary] {#cor:longest}
> The hypotenuse is longer than each leg.

> [!lemma] Altitude {#lem:altitude}
> The altitude $h$ on the hypotenuse cuts it into $p$ and $q$ with
>
> $$
> h^2 = p \, q \label{eq:altitude}
> $$

| $a$ | $b$ | $c$ |
|----:|----:|----:|
|   3 |   4 |   5 |
|   5 |  12 |  13 |
|   8 |  15 |  17 |

Table: Triangles whose sides are whole numbers {#tbl:whole}

## The unit circle {#sec:circle}

> [!theorem] {#thm:circle}
> For every angle $\alpha$
>
> $$
> \sin^2 \alpha + \cos^2 \alpha = 1 \label{eq:circle}
> $$

> [!proof] @thm:circle
> The radius of the unit circle is the hypotenuse of a right triangle with the legs $\sin \alpha$ and $\cos \alpha$, so that $\sin^2 \alpha + \cos^2 \alpha \overset{\eqref{eq:sides}}{=} 1$ by @thm:pythagoras.

> [!example] {#exa:five}
> For $a = 3$ and $b = 4$, the first line of @tbl:whole, @eq:sides gives $c = 5$.

> [!remark]
> [@eq:sides; @eq:altitude; @eq:circle] are all that is needed here. They come from [@thm:pythagoras; @thm:circle; @lem:altitude], and @cor:longest from @thm:pythagoras alone.
