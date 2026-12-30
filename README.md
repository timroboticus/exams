# exams

The judge of the robots' networks: arenas made from a seed, tasks with a verdict, and the exam that runs tries side
by side and reports how many passed. A library, and the program `exam` that training's lab runs. It uses the
simulator as any outside user does: robots-gym's Rust library, engine, framework, objects and parts at tags.

Results of two versions of this module are not compared without running both: a version is what judged.

## The program

A release carries `exams-VERSION-x86_64-linux.tar.gz`: the program `exam`, `networks/` and `robots/` beside it,
for Ubuntu 22.04 and newer. It needs the humanoid's body (`python -m robots_gym.get humanoid`, or `$ROBOTS_BODIES`)
and, for arenas with things, the objects (`$ROBOTS_OBJECTS`). From source: `go-task networks`, then
`cargo run --release -- ...`.

```sh
exam --exam out.json --arena hurdles,gaps --levels 0.5,1 --seeds 1000000..1000020 --network agility,conductor
exam --exam w.json --arena warehouse,pickup+dropoff --levels 0,0.5,1 --network walk,whole
exam --replay try.mp4 --arena hurdles --level 1 --seeds 1000003 --network agility
exam --clip folder --arena warehouse --seeds 1000003 --network whole --view side,hand --around "let go"
exam --dump ticks.json --arena warehouse --seeds 1000003 --network whole --ticks 50
exam --export stations.json --seeds 0..1000
exam --picture arena.png --arena playground --course 7
```

- `--exam FILE [--arena NAME,NAME|all] [--levels L,L] [--seeds A..B] [--network NAME,NAME] [--jobs N]`: every
  arena alone, `a+b` a lane of both; the report is JSON with a summary and every try. Seeds from 1 000 000.
- `--replay FILE.png|FILE.mp4`, `--clip FOLDER`, `--dump FILE.json`: one try, as pictures, a film, or what a
  whole-body network got and answered.
- `--export FILE --seeds A..B`: the stations of boxes that don't move, for practice elsewhere. Seeds below 1 000 000.
- `--tiny FILE.bin [--scale S]`: a whole-body network of one layer to try things with.
- All take `--networks FOLDER` (default: `networks/` beside the program, or of the source), `--speed M/S` and
  `--goal once|near|seen|always`. A network is a name in that folder, a file, or `whole:FILE`.

A line below that begins `cargo run --release --` without `--exam`, `--replay`, `--clip`, `--dump`, `--export`,
`--picture` or `--tiny` opens a window: that is the root's `examples/humanoid`, which adds the window to this module.

## The arenas

`src/arenas/` builds a lane of stations from a seed and a level. `--arena` takes names in the order that they
should stand in; `a+b` in an exam is a lane of both. From easy to hard:

