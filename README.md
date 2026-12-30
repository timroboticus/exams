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
