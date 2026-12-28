# Design

## Principles

- The lab is watched, never played: nothing steers a life form. A click only picks one to
  inspect. What one changes is the lab: its settings (`Knob`) and the speed of time.
- The simulation (`sim/`) knows nothing of rendering. It advances in fixed steps of 1/60 s with a
  single seeded generator, so a seed and a set of settings always grow the same lab, whatever the
  speed it is watched at. The app runs as many steps per frame as the speed asks (at most 240,
  then it simply runs slower).

## Atoms

Four kinds, A C G T. Strands, membranes, chains, grains, messengers and stocks are made of them, and
a life form that ends gives them all back to the water. So nothing has to say how many life forms
there can be: they take each other's atoms. `max_population` only guards the machine.

Two things change their number, both counted (`Totals`, checked by a test): rays destroy some of the
loose atoms they cross, and new ones come up, charged, from the warm spots (`springs` each second)
as long as the lab holds fewer than `max_atoms`.

What is written by hand is the physics: what each atom does in a chain, how things touch, wear and
drift, and what each triplet means. The aim is to write as little as possible of what life forms do.

## The code

A strand is read three atoms by three (`code.rs`). The first two say which of 16 instructions it
is, the third on what:

| | A | C | G | T |
|---|---|---|---|---|
| A counts | charge = grains *x* nearby | add *n* | subtract *n* | divide by *n* |
| C makes | attach atom *x* to the chain aimed at | release grains *x*: one, plus the charge | aim side *x* | tune to grain *x* |
| G compares | if charge ≥ *n* | if charge < *n* | if a grain *x* is near | if none is |
| T leads the thread | marker *x* | jump to marker *x* | wait for a grain *x* | copy up to marker *x*, or the whole line if there is none ahead |

| Third atom | Number | Grain, and what a chain tuned to it feels | Atom in a chain | Side |
|---|---|---|---|---|
| A | 1 | food (loose atoms) | pushes | front |
| C | 2 | light (rays, and the sun a little) | feels | left |
| G | 3 | heat | burns, for energy | right |
| T | 4 | touch (another membrane, a wall) | grips loose atoms | back |

A false condition skips the next instruction. At the end the ribosome starts again. Every triplet
means something, so no strand is invalid; jumps aim at markers and not at distances, so they
survive an insertion.

## The cell

`cell.rs`; places are relative to the body, of radius 1.

- **Ribosomes** are the threads: each slides along a line at 5 to 9 instructions per second and has
  one number, its charge. The first reads the strand, the second reads messengers.
- **Chains**, one per side, up to 6 atoms, are all the organs there are. A chain with C and A feels
  and pushes by itself, with no ribosome in between: nobody listed that organ.
- **Grains** are single atoms that carry a signal. They drift at random for 3 s, and excite the
  first chain tuned to them they touch: where things are is how they are wired.
- **Messengers** are copies of a few instructions (`copy up to marker`). They drift until the free
  ribosome reads them, four times at most, then go back to the stock.

- **The membrane** is a ring of 24 plates, one atom each. Wear and rays break some off, wherever a
  ray crosses. A grain that drifts to a hole plugs it, whatever its kind: a code that releases none
  lets its membrane go. Under 10 plates, nothing holds.

An excited chain pushes, one unit per A. On a side it pushes its side forward, so the body turns
away; at the back it pushes ahead; at the front it pushes backwards (`LifeForm::swim`).

`ancestors.rs` holds the four strands written by hand. A new lab opens with half of them, half of
strands drawn at random.

## Copies

One instruction, `copy up to marker x`, makes them all. What it gives depends on what is copied, and
on where the copy goes:

- **a few instructions** make a messenger, read by the second ribosome;
- **the whole strand**, when there is no marker *x* ahead, is a daughter strand: it takes its atoms
  from the stock, three per second, each with a chance of error, more in warm water. Once it is whole
  and the stock holds a second membrane, the cell splits in two (`Cell::split`), and shares its stock,
  its energy and its messengers;
- **a messenger that copies itself whole** multiplies in the cell, up to the room there is, and uses
  its atoms: a virus. Nothing in the code knows that word.

A messenger gets out through a hole of the membrane, or where a chain with A and T beats close to it.
The strand of the dead breaks into pieces of 3 to 6 instructions (`shatter`). A piece in the water gets
into a cell through a hole, or by a grip, and is then a messenger like any other. Left alone for 45 s,
it comes apart.

## Energy

