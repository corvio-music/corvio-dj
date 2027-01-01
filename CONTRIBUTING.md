# Contributing to Corvio DJ

- **Own a DJ controller?** Trying it is the most useful thing right now: nobody has yet. Say what worked in an [issue](https://github.com/pranavshantagiri/corvio-dj/issues).
- **Add your controller:** one table in `crates/corvio-app/src/app/hands.rs`.
- **A shorter delay** between a key and its sound.
- The larger pieces are in the [plan](PLAN.md).

Run it with `cargo run -p corvio-dj`, test it with `cargo test`. To leave your own library alone, copy the program somewhere and make a folder `CorvioData` beside it.