| Arena | What it is | Conductor, level 0.5 / 0.75 / 1 | `agility` |
| --- | --- | --- | --- |
| `sprint` | 5 m of flat floor | 50 / 50 / 50 | 50 / 50 / 50 |
| `hurdles` | bars to step over, 7 to 12 cm | 47 / 47 / 27 | 46 / 28 / 8 |
| `slabs` | tilted slabs, up to 6 cm and 8° | 50 / 50 / 50 | 50 / 50 / 48 |
| `boxes` | platforms to step onto and off, 10 to 16 cm | 49 / 47 / 19 | 36 / 39 / 18 |
| `gaps` | gaps between platforms, 17 to 30 cm | 50 / 46 / 47 | 7 / 6 / 2 |
| `ramps` | up and down, 9 to 15° | 50 / 50 / 50 | 50 / 50 / 50 |
| `beam` | a beam, 36 to 22 cm wide | 50 / 50 / 50 | 37 / 39 / 42 |
| `stones` | stepping stones left and right in turn, the floor between is out of bounds | 50 / 50 / 3 | 35 / 33 / 2 |
| `stairs` | three treads up, a landing, and down; rise 4 to 15 cm | 49 / 17 / 0 | 0 / 0 / 0 |
| `kerbs` | long steps up and down, then one alone, 3 to 14 cm | 50 / 50 / 44 | 40 / 15 / 4 |
| `rubble` | low blocks, each at its own height, up to 8 cm | 50 / 50 / 50 | 50 / 47 / 43 |
| `sideslope` | a bank to walk along, 3 to 14° | 50 / 50 / 50 | 50 / 50 / 49 |
| `zigzag` | a beam that turns, 50 to 24 cm wide | 50 / 49 / 1 | 26 / 0 / 0 |
| `bars` | bars to crouch under, clear 1.05 to 0.94 m (the robot is 1.00 m) | 50 / 50 / 50 | 49 / 7 / 0 |
| `tunnel` | a low and narrow roof, 1 to 2.2 m long | 50 / 49 / 50 | 45 / 2 / 0 |
| `leap` | one gap of 15 to 45 cm, with a run-up | 48 / 47 / 44 | 7 / 3 / 0 |
| `slalom` | walls from the left and the right in turn | 50 / 50 / 50 | 50 / 44 / 8 |
| `corridor` | between two walls, 1.0 to 0.6 m apart, not in the middle | 50 / 50 / 46 | 33 / 7 / 1 |
| `seesaw` | a plank on a pivot | 50 / 50 / 50 | 49 / 50 / 50 |
| `planks` | loose planks across two sleepers | 50 / 50 / 50 | 50 / 49 / 50 |
| `bags` | bags of 3 to 9 kg that swing across the lane | 48 / 47 / 48 | 18 / 15 / 6 |
| `carpet` | thick mats that the feet sink into | 50 / 50 / 50 | 50 / 50 / 50 |
| `ice` | the whole floor is ice, with mats that grip | 50 / 48 / 38 | 50 / 49 / 11 |
| `wind` | wind from the side with gusts, 3 to 14 m/s | 50 / 36 / 4 | 49 / 18 / 0 |
| `dust` | dust in the air and on the floor: the depth camera sees 25 to 5 m | 50 / 50 / 49 | 50 / 50 / 48 |
| `playground` | ten of these in a row, drawn anew for each course | 21 / 11 / 0 | 6 / 0 / 0 |
| `warehouse` | a parcel from a low table, past mats and a pallet, onto another table | 46 / 47 / 41 | 46 / 45 / 45 |
| `pickup`, `dropoff` | the two tables on their own, with any stations between: `pickup+carpet+dropoff` | 50 / 50 / 50 | 50 / 50 / 50 |
| `box` | a box for two hands, 0.3 to 1 kg, from a table of 0.35 to 0.6 m onto another or onto a mark on the floor, 2 to 4 m on | not carried | not carried |
| `floor` | a thing like the parcel that stands on the floor, to put on a table 2 to 3 m on | not carried | not carried |

Passed of 50 tries each, at 0.8 m/s, without a fall, on seeds that nothing was tuned on.

Which network does what, with the conductor:

| Where | Network | Speed, of the one asked for |
| --- | --- | --- |
| even floor, and between walls (slalom) | `human.bin` | all; 0.6 between walls |
| steps, edges, slopes, stones, the corridor | `terrain.bin` | all |
| beam and zigzag | `terrain.bin` | 0.625 |
| bars and tunnel | `crouch.bin` | 0.5 |
| leap | `jump.bin`, the whole station | 1.25 |
| ice | `agility` | 0.5 |
| bags | `terrain.bin` | 1.75 |
| at the tables | `walk`, the whole station | all |

Two things about these numbers:

- Bags pass when they are the first station: at 1.4 m/s the robot is through before they swing far (40 of 40
  alone). Behind another station they are in full swing and it passes 6 to 11 of 20, with any network at any
  speed.
- The wall around the floor stood 0.5 m behind the goal until the last morning. A network that looks saw it:
  `terrain.bin` fell at the hurdles' last bar, which is 2 cm before the station's end (11 of 20 passed, 20
  with the wall 2 m off). Numbers from before are with the near wall.

## What it can't do

- Stairs of 15 cm (level 1): none of 50. At 0.75 it passes 17, at 0.5 (9.5 cm) 49.
- Stones and zigzag at level 1: almost never. Hurdles and boxes there: about half.
- It doesn't run: at 1.6 m/s one foot is nearly always down.
- The playground: 21 of 50 without a fall at level 0.5, none at 1.
- A side wind of 14 m/s blows it off the lane; 8 m/s is fine.
- Swinging bags knock it over unless it is through before they swing.
- It doesn't see where to go. The conductor and the follower read the arena as a map (see below).
- The ankle pitch motors are the weak part. In the exam 3.2 parts broke per 100 m, falls included (`agility` 4.0),
  nearly all of them ankles. Some of that is over-counted, see ADR 0056. Damage has no effect on the robot here.
