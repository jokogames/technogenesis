# Design

## Principles

- The lab is watched, never played: nothing steers a life form. A click only picks one to
  inspect. What one changes is the lab: its settings (`Knob`) and the speed of time.
- The simulation (`sim/`) knows nothing of rendering. It advances in fixed steps of 1/60 s with a
  single seeded generator, so a seed and a set of settings always grow the same lab, whatever the
  speed it is watched at. The app runs as many steps per frame as the speed asks (at most 240,
  then it simply runs slower).

## The code

A strand is a line of atoms, A C G T, read three by three (`code.rs`). The first two atoms say
which of 16 instructions it is, the third its strength, 1 (A) to 4 (T). The first atom alone gives
the family, so a mutation there changes the most and one on the third only nudges:

| | A | C | G | T |
|---|---|---|---|---|
| A moves | swim | turn left | turn right | brake |
| C acts on the body | mend membrane | open to fusion | attract atoms | curl its strand |
| G turns towards | another form | away from light | the warm | the cold |
| T decides | if light | if a neighbor | if hurt | repeat |

A false condition skips as many instructions as its strength. A repeat goes back as many, once per
pass, so the end is always reached. Every triplet means something: no strand is invalid.

`TAG GCA AAT CTC TGA CAG GAA CCC AAA` reads: if light (else skip 3), back to the light 1, swim 4,
curl 2, if hurt (else skip 1), mend 3, face another form 1, open to fusion 2, swim 1. It seeks
company, runs from rays and mends when it must.

A life form reads 5 to 9 instructions per second, from the first to the last and over again
(`LifeForm::read`). Nothing costs energy: the price of an instruction is the time it takes, so a
long code reacts late. The execution is not shown in the app, on purpose for now.

## The body

What a strand is made of gives its body (`Traits::of`), with a price for each gain:

- length: size, and the rest between fusions; a large body is also hit more;
- C and G against A and T: a tight strand resists harm but reads slowly;
- A and G against C and T: a thick membrane, or a long life;
- the balance of atoms: hue; the number of sensing instructions: lobes; left against right turns:
  spin.

## The strand in space

The line is folded once, at birth (`fold.rs`): each atom bends it by its own angle, then it settles
so that no two atoms overlap, in a circle that fits in the body. `LifeForm::atom_position` says
where an atom is in the lab, for the rays that hit it and for the view that draws it: what one sees
is what is harmed. Curling the strand makes it smaller, so fewer rays cross it, and slows the body.

## The water

Three warm spots wander on closed paths (`water.rs`). Warmth speeds the reading up and shakes atoms
out. An atom torn out floats for a minute, like a third of those a dead life form leaves. A strand
with a hole catches the first loose atom its body touches, whatever its kind: the instruction comes
back, often as another one.

## Fusion

Two grown, rested, living life forms that touch while both are open (the `open to fusion`
instruction) make a child, if the population is under its maximum (`dna::fuse`):

1. each parent's strand is copied, each atom miscopied with probability `copy_error`, and holes
   filled at random;
2. the copies are crossed over at 1 to 3 random points; past the end of the shorter one, the child
   follows the parent it was on;
3. 8 % chance that 1 to 4 instructions are written twice, 8 % that as many are lost;
4. 3 % chance that one instruction's atoms are reversed.

A strand holds 6 to 40 instructions. The parents stay, and rest for a time their length gives
(times the `fusion_rest` setting). The child is born at 45 % of its size, grows for 4 s, and rests
before its first fusion.

## Rays

A Poisson process (`ray_rate` per second) of bands across the whole square, each with a random
center, angle, width, strength and duration around the settings' means, flashing in and fading
out. A life form in a band loses `strength × intensity` membrane per second. Each atom inside the
band is harmed with probability `ray_mutagen × strength / 100 × intensity × (1 − stability) / 54`
per second: swapped for another six times in ten, torn out otherwise. A membrane worn to zero
ruptures: the life form dissolves in 1.6 s.

## The view

The zoom goes from the whole square to 40 times closer. Strands fade in between ×1.8 and ×4; atoms
have a color and a shape each (A triangle, C square, G hexagon, T disc), a hole is a red ring, and
the bonds inside an instruction are thicker than those between two. What is out of the window is not
drawn. `cargo run --features shots -- --shots <folder>` saves pictures of each level.

## Contacts

Life forms are sorted into 48-unit cells each step; only pairs in the same or neighboring cells
are tested. Touching pairs are pushed apart and turned away from each other.

## Headless

`technogenesis-headless` runs several labs on Tokio's blocking pool (one per seed), reporting through a
channel; Ctrl+C stops them and still prints the summary. Tokio is not in the web build.
