use criterion::criterion_main;

use aoc_benchmarking::aoc_benches;
use dusty_shed::DustyShed;
// import_marker

criterion_main! {
    benches
}

aoc_benches! {
    5,
    (
        day_001,
        "../day-001-dusty-shed/input.txt",
        DustyShed,
        "Combined"
    ),
    // bench_marker
}