- At the warehouse only `walk` can carry, and a script moves the arm, not a network.

## One network for the whole body

`--network whole` gives every joint to one network: legs, arms, jaws and head, 26 in all. No script and no
conductor then: `src/carry.rs` is not used, and nothing follows the lane. The file is `networks/whole.bin`, any
`networks/whole*.bin` by its name, or `--network whole:FILE`; it is a `policy.bin` with 2884 inputs and 26 outputs,
and one of another size is refused with those numbers. What it sees and how its actions move the joints is the
`whole` row of robots-gym's contract (its README, under `SimConfig.observation_row`).

```sh
cargo run --release -- --exam w.json --arena warehouse,pickup+dropoff --levels 0,0.5,1 --network walk,whole   # table to table, with the script to compare
cargo run --release -- --exam b.json --arena box --levels 0,0.5,1 --network whole                             # a box, two hands
cargo run --release -- --exam f.json --arena floor --levels 0,0.5,1 --network whole                           # from the floor
cargo run --release -- --exam r.json --arena pickup+kerbs+dropoff,pickup+carpet+dropoff,pickup+ramps+dropoff,pickup+slabs+dropoff,pickup+planks+dropoff --network walk,whole
cargo run --release -- --replay try.mp4 --arena box --level 0.5 --seeds 1000003 --network whole
cargo run --release -- --dump ticks.json --arena warehouse --seeds 1000000 --network whole --ticks 50
cargo run --release -- --tiny networks/whole.bin [--scale 0.02]
python -m training.gpu.practice.carried w.json b.json f.json r.json
```

- **What `networks/whole.bin` does** (ADR 0060): table to table at level 0 with `--goal seen`, it placed 174 of 200
  parcels on seeds used for nothing else (82 to 91 %), lifted all 200 and fell once. Most of the rest let go 5 to
  9 cm from the mark. A box, the floor and rough ground are not learned yet.
  `go-task networks` fetches it with the others. A better one is released as a new set: the files of the new
  set go up as a release `humanoid-networks-N`, and `networks/SHA256SUMS` and the Taskfile's `SET` name it.
- **The goal.** The robot is told where the thing is and where it should end: each ahead, left and up from its
  trunk. With `--goal once` (the default) it is told once for each thing, at the start, and again after it got up
  from a fall; from then on it reckons both itself, turning as its gyroscope says and moving over the lower of its
  feet. That drifts: after 4 m with turns the thing was 8 to 23 cm from where the robot believed it (robots-gym,
  `it_reckons_where_it_is`). With `--goal always` it is told at every step from the simulator's truth, each of the
  two places wrong by up to 10 cm, the same error for the whole try: a robot that knew where it is that well would
  need more than its legs and gyroscope for it, which this one does not have. With `--goal near` it is told again
  when it first comes within 1 m of the thing and of the mark, and once more within 0.6 m of the mark. With
  `--goal seen` its camera also says where the thing and the mark are while each is within 25° of the camera's axis
  and 2 m, wrong by up to 2 to 3 cm: what a detector on its picture would say. That stands in for a detector with
  the simulator's truth, and does not check whether something is in the way.
- **A window and an exam.** A window shows what an exam of the same course counts if it is started with
  `--exact` (every frame is one step of the simulation; slow motion where the computer cannot keep up). A
  whole-body network gets no colour pictures in a window, as in an exam: with them (`--film`) the same network
  does other things, which is a weakness of the network. B goes back a course, N on to the next.
- **The story.** Each try in the exam's file has a `story` (what touched what, when it gripped, lifted and let go,
  and where the thing came to lie) and a `verdict` in a few words. A window prints the story as it happens, with
  the course's number.
- **Passed** means: every thing lies on what it should stand on, within 5 cm of its mark (a box 8 cm), nothing of
  the robot touches it, all that for 1 s, and the robot never fell. The try ends there, wherever the robot stands.
  After a fall it gets up with its own network and goes on, up to three times; `finished` then says whether the
  things got to their places all the same. With `walk` at the tables the script carries, and the try passes as
  before, behind the last station.
- **The record** of every try with something to carry, whoever carries: `things`, of each thing `lifted` (ever 3 cm
  above where it stood), `gripped` (ever both pads of a gripper on it; a box, a finger of each hand), `dropped`
  (after it was lifted, it fell at 0.5 m/s or faster with nothing of the robot on it), `off` (how far from its
  mark it ended, level, m) and `there`; and for the try `lifted` and `gripped` (every thing), `dropped` (any) and
  `off_m` (the farthest). `training.gpu.practice.carried` sums them up with Wilson's range.
