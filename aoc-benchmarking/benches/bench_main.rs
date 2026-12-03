use criterion::criterion_main;

use aoc_benchmarking::aoc_benches;
use dusty_shed::DustyShed;
use fulminating_farmland::FulminatingFarmland;
use foggy_forest::FoggyForest;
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
    (
        day_002,
        "../day-002-fulminating-farmland/input.txt",
        FulminatingFarmland,
        "Combined"
    ),
    (
        day_003,
        "../day-003-foggy-forest/input.txt",
        FoggyForest,
        "Combined"
    ),
    // bench_marker
}
