Whitespace separates terms. # starts a line comment outside quoted paths.

TERMS
(f x y)    Fixed operator f with zero or more operands.
:a  7  (- 2)  Symbolic and exact integer literals. :root is an ordinary symbol.
x          Local e-class variable. Repeated uses require the same class.
*xs        Capture or splice all remaining operands; at least one.

At most one *xs per call, anywhere. Without it, arity is exact.
Ordered calls capture the gap between fixed prefix and suffix. + and *
commute without flattening: try all distinct matches, preserving duplicates.
An unordered rest cannot be spliced into an ordered call.

DESCRIPTORS
A          Match an existing term and return bindings.
A ~ B ~ C  Match all in one e-class, read only.
A -> B     Match A, build B and merge their classes.
A <- B     B -> A.
A <-> B    Both directions independently.
[A, B]     Join compatible bindings. [] passes the input once.
{A, B}     Return matches from either branch. {} returns none.
A => B     Run B for each match of A, carrying its bindings.

Arrows act only on neighbours. A no-op merge still passes bindings.
Bare variable sources and build variables must be bound on every path.
Group members share input bindings; a failed join never undoes writes.
Lift nested groups leftmost-first around the enclosing match, check or
single rewrite. Stop at commas and =>.

TOP LEVEL
import "path"  Search the working directory, then <prefix>/share/egraph/stdlib/.
               First file wins. Load once per canonical path. Cycles are errors.
extract :root  Return the cheapest finite term in :root's class after the run.
               The host sets costs. Missing roots or no finite term are errors.