- `--dump` writes the first decisions of a try: every number that the network got, what it answered and what each
  joint was then told, with the joints' names, starts and ends, and beside them the truth that it does not get:
  where the thing and its place `really` are, whether it touches the thing, where its `trunk` is and where it has
  `reckoned` itself by its legs. Feed the same inputs to the same file elsewhere, or
  build the same rows, and compare. It also has the `scene` (every solid box, the thing and its mark), the `story`
  and, for each step of the engine, the state (`frames`: trunk, thing and joints), so that another simulator can
  be set to any moment of the try: `python -m training.gpu.parity` of the training module replays it in the
  practice and says where the two part. `--tiny` writes a network of one layer to try things with: it answers
  nothing, or with `--scale` anything.
- A network that answers nothing holds every joint where it is, and the robot topples backwards after about a
  second and a half: standing still needs balance.
- `box` and `floor` have no script: with another network the robot walks past, and the try doesn't pass.

## The conductor

`--network conductor` chooses the network and the speed for what lies ahead (`src/conductor.rs`). Each station
asks for a skill: walk, weave between walls, terrain, crouch, leap or balance. To add a skill or a network,
change a line of the table `WAYS`. It has for each skill:

- the files to look for in the folder of networks (`--networks FOLDER`, by default `networks/`);
- its share of the speed asked for;
- how early to switch, counted from the station's first edge or bar: a crouch 2 s before the bar, a network that
  looks down 2 m before the first edge. A network keeps its whole station: switching inside one went worse.

While a file is missing, `agility` stands in at the speed at which it does best, so that the conductor is
rarely worse than `agility` alone. `PACES` has that speed for the zigzag, from a sweep. `BETTER` names the stations
that go better with another network than their skill's: the ice with `agility` at half speed, the corridor with
`terrain`, and the bags with `terrain` at 1.4 m/s, which is through before they swing far.

`walk` gives the legs to another network at a stand of 0.8 s, and takes them at one (`Handover`): taking over
in its stride, either fell soon after. `human.bin` and `terrain.bin` change in their
stride. A station keeps its network until 0.4 m behind its end, but walls end with their station. On
lanes of a corridor or a slalom and then hurdles, boxes or kerbs, 15 of 64 tries passed before these two rules
and 52 with them (level 0.5, seeds from 2 000 000); the arenas alone went as before.

Stuck: a robot that is asked to go and doesn't get on for 2 s steps back and tries again. After two tries it
stands, so that no motor burns.

Fallen: the robot's own program lies still, gets up with `getup-hands.bin` and stands. The conductor waits and
goes on from where the robot is, at most three times a course; in a tour the next arena comes after that. In
the exam it got up in 261 of 327 tries with a fall, and 97 of those tries reached the end.

The conductor doesn't see. It reads from the arena, as a map that someone gave it, and from where the robot
truly is:

- where the robot is along the lane, how far beside the path, and which way it faces;
- which station is ahead and how far, its kind, whether it has walls or uneven ground;
- the path through the station, such as the middle of the beam or the gates of the slalom;
- where the goal is, to stop there;
- how far the robot got in the last seconds, to notice that it is stuck.

The networks get only the robot's senses: joints, gyro, and for `agility` and its kind the depth pictures. A
robot outside an arena would need the rest from its camera and a map of its own.

## The exam and its tools

```sh
cargo run --release -- --exam exam.json --arena all --levels 0.5,1 --seeds 1000000..1000020 --network agility,conductor
cargo run --release -- --replay fall.png --arena hurdles --level 1 --seeds 1000000 --network agility
cargo run --release -- --clip moments/ --arena pickup+dropoff --level 0 --seeds 1000200 --network whole --goal seen --view side,hand --around "touches the thing"
cargo run --release -- --picture arena.png --arena stairs --level 1
cargo run --release -- --export layouts.json --seeds 0..1000
python -m training.gpu.practice.compare exam.json --old agility --new conductor
```

- `--exam` tries every arena alone, at each level, for each seed and network, on `--jobs` threads (6), without a
  window. Each try has a record: `passed` (behind the last station without a fall, on the lane), `fell`, `fell_m`, `fell_at` and `fell_in_m` (where), `off`,
  `stuck`, time, how far, the hottest motor, each broken part with its cause and station. For the conductor also
  `got_up` and `finished` (behind the last station, fall or not).