Atoms go round, energy goes through. Every atom in the water or in a stock is charged or spent
(`LooseAtom::charged`, `Cell::charged`). Warmth, the sun and the rays charge the spent ones
(`World::shine`): nothing else brings energy into the lab, and `power` sets how much.

A cell burns a charged atom now and then, faster with each G in its chains, and lets it go, spent
(`Cell::burn`). Everything costs: living, reading, releasing a grain, attaching or copying an atom,
pushing, mending. What a G does was the last blank of the chains: burn.

At zero the ribosomes stop, chains no longer feel or beat, the membrane and the chains let go. One
charged atom burnt in time saves it. Otherwise it crumbles, and its atoms feed the others.

Two ways of living came out of it, in runs of an hour: long chains of G and T that sit and grip
what drifts by, and swimmers. Loose atoms drift slowly (`SETTLED`): faster, sitting always wins;
much slower, everyone starves.

## Wear

The membrane wears by itself, and only grains mend it, along with a rare atom of the stock that
happens there. A life form that no longer eats runs out, and crumbles. Nothing dies of old age. Ends fall off chains with time, so a code must
come back to what it built.

A body takes in the loose atoms it touches, up to the room it has; a chain with T reaches further.

## The body

What a strand is made of gives its body (`Traits::of`), with a price for each gain:

- length: size, a stronger membrane and more room, but more atoms for each child;
- C and G against A and T: a tight strand resists harm but reads slowly;
- A and G against C and T: a thick membrane, or room for more atoms;
- the balance of atoms: hue; the number of `attach`: lobes.

## The strand in space

The line is folded once, at birth (`fold.rs`): each atom bends it by its own angle, then it settles
so that no two atoms overlap, in a circle that fits in the body. `LifeForm::atom_position` says
where an atom is in the lab, for the rays that hit it and for the view that draws it: what one sees
is what is harmed.

## The water

`basin.rs` gives its shape (square, round, corridor, ring, two pools joined by a passage), its edges
(walls, or endless where they are straight: the square, the corridor's ends) and its current. A
shape is a distance to its edge, and that is all the walls need. Across an endless edge, life forms
neither touch nor feel each other.

Three warm spots wander on closed paths (`water.rs`). Warmth speeds the reading up and shakes atoms
out, and strands copied there get more errors. The sun rises and sets (`day`), and is felt as a faint light.

## Fusion

Two grown, rested life forms that touch make a child if both stocks together hold the atoms of its
strand and of its membrane (`World::touch`, `dna::fuse`). Splitting copies a code, fusion mixes two:

1. each parent's strand is copied, each atom miscopied with probability `copy_error`, and holes
   filled at random;
2. the copies are crossed over at 1 to 3 random points; past the end of the shorter one, the child
   follows the parent it was on;
3. 8 % chance that 1 to 4 instructions are written twice, 8 % that as many are lost;
4. 3 % chance that one instruction's atoms are reversed.

Each parent pays half of the strand, then gives a quarter of its stock. A strand holds 6 to 40
instructions. The parents stay, and rest for a time their length gives
(times the `fusion_rest` setting). The child is born at 45 % of its size, grows for 4 s, and rests
before its first fusion.

## Rays

A Poisson process (`ray_rate` per second) of bands across the whole square, each with a random
center, angle, width, strength and duration around the settings' means, flashing in and fading
out. A life form in a band loses `strength × intensity` membrane per second. Each atom inside the
band is harmed with probability `ray_mutagen × strength / 100 × intensity × (1 − stability) / 54`
per second: swapped for one of the stock six times in ten, torn out otherwise. A ray also breaks the
ends of the chains it crosses and knocks ribosomes off their line. A membrane worn to zero ruptures.

## The view

The zoom goes from the whole square to 40 times closer. Strands fade in between ×1.8 and ×4; atoms
have a color and a shape each (A triangle, C square, G hexagon, T disc), a hole is a red ring, and
the bonds inside an instruction are thicker than those between two. What is out of the window is not
drawn. Chains show from afar; grains, messengers and ribosomes with the strand. `cargo run --features shots -- --shots <folder>` saves pictures of each level.

## Contacts

Life forms are sorted into 48-unit cells each step; only pairs in the same or neighboring cells
are tested. The same cells tell which body a loose atom touches.

## Headless

`technogenesis-headless` runs several labs on Tokio's blocking pool (one per seed), reporting through a
channel; Ctrl+C stops them and still prints the summary. Tokio is not in the web build.
