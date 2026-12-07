mod common;

use common::{Bench, Tied};
use kislap_esp::parts::Motion;
use kislap_esp::Chip;

const THREE: &[u8] = include_bytes!("sketches/motion-three/motion-three.esp32s3.elf");

/// For looking at what a sketch says while the chip is worked on: `-- --nocapture`.
#[test]
fn debug_one() {
    let mut bench = Bench::new(Chip::Esp32S3, THREE);
    bench.sensor(7, 6, None, Tied::Low, 11);
    bench.sensor(11, 10, Some(8), Tied::Pin(9), 22);
    bench.sensor(7, 6, Some(4), Tied::Pin(5), 33);
    let began = std::time::Instant::now();
    bench.run(4.3);
    bench.motion(1, Motion { pitch: -90.0, ..Motion::default() });
    bench.run(1.0);
    bench.keys("s");
    bench.run(0.05);
    bench.keys("q");
    bench.run(0.2);
    println!("{}", bench.take());
    println!("5.55 s of the chip in {:.3} s; {} turns of the loop", began.elapsed().as_secs_f64(), bench.machine.turns);
}