- Off the lane is a foot lower than 6 cm where the floor is out of bounds, or 1.1 m from the path.
- Seeds below 1 000 000 are for practice, from 1 000 000 for exams, from 2 000 000 for tuning the example.
- `--replay` runs one try again and draws its last 12 moments, 0.13 s apart, with the robot as it stands.
  `FILE.mp4` is the whole try as a film (needs ffmpeg); `FILE.jsonl` has the command and every joint's angle,
  speed and torque at each step.
- `--clip FOLDER`, with the arena, level, seed, network and goal of a try, runs it again and draws moments of it
  into the folder, on the processor, without a window or a graphics card: `side-00.png` and so on, and `clip.json`
  with the try's record and the time of each picture. `--frames N` (12) moments: where the story tells of
  something, shortly after and before, and a quarter of them where the gaps are widest; of the whole try, or
  `--around WORDS` (2 s before to 3 s after the first line of the story with them), or `--from S --to S`.
  `--view side,hand,top`: the whole robot from the right and above, or from above; `hand` is the thing that it is to
  carry (its trunk, if there is none) and 25 cm around it, from the side with what stands before it cut away and
  from above, 8 points to a centimetre. `--film` adds small pictures of the whole span, 10 a second. Shapes are
  drawn as the boxes around them. The training module's `lab clip` makes sheets with captions of these.
- `--picture` draws an arena without a window or a graphics card: boxes, the path as dots, red where the floor is
  out of bounds.
- `--export` writes the stations of boxes that don't move for the practice on the graphics card, so that they
  exist once, and the stations with something to carry: their tables, things and marks with sizes and masses.
  `training.gpu.practice.layouts` reads the first and has the format of both.
- `training.gpu.practice.compare` (in the training module) compares two networks try by try: passed with Wilson's
  95 % range, and the seeds won and lost.

## The warehouse

At a `warehouse` a script does the job (`src/carry.rs`), not a network: the left forearm is held ahead, the jaw
closes on the parcel, and the walking network carries it at 0.6 m/s. The script reads the places of the parcel,
the tables and its own hand from the simulator, not from the camera. Only `walk` bears the arm: with `agility` or
`stairs` it fell in all 24 tries, about 5 s in, when the arm came up; with `terrain` none of 24 reached the
parcel (16 fell, 8 left the lane) and with `human` 22 of 24 fell. So `walk` has the legs from the step to
the first table until the arm is back at its side, for which the robot stands 1 s; before and after, the network
is the one chosen, or the conductor's. With the conductor and hurdles behind the tables, `warehouse+hurdles`
passed 13 of 16 and `pickup+dropoff+hurdles` 12 (level 0.5, seeds from 2 000 000; hurdles alone 14). The exam passes if the parcel ends on the
second table within 5 cm of its mark; its record has `job`, the step at the end and how far the thing is from
its place. Parcels are 5 to 6 cm wide, 7.4 to 8.8 cm tall and 100 to 200 g: flatter ones slipped out of the
jaws, taller ones tipped over when let go.

| On their marks, `walk`, 51 exam seeds not seen before | Level 0 | 0.5 | 1 |
| --- | --- | --- | --- |
| One parcel (seeds from 1 100 100) | 50 | 48 | 47 |
| Two parcels, `warehouse+warehouse` (the same seeds) | 46 | 47 | 41 |

None fell with one parcel; with two, 2, 0 and 6 fell. At 0.4 m/s it tripped on the front edge of the 2.5 cm
mats of level 1 (30 of 51 passed, 13 fell, seeds from 1 100 000); at 0.6 m/s it steps over them. Told slower
than about 0.12 m/s, or only sideways, the walk does not move: the script turns into line.

`--arena warehouse+warehouse` is two parcels, one after the other: both on their marks in 22 of 24 tries (level
0.5, seeds from 2 000 000). It was 15 while the jaw was shut at full speed and pressed with all it has: the hand
has a slip clutch between the servo's horn and the jaw (1.8 N·m), and it slipped. When the jaw stops on the
parcel the horn runs on (0.14 rad at once), and under the full press it creeps on with every step of the walk
(0.22 rad in 3 s, about 15 mm at the pads). It does not come back, so the second parcel was held by a jaw that
closes 0.22 rad less far. Now the jaw closes at 0.05 m/s until its servo's reading stops, and is then told 1 cm
narrower than it reads (`carry::Grip`): 0.04 rad of slip in 4 s. `tests/jaw.rs` measures it. A press of 6 mm
slipped less but dropped half the parcels at a walk. Known limits: the clutch still creeps while it carries;
and after a hard press the open jaw stood at 0.40 rad, past its end of 0.3 rad (the servo pulls it there through
the clutch: measured, not looked into).

`--arena pickup+carpet+dropoff` carries the parcel through the stations between the two: a `pickup` goes with
the next `dropoff`. While a thing is in the hand the walking network has the legs, whatever the conductor would
take for the station. On their marks of 24 tries (level 0.5, seeds from 2 000 000):

| Between the tables | On its mark | Fell | |
| --- | --- | --- | --- |
| nothing | 23 | 0 | |
| `corridor` | 22 | 0 | |
| `slalom` | 20 | 0 | |
| `sideslope` | 20 | 0 | |
| `carpet` | 19 | 0 | |
| `ramps` | 19 | 1 | |
| `slabs` | 13 | 10 | the walk alone passes 11 of 24 |
| `zigzag`, `kerbs`, `planks` | 0 | 24 | the walk alone falls in all 24 too |

Known limit: what is lost on the longer ways is mostly the parcel, not the balance. In every try that was
looked at, the parcel slides down between the pads while the robot walks, 0.6 to 1.5 mm/s, and the jaw's servo
creeps shut 0.003 rad/s; after 12 to 15 s the fastest ones are out (3 or 4 of 24). A harder press (1.6, 2.2 and
3 cm) changes it by two tries at most. Why a 100 to 200 g parcel slides in a jaw that presses this hard is not
found. Two or three more are put down 6 cm from the mark, or so near the table's edge that they fall off.

`--arena warehouse:tumbler` puts an object of the objects module in place of the parcel. Of those tried only
the `tumbler` (7.4 cm, 120 g) works: on its mark in 19 of 24 tries, standing in 18 (level 0.5, seeds from
2 000 000). These fail:

| Thing | On its mark | Of those standing | Why |
| --- | --- | --- | --- |
| `mario` (toy figure, 50 g) | 21 | 1 | lies down when let go |
| `crayons` (box, 3 cm thick) | 12 | 6 | falls over and off its mark |
| `triceratops` (toy, 50 g) | 12 | 2 | falls over |
| `baseball` | 7 | 7 | rolls away from the open jaw |
| `block_red` (4 cm) | 7 | 7 | too low: the fingers meet the table |

The mugs weigh 350 g and are wider than the jaw with their handles: not tried.

## What a detector sees

`--vision` puts real things beside the lane and runs a YOLO model (an ONNX file from Ultralytics, by default
`artifacts/models/yolo26n.onnx`) on the pictures of the robot's own camera. The view shows exactly the picture that the
model got last, with its boxes. `src/vision.rs` runs it with ONNX Runtime, which the build downloads. The things come
from `$ROBOTS_OBJECTS`; `go-task room:setup` in the project gets them and the model. The robot doesn't act on what the
model finds, and its simulated computer isn't charged for it.

## Public API

Everything other modules and users may rely on. If it's not listed here, it's internal.

- `arenas`: `Arena::new(names, seed, level)`, `KINDS`, `EXAM_SEEDS`; `arenas::exam`: `Try`, `exam(tries, networks,
  mps, told, jobs)`, `report`, `replay`, `dump`, `all()`, `whole_size`; `arenas::clip`, `arenas::export`,
  `arenas::picture`.
- `tasks`: `Told`, `Watch`: what the robot is told, and the verdict of a try.
- `conductor`: `CONDUCTOR`, `Falls`, `Handover`, `Unstick`: one network at a time by what lies ahead.
- `carry::Carrier`, `vision::{Detector, Found, Sight, VisionPlugin}`.
- `humanoid()`, `Humanoid`, `Networks`, `Course`, `Lane`, `Fresh`, `Things`, `begin`, `follow`, `HEAD`, `WHOLE`,
  `tiny_network`, `packed`: the humanoid on a course and the networks it switches between.
- `cli`: what the program does, for a program that adds a window to it.

## Usage

```toml
[dependencies]
exams = { git = "https://github.com/timroboticus/exams", tag = "v0.1.0" }
```

## Development

```sh
go-task check   # fmt, clippy, tests
```

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
